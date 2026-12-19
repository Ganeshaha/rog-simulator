//! `rate`: research/16_engine_additions/rate.py in Rust. The win rate of a list from what pipe.py wrote (stats files, per-game
//! dump files of optimize, conversion files of the traces), with standard errors, and paired differences between lists.
//!
//!   win = sum over turns t of  (Griselbrand resolves on t) x G_t  +  (Necropotence resolves on t) x necro
//!                            + (natural Breach resolves on t) x after   +  (1 - resolves by turn 3) x late
//! written per game: a game whose attempt resolves with chance r (the dump) is worth r x value + (1 - r) x late, and late if
//! there is no attempt by turn 3 (or a polymorph that cannot find Griselbrand). G_t = wins x after + stuck x stuck + short x short.
use crate::winrate::{pooled, pooled_extra, ConvFile, Gris};
use serde_json::Value;
use std::collections::BTreeMap;

pub const AFTER: f64 = 0.95;
pub const STUCK: f64 = 0.55;
pub const SHORT: f64 = 0.35;
pub const LATE: f64 = 0.08;
/// research/44_loss_audit: env RATE_STUCK / RATE_SHORT override the judgment values of a Griselbrand that does not win on the spot
fn env_or(k: &str, d: f64) -> f64 { std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d) }
pub const PODS: [&str; 3] = ["3farm_removal", "2farm_removal", "3farm"];
/// research/28_field: pods reported after the three above when every list has them (stats / dump files; with --necro-cycle
/// a cycle table, with --race-before its race): the observed TopDeck tables (`scenarios --field`), and the same with
/// research/27's interaction groups mapped onto the flags (`--field-extra`, a sensitivity). Runs without them print as before.
pub const OPT_PODS: [&str; 2] = ["field_removal", "field_removal_x"];
/// the pods a table of these lists reports: PODS, then the OPT_PODS every list can rate
pub fn shown_pods(lists: &[Lst]) -> Vec<&'static str> {
    let mut v: Vec<&'static str> = PODS.to_vec();
    for p in OPT_PODS {
        if !lists.is_empty() && lists.iter().all(|l| l.stats.contains_key(p) && l.dumps.contains_key(p)
            && l.cycle.as_ref().map_or(true, |m| m.contains_key(p)) && l.race_before.as_ref().map_or(true, |m| m.contains_key(p))) { v.push(p); }
    }
    v
}

type Row3 = [f64; 3];
pub struct Base { pub by: Row3, pub resolves: Row3, pub resolves_necro: Row3, pub resolves_breach: Row3, pub breach: Row3 }
pub struct Dump { pub word: Vec<u32>, pub r: Vec<f64> }
pub struct Lst {
    pub label: String,
    pub stats: BTreeMap<String, BTreeMap<i64, Base>>,
    pub dumps: BTreeMap<String, BTreeMap<i64, Dump>>,
    pub conv: BTreeMap<i64, ConvFile>,
    pub necro_factor: f64,
    /// research/21_exploration: the Necropotence turn-cycle model per pod (None: the flat factor alone, as before)
    pub cycle: Option<BTreeMap<String, CycleModel>>,
    /// research/26_verify_mull (`--race-before DIR`): per pod, the chance an opponent has already won before our turn t
    /// (`before_from_race`); a game whose attempt is on turn t is worth (1 - before[t]) of its worth. None: unchanged.
    pub race_before: Option<BTreeMap<String, [f64; 4]>>,
    /// research/30_engine_fixes: per pod and seed, the chance (per game) that the attempt resolved with an opposing Orcish
    /// Bowmasters in play, which holds Griselbrand to two activations (`<dump>.bow`, written by `optimize --typed true`).
    /// Absent: none (as before).
    pub bow: BTreeMap<String, BTreeMap<i64, Vec<f64>>>,
}

/// research/26_verify_mull: the chance an opponent has won before our turn t = 1, 2, 3 from the turn-cycle model's race
/// chances (race[t]: an opponent wins in the cycle after our turn t), the cycles taken as independent:
/// before[1] = 0, before[2] = race[1], before[3] = 1 - (1 - race[1]) (1 - race[2]). `scale` multiplies race (--race-scale).
pub fn before_from_race(race: &[f64; 4], scale: f64) -> [f64; 4] {
    let mut b = [0.0; 4];
    let mut alive = 1.0;
    for t in 1..=3usize {
        b[t] = 1.0 - alive;
        alive *= 1.0 - (race[t] * scale).clamp(0.0, 1.0);
    }
    b
}

/// research/21_exploration: a resolved Necropotence (cast on our turn t) is worth
///   (1 - race(t) x race_scale) x sum over protection cells of wins(t, cell) x big(t, cell) / samples(t)
/// race(t): the chance an opponent wins in the turn cycle that follows; big(t, cell): the chance the big turn's line gets
/// through what the opponents hold on our turn t + 1, with our counterspells of that cell (the optimiser's fight rule).
/// Turns with fewer than MIN_TURN_SAMPLES samples use the cells of all turns. The tables: `rogsim-after cycle`.
pub struct CycleModel { pub race: [f64; 4], pub big: [[f64; 256]; 4], pub race_scale: f64 }
pub const MIN_TURN_SAMPLES: f64 = 300.0;
impl CycleModel {
    /// one pod's file (cycle_<pod>.json), variant low / central / high
    pub fn load(path: &str, variant: &str, race_scale: f64) -> Result<CycleModel, String> {
        let v = read_json(path)?;
        let daze = v["daze"].as_f64().ok_or(format!("{}: no daze", path))?;
        let answer = v["answer"].as_f64().ok_or(format!("{}: no answer", path))?;
        let x = v.get(variant).ok_or(format!("{}: no variant {}", path, variant))?;
        let mut m = CycleModel { race: [0.0; 4], big: [[1.0; 256]; 4], race_scale };
        for t in 1..=3usize {
            m.race[t] = x["race"][t.to_string()].as_f64().ok_or(format!("{}: no race {}", path, t))?;
            let rows = x["big"][t.to_string()].as_array().ok_or(format!("{}: no big {}", path, t))?;
            m.big[t] = CycleModel::big_row(rows.iter().map(|e| (e[0].as_i64().unwrap() as i32, e[1].as_i64().unwrap() as i32, e[2].as_i64().unwrap() as i32, e[3].as_f64().unwrap())), daze, answer);
        }
        Ok(m)
    }
    pub fn big_row(rows: impl Iterator<Item = (i32, i32, i32, f64)> + Clone, daze: f64, answer: f64) -> [f64; 256] {
        let mut o = [0.0; 256];
        for c in 0..256usize { o[c] = rows.clone().map(|(f, pd, ms, p)| p * crate::pod::stand_n(c as u8, daze, answer, f, pd, ms)).sum(); }
        o
    }
    /// the per-turn value from pooled conversions
    pub fn value(&self, cvs: &[&ConvFile]) -> Result<[f64; 4], String> {
        // a list without Necropotence games needs no tally (older files of such lists are fine)
        if cvs.iter().any(|c| !c.has_cycle && c.necro_n > 0.0) { return Err("a conversion file has no necro_cycle tally (convert it again with this rogsim-after)".into()); }
        let mut wins: BTreeMap<(i32, u8), f64> = BTreeMap::new(); let mut n = [0.0f64; 5];
        for c in cvs { for (k, w) in &c.cyc { *wins.entry(*k).or_insert(0.0) += w; } for t in 0..5 { n[t] += c.cycn[t]; } }
        let n_all: f64 = n.iter().sum();
        let mut o = [0.0; 4];
        for t in 1..=3usize {
            let s = (1.0 - self.race[t] * self.race_scale).clamp(0.0, 1.0);
            let own = n[t] >= MIN_TURN_SAMPLES;
            let mut acc = 0.0;
            for ((tt, cell), w) in &wins { if *cell == 255 { continue; } if !own || *tt as usize == t { acc += w * self.big[t][*cell as usize]; } }
            let den = if own { n[t] } else { n_all };
            o[t] = if den > 0.0 { s * acc / den } else { 0.0 };
        }
        Ok(o)
    }
}

fn row3(b: &Value, k: &str, path: &str) -> Result<Row3, String> {
    let a = b.get(k).and_then(|x| x.as_array()).ok_or(format!("{}: no array '{}' in 'base'", path, k))?;
    if a.len() < 3 { return Err(format!("{}: '{}' has fewer than 3 entries", path, k)); }
    let mut o = [0.0; 3];
    for i in 0..3 { o[i] = a[i].as_f64().ok_or(format!("{}: '{}' is not numbers", path, k))?; }
    Ok(o)
}

fn read_json(path: &str) -> Result<Value, String> {
    serde_json::from_slice(&std::fs::read(path).map_err(|e| format!("{}: {}", path, e))?).map_err(|e| format!("{}: {}", path, e))
}

/// the 8-byte records of `optimize --dump`: result word (u32 little endian), chance to resolve (f32)
pub fn read_dump(path: &str) -> Result<Dump, String> {
    let raw = std::fs::read(path).map_err(|e| format!("{}: {}", path, e))?;
    if raw.len() % 8 != 0 { return Err(format!("{}: size {} is not a multiple of 8", path, raw.len())); }
    let n = raw.len() / 8;
    let mut d = Dump { word: Vec::with_capacity(n), r: Vec::with_capacity(n) };
    for c in raw.chunks_exact(8) {
        d.word.push(u32::from_le_bytes([c[0], c[1], c[2], c[3]]));
        d.r.push(f32::from_le_bytes([c[4], c[5], c[6], c[7]]) as f64);
    }
    Ok(d)
}

impl Lst {
    pub fn load(dir: &str, label: &str, necro_factor: f64) -> Result<Lst, String> {
        let d = format!("{}/{}/", dir, label);
        let mut l = Lst { label: label.to_string(), stats: BTreeMap::new(), dumps: BTreeMap::new(), conv: BTreeMap::new(), necro_factor, cycle: None, race_before: None, bow: BTreeMap::new() };
        let rd = std::fs::read_dir(&d).map_err(|e| format!("{}: {}", d, e))?;
        let mut names: Vec<String> = rd.filter_map(|e| e.ok()).filter_map(|e| e.file_name().into_string().ok()).collect();
        names.sort();
        for f in &names {
            if let Some(core) = f.strip_prefix("stats_").and_then(|s| s.strip_suffix(".json")) {
                let (pod, seed) = core.rsplit_once('_').ok_or(format!("{}{}: no seed in the name", d, f))?;
                let seed: i64 = seed.parse().map_err(|_| format!("{}{}: seed is not a number", d, f))?;
                let path = format!("{}{}", d, f);
                let v = read_json(&path)?;
                let b = v.get("base").ok_or(format!("{}: no 'base'", path))?;
                let base = Base { by: row3(b, "by", &path)?, resolves: row3(b, "resolves", &path)?, resolves_necro: row3(b, "resolvesNecro", &path)?,
                    resolves_breach: row3(b, "resolvesBreach", &path)?, breach: row3(b, "breach", &path)? };
                if l.stats.entry(pod.to_string()).or_default().insert(seed, base).is_some() { return Err(format!("{}: pod {} seed {} twice", path, pod, seed)); }
                l.dumps.entry(pod.to_string()).or_default().insert(seed, read_dump(&format!("{}dump_{}_{}.bin", d, pod, seed))?);
                let bp = format!("{}dump_{}_{}.bin.bow", d, pod, seed);
                if std::path::Path::new(&bp).exists() {
                    let raw = std::fs::read(&bp).map_err(|e| format!("{}: {}", bp, e))?;
                    let v: Vec<f64> = raw.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]) as f64).collect();
                    if v.len() != l.dumps[pod][&seed].word.len() { return Err(format!("{}: {} games, the dump has {}", bp, v.len(), l.dumps[pod][&seed].word.len())); }
                    l.bow.entry(pod.to_string()).or_default().insert(seed, v);
                }
            } else if let Some(core) = f.strip_prefix("convg_").and_then(|s| s.strip_suffix(".json")) {
                let seed: i64 = core.parse().map_err(|_| format!("{}{}: seed is not a number", d, f))?;
                let path = format!("{}{}", d, f);
                let v = read_json(&path)?;
                if v.get("necro").and_then(|n| n.get("n")).is_none() { return Err(format!("{}: no 'necro' tally (was it converted without --with-necro?)", path)); }
                l.conv.insert(seed, ConvFile::from_json(&v).map_err(|e| format!("{}: {}", path, e))?);
            }
        }
        if l.stats.is_empty() { return Err(format!("{}: no stats_<pod>_<seed>.json files", d)); }
        if l.conv.is_empty() { return Err(format!("{}: no convg_<seed>.json files", d)); }
        Ok(l)
    }

    /// the race discount of a pod (zeros without --race-before)
    pub fn before(&self, pod: &str) -> [f64; 4] { self.race_before.as_ref().and_then(|m| m.get(pod).copied()).unwrap_or([0.0; 4]) }
    fn need_pod(&self, pod: &str) -> Result<(), String> {
        if self.stats.contains_key(pod) && self.dumps.contains_key(pod) { Ok(()) } else { Err(format!("list {}: no stats / dump files for pod {}", self.label, pod)) }
    }
    /// the games of a pod, seeds in order (as the Python concatenates them)
    fn games(&self, pod: &str) -> Result<(Vec<u32>, Vec<f64>), String> {
        self.need_pod(pod)?;
        let (mut w, mut r) = (vec![], vec![]);
        for d in self.dumps[pod].values() { w.extend_from_slice(&d.word); r.extend_from_slice(&d.r); }
        Ok((w, r))
    }
    /// research/30: the capped chances of the pod's games in the same order (empty: no .bow files)
    fn caps(&self, pod: &str) -> Vec<f64> {
        let Some(m) = self.bow.get(pod) else { return vec![] };
        if m.len() != self.dumps[pod].len() { return vec![]; }
        let mut c = vec![];
        for s in self.dumps[pod].keys() { match m.get(s) { Some(v) => c.extend_from_slice(v), None => return vec![] } }
        c
    }
    /// research/30_engine_fixes: G_t with Griselbrand held to two activations, and the Ad Nauseam value by turn, from the
    /// pooled extra tallies; each is G_t itself when the conversions have no such tally (files of before)
    pub fn values_x(&self, cvs: &[&ConvFile], gt: &[f64; 4]) -> ([f64; 4], [f64; 4]) {
        let f = |g: Gris| -> [f64; 4] {
            let gv = |k: &str| g.get(k).map(|o| o.0 * AFTER + o.1 * env_or("RATE_STUCK", STUCK) + o.2 * env_or("RATE_SHORT", SHORT));
            match gv("all") { None => *gt, Some(all) => [0.0, gv("T1").unwrap_or(all), gv("T2").unwrap_or(all), gv("T3").unwrap_or(all)] }
        };
        (f(pooled_extra(cvs, 0)), f(pooled_extra(cvs, 1)))
    }
    /// (G_t for t = 0..3, Necropotence value by turn) from the pooled conversions; the Necropotence value is the flat model x
    /// necro_factor, or with a cycle model that model's value for the pod x necro_factor
    pub fn values(&self, cvs: &[&ConvFile], pod: &str) -> Result<([f64; 4], [f64; 4]), String> {
        let (g, nm): (Gris, Option<f64>) = pooled(cvs);
        let gv = |k: &str| g.get(k).map(|o| o.0 * AFTER + o.1 * env_or("RATE_STUCK", STUCK) + o.2 * env_or("RATE_SHORT", SHORT));
        let all = gv("all").ok_or(format!("list {}: the conversions have no 'all' Griselbrand outcome", self.label))?;
        let nv = match &self.cycle {
            None => [nm.unwrap_or(0.0) * self.necro_factor; 4],
            Some(m) => {
                let cm = m.get(pod).ok_or(format!("no cycle table for pod {}", pod))?;
                let v = cm.value(cvs).map_err(|e| format!("list {}: {}", self.label, e))?;
                [v[0] * self.necro_factor, v[1] * self.necro_factor, v[2] * self.necro_factor, v[3] * self.necro_factor]
            }
        };
        Ok(([0.0, gv("T1").unwrap_or(all), gv("T2").unwrap_or(all), gv("T3").unwrap_or(all)], nv))
    }
}

/// per-game worth: r x value + (1 - r) x late; late without an attempt (or a polymorph that finds no Griselbrand)
pub fn worth(word: &[u32], r: &[f64], gt: &[f64; 4], nv: &[f64; 4]) -> Vec<f64> { worth_b(word, r, gt, nv, &[0.0; 4]) }
/// research/26_verify_mull: `worth` with the race discount: a game whose attempt is on turn t (t = 1..3, resolved or not,
/// also a polymorph that finds no Griselbrand) is worth (1 - before[t]) of it; a game with no attempt by turn 3 keeps late
/// (a judgment value of the long game, which already holds its own risks). before = 0: `worth` exactly.
pub fn worth_b(word: &[u32], r: &[f64], gt: &[f64; 4], nv: &[f64; 4], before: &[f64; 4]) -> Vec<f64> { worth_x(word, r, &[], gt, nv, before, gt, gt) }
/// research/30_engine_fixes: `worth_b` with the Bowmasters cap and Ad Nauseam's own value: a game resolves with chance r, of
/// which `cap` (per game; empty: none) with Griselbrand held to two activations (worth g2[t]); an Ad Nauseam attempt (class
/// 13 in the word) is worth av[t]. cap empty and g2 = av = gt: `worth_b` exactly.
pub fn worth_x(word: &[u32], r: &[f64], cap: &[f64], gt: &[f64; 4], nv: &[f64; 4], before: &[f64; 4], g2: &[f64; 4], av: &[f64; 4]) -> Vec<f64> {
    word.iter().zip(r).enumerate().map(|(i, (&w, &r))| {
        let t = (w & 3) as usize;
        let stuck = w & 8 != 0; let necro = w & 4 != 0; let breach = (w >> 16) & 1 != 0;
        let adn = (w >> 17) & 15 == 13;
        let val = if breach { AFTER } else if necro { nv[t] } else if adn { av[t] } else { gt[t] };
        let c = if cap.is_empty() || breach || necro || adn { 0.0 } else { cap[i].min(r) };
        let x = if t > 0 && !stuck { (r - c) * val + c * g2[t] + (1.0 - r) * LATE } else { LATE };
        if t > 0 { (1.0 - before[t]) * x } else { x }
    }).collect()
}
#[allow(dead_code)]
fn worth_b_old(word: &[u32], r: &[f64], gt: &[f64; 4], nv: &[f64; 4], before: &[f64; 4]) -> Vec<f64> {
    word.iter().zip(r).map(|(&w, &r)| {
        let t = (w & 3) as usize;
        let stuck = w & 8 != 0; let necro = w & 4 != 0; let breach = (w >> 16) & 1 != 0;
        let val = if breach { AFTER } else if necro { nv[t] } else { gt[t] };
        let x = if t > 0 && !stuck { r * val + (1.0 - r) * LATE } else { LATE };
        if t > 0 { (1.0 - before[t]) * x } else { x }
    }).collect()
}

fn mean(v: &[f64]) -> f64 { v.iter().sum::<f64>() / v.len() as f64 }
fn std0(v: &[f64]) -> f64 { let m = mean(v); (v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / v.len() as f64).sqrt() }
fn stdev(v: &[f64]) -> f64 { let m = mean(v); (v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (v.len() as f64 - 1.0)).sqrt() }

pub struct RateRow { pub win: f64, pub se: f64, pub se_games: f64, pub se_conv: f64, pub by: Row3, pub resolves: Row3, pub resolves_necro: Row3, pub resolves_breach: Row3,
    pub breach: Row3, pub onspot: f64, pub stuck: f64, pub necro_model: f64, pub games: usize, pub trace_seeds: usize }

pub fn rate(l: &Lst, pod: &str) -> Result<RateRow, String> {
    let cvs: Vec<&ConvFile> = l.conv.values().collect();
    let (gt, nv) = l.values(&cvs, pod)?;
    let (w, r) = l.games(pod)?;
    let bf = l.before(pod);
    let cap = l.caps(pod);
    let wx = |cv: &[&ConvFile], gt: &[f64; 4], nv: &[f64; 4]| -> Vec<f64> { let (g2, av) = l.values_x(cv, gt); worth_x(&w, &r, &cap, gt, nv, &bf, &g2, &av) };
    let per = wx(&cvs, &gt, &nv);
    let se_games = std0(&per) / (per.len() as f64).sqrt();
    let mut per_trace = vec![];
    for c in &cvs { let (g1, n1) = l.values(&[c], pod)?; per_trace.push(mean(&wx(&[c], &g1, &n1))); }
    let se_conv = if per_trace.len() > 1 { stdev(&per_trace) / (per_trace.len() as f64).sqrt() } else { 0.0 };
    let st = &l.stats[pod];
    let avg = |f: &dyn Fn(&Base) -> Row3| -> Row3 { let mut o = [0.0; 3]; for i in 0..3 { o[i] = mean(&st.values().map(|b| f(b)[i]).collect::<Vec<_>>()); } o };
    let (g, _) = pooled(&cvs);
    let all = g.get("all").ok_or("no 'all' outcome")?;
    Ok(RateRow { win: mean(&per), se: (se_games * se_games + se_conv * se_conv).sqrt(), se_games, se_conv,
        by: avg(&|b| b.by), resolves: avg(&|b| b.resolves), resolves_necro: avg(&|b| b.resolves_necro), resolves_breach: avg(&|b| b.resolves_breach), breach: avg(&|b| b.breach),
        onspot: all.0, stuck: all.1, necro_model: nv[2], games: per.len(), trace_seeds: cvs.len() })
}

/// sum of coefficient x win rate over [(coefficient, list)] on one pod, with its paired standard error
pub fn combo(terms: &[(f64, &Lst)], pod: &str) -> Result<(f64, f64), String> {
    let mut x: Vec<f64> = vec![];
    let mut per_seed: BTreeMap<i64, Vec<f64>> = BTreeMap::new();
    for (c, l) in terms {
        let cvs: Vec<&ConvFile> = l.conv.values().collect();
        let (gt, nv) = l.values(&cvs, pod)?;
        let (w, r) = l.games(pod)?;
        let bf = l.before(pod);
        let cap = l.caps(pod);
        let wx = |cv: &[&ConvFile], gt: &[f64; 4], nv: &[f64; 4]| -> Vec<f64> { let (g2, av) = l.values_x(cv, gt); worth_x(&w, &r, &cap, gt, nv, &bf, &g2, &av) };
        let wv = wx(&cvs, &gt, &nv);
        if x.is_empty() { x = vec![0.0; wv.len()]; }
        if x.len() != wv.len() { return Err(format!("{}: {} games in pod {} but {} in the first list (the lists must use the same seeds and game counts)", l.label, wv.len(), pod, x.len())); }
        for (a, b) in x.iter_mut().zip(&wv) { *a += c * b; }
        for (sd, conv) in &l.conv { let (g1, n1) = l.values(&[conv], pod)?; per_seed.entry(*sd).or_default().push(c * mean(&wx(&[conv], &g1, &n1))); }
    }
    let se_games = std0(&x) / (x.len() as f64).sqrt();
    let pt: Vec<f64> = per_seed.values().filter(|v| v.len() == terms.len()).map(|v| v.iter().sum::<f64>()).collect();
    let se_conv = if pt.len() > 1 { stdev(&pt) / (pt.len() as f64).sqrt() } else { 0.0 };
    Ok((mean(&x), (se_games * se_games + se_conv * se_conv).sqrt()))
}

fn p(x: f64) -> f64 { 100.0 * x }

/// the three outputs of rate.py: one row per list / `--diff` pairs / `--dd` double difference
pub fn table(lists: &[Lst]) -> Result<Vec<String>, String> {
    let pods = shown_pods(lists);
    let mut out = vec![format!("{:<16} {:>5} {:>5} {:>5} | {:>5} {:>5} {:>5} {:>6} | {:>5} {:>5} {:>5} | {}", "list", "T1", "byT2", "byT3", "res3", "Nres", "Bres", "Breach", "spot", "stuck", "Nmod",
        pods.iter().map(|p| format!("{:<15}", p)).collect::<Vec<_>>().join("   "))];
    for l in lists {
        let r: Vec<RateRow> = pods.iter().map(|pod| rate(l, pod)).collect::<Result<_, _>>()?;
        let a = &r[0];
        out.push(format!("{:<16} {:5.1} {:5.1} {:5.1} | {:5.2} {:5.2} {:5.2} {:6.2} | {:5.1} {:5.1} {:5.1} | {}", l.label, p(a.by[0]), p(a.by[1]), p(a.by[2]), p(a.resolves[2]),
            p(a.resolves_necro[2]), p(a.resolves_breach[2]), p(a.breach[2]), p(a.onspot), p(a.stuck), p(a.necro_model),
            r.iter().map(|x| format!("{:6.2} +/- {:.2}", p(x.win), p(x.se))).collect::<Vec<_>>().join("   ")));
    }
    Ok(out)
}
pub fn diff_table(lists: &[Lst]) -> Result<Vec<String>, String> {
    if lists.len() % 2 != 0 || lists.is_empty() { return Err("--diff needs pairs of labels: A B [C D ...]".into()); }
    let pods = shown_pods(lists);
    let mut out = vec![format!("{:<44} {}", "difference (win rate, points)", pods.iter().map(|p| format!("{:<17}", p)).collect::<Vec<_>>().join("   "))];
    for pr in lists.chunks(2) {
        let cells: Result<Vec<String>, String> = pods.iter().map(|pod| { let (m, s) = combo(&[(1.0, &pr[0]), (-1.0, &pr[1])], pod)?; Ok(format!("{:+6.2} +/- {:.2}   ", p(m), p(s))) }).collect();
        out.push(format!("{:<44} {}", format!("{} - {}", pr[0].label, pr[1].label), cells?.join("   ")));
    }
    Ok(out)
}
pub fn dd_line(lists: &[Lst]) -> Result<String, String> {
    if lists.len() != 4 { return Err("--dd needs four labels: A B C D, for (A - B) - (C - D)".into()); }
    let cells: Result<Vec<String>, String> = shown_pods(lists).iter().map(|pod| {
        let (m, s) = combo(&[(1.0, &lists[0]), (-1.0, &lists[1]), (-1.0, &lists[2]), (1.0, &lists[3])], pod)?;
        Ok(format!("{} {:+6.2} +/- {:.2}", pod, p(m), p(s)))
    }).collect();
    Ok(format!("({} - {}) - ({} - {}): {}", lists[0].label, lists[1].label, lists[2].label, lists[3].label, cells?.join("   ")))
}

/// research/25_win_weights: what a resolved attempt is worth after it resolves, per pod, for the engine's mulligan weights
/// (`rate ... --values FILE`): gris[t] = G_t (Griselbrand on turn t), necro[t] (the flat or cycle model, x necro_factor),
/// breach = AFTER, late = LATE. Index 0 of gris / necro is unused.
pub fn values_json(l: &Lst) -> Result<serde_json::Value, String> {
    let cvs: Vec<&ConvFile> = l.conv.values().collect();
    let mut m = serde_json::Map::new();
    for pod in PODS {
        let (gt, nv) = l.values(&cvs, pod)?;
        let mut e = serde_json::json!({ "gris": gt.to_vec(), "necro": nv.to_vec(), "breach": AFTER, "late": LATE });
        if l.race_before.is_some() { e["before"] = serde_json::json!(l.before(pod).to_vec()); }
        m.insert(pod.to_string(), e);
    }
    Ok(serde_json::json!({ "list": l.label, "cycle": l.cycle.is_some(), "pods": serde_json::Value::Object(m) }))
}

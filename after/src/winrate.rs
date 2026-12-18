//! The win-rate combination: winrate.py (judgment values), rate.py (Necropotence from the model, standard error),
//! final.py (low / central / high ranges) and sens.py (one assumption at a time).
use serde_json::{json, Value};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug)]
pub struct J {
    pub after: f64, pub stuck: f64, pub short: f64, pub late: f64,
    pub necro_factor: f64, pub necro: Option<f64>, pub disc: [f64; 3],
}
/// rate.py CENTRAL
pub const CENTRAL: J = J { after: 0.95, stuck: 0.55, short: 0.35, late: 0.08, necro_factor: 1.0, necro: None, disc: [1.0, 1.0, 1.0] };

/// winrate.py JUDGE: (low, central, high)
pub const JUDGE_AFTER: [f64; 3] = [0.90, 0.95, 0.97];
pub const JUDGE_STUCK: [f64; 3] = [0.40, 0.55, 0.70];
pub const JUDGE_SHORT: [f64; 3] = [0.25, 0.35, 0.45];
pub const JUDGE_NECRO: [f64; 3] = [0.65, 0.75, 0.85];
pub const JUDGE_LATE: [f64; 3] = [0.04, 0.08, 0.12];

pub fn judge13(i: usize) -> J {
    J { after: JUDGE_AFTER[i], stuck: JUDGE_STUCK[i], short: JUDGE_SHORT[i], late: JUDGE_LATE[i], necro_factor: 1.0, necro: Some(JUDGE_NECRO[i]), disc: [1.0; 3] }
}

#[derive(Clone, Copy, Debug)]
pub struct Stats { pub by: [f64; 3], pub resolves: [f64; 3], pub resolves_necro: [f64; 3], pub resolves_breach: [f64; 3] }

fn arr3(v: &Value, k: &str) -> Result<[f64; 3], String> {
    let a = v.get(k).and_then(|x| x.as_array()).ok_or(format!("stats: no array '{}'", k))?;
    if a.len() < 3 { return Err(format!("stats: '{}' has fewer than 3 entries", k)); }
    Ok([a[0].as_f64().unwrap_or(0.0), a[1].as_f64().unwrap_or(0.0), a[2].as_f64().unwrap_or(0.0)])
}
pub fn load_stats(path: &str) -> Result<Stats, String> {
    let v: Value = serde_json::from_slice(&std::fs::read(path).map_err(|e| format!("{}: {}", path, e))?).map_err(|e| format!("{}: {}", path, e))?;
    stats_from_value(&v).map_err(|e| format!("{}: {}", path, e))
}
/// `resolvesBreach` (the natural Underworld Breach, engine of research/16) is absent from older stats files: then there is none.
pub fn stats_from_value(v: &Value) -> Result<Stats, String> {
    let b = v.get("base").ok_or("no 'base'")?;
    let resolves_breach = if b.get("resolvesBreach").is_some() { arr3(b, "resolvesBreach")? } else { [0.0; 3] };
    Ok(Stats { by: arr3(b, "by")?, resolves: arr3(b, "resolves")?, resolves_necro: arr3(b, "resolvesNecro")?, resolves_breach })
}

/// (wins, stuck, short) per key T1, T2, T3, all
pub type Gris = BTreeMap<String, (f64, f64, f64)>;

/// one conv file (conv.py shape): tallies, to be pooled
#[derive(Clone, Debug, Default)]
pub struct ConvFile { pub gris: BTreeMap<String, (f64, f64, f64)>, pub necro_n: f64, pub necro_wins: f64, pub positions: f64, pub trace_games: f64,
    /// research/21_exploration: Necropotence wins by (turn cast, protection cell) and samples by turn ("necro_cycle"; empty in older files)
    pub cyc: BTreeMap<(i32, u8), f64>, pub cycn: [f64; 5], pub has_cycle: bool,
    /// research/30_engine_fixes: Griselbrand held to two activations ("gris2") and the Ad Nauseam positions ("adn"), by key
    /// as "gris"; empty in files converted without --gris2 / --adn-own
    pub gris2: BTreeMap<String, (f64, f64, f64)>, pub adn: BTreeMap<String, (f64, f64, f64)> }
impl ConvFile {
    pub fn from_json(v: &Value) -> Result<ConvFile, String> {
        let g = v.get("gris").and_then(|x| x.as_object()).ok_or("conv file: no 'gris' (is it a convert_review.py file? use `winrate`)")?;
        let mut c = ConvFile::default();
        for (k, t) in g { c.gris.insert(k.clone(), (t["n"].as_f64().unwrap_or(0.0), t["wins"].as_f64().unwrap_or(0.0), t["stuck"].as_f64().unwrap_or(0.0))); }
        for (name, dst) in [("gris2", &mut c.gris2), ("adn", &mut c.adn)] {
            if let Some(g) = v.get(name).and_then(|x| x.as_object()) {
                for (k, t) in g { dst.insert(k.clone(), (t["n"].as_f64().unwrap_or(0.0), t["wins"].as_f64().unwrap_or(0.0), t["stuck"].as_f64().unwrap_or(0.0))); }
            }
        }
        if let Some(n) = v.get("necro") { c.necro_n = n["n"].as_f64().unwrap_or(0.0); c.necro_wins = n.get("wins").and_then(|x| x.as_f64()).unwrap_or(0.0); }
        c.positions = v["positions"].as_f64().unwrap_or(0.0); c.trace_games = v["trace_games"].as_f64().unwrap_or(0.0);
        if let Some(cy) = v.get("necro_cycle").and_then(|x| x.as_object()) {
            c.has_cycle = true;
            for (t, e) in cy {
                let t: i32 = t.parse().map_err(|_| "necro_cycle: bad turn")?;
                if !(0..5).contains(&t) { return Err("necro_cycle: turn out of range".into()); }
                c.cycn[t as usize] = e["n"].as_f64().unwrap_or(0.0);
                if let Some(w) = e["wins"].as_object() { for (cell, x) in w { c.cyc.insert((t, cell.parse().map_err(|_| "necro_cycle: bad cell")?), x.as_f64().unwrap_or(0.0)); } }
            }
        }
        Ok(c)
    }
}

/// research/30_engine_fixes: one of the extra tallies pooled as `pooled` pools "gris" (0: gris2, 1: adn)
pub fn pooled_extra(cvs: &[&ConvFile], which: usize) -> Gris {
    let mut g = Gris::new();
    for t in ["T1", "T2", "T3", "all"] {
        let (mut n, mut w, mut s) = (0.0, 0.0, 0.0);
        for c in cvs { if let Some(x) = (if which == 0 { &c.gris2 } else { &c.adn }).get(t) { n += x.0; w += x.1; s += x.2; } }
        if n > 0.0 { g.insert(t.to_string(), (w / n, s / n, 1.0 - (w + s) / n)); }
    }
    g
}

pub fn pooled(cvs: &[&ConvFile]) -> (Gris, Option<f64>) {
    let mut g = Gris::new();
    for t in ["T1", "T2", "T3", "all"] {
        let (mut n, mut w, mut s) = (0.0, 0.0, 0.0);
        for c in cvs { if let Some(x) = c.gris.get(t) { n += x.0; w += x.1; s += x.2; } }
        if n > 0.0 { g.insert(t.to_string(), (w / n, s / n, 1.0 - (w + s) / n)); }
    }
    let nn: f64 = cvs.iter().map(|c| c.necro_n).sum(); let nw: f64 = cvs.iter().map(|c| c.necro_wins).sum();
    (g, if nn > 0.0 { Some(nw / nn) } else { None })
}

/// the sum of rate.py win_one / winrate.py rate: returns (won by Griselbrand, won by Necropotence, won later) with the turn discount applied
pub fn parts(b: &Stats, g: &Gris, necro_model: Option<f64>, j: &J) -> Result<(f64, f64, f64), String> {
    let gt = |t: usize| -> Result<f64, String> {
        let o = g.get(&format!("T{}", t)).or_else(|| g.get("all")).ok_or("no Griselbrand outcome for this turn and none for 'all'")?;
        Ok(o.0 * j.after + o.1 * j.stuck + o.2 * j.short)
    };
    let nv = match j.necro { Some(x) => x, None => necro_model.unwrap_or(0.0) * j.necro_factor };
    let (mut gr, mut ne) = (0.0, 0.0);
    for t in 1..=3usize {
        let r = b.resolves[t - 1] - if t > 1 { b.resolves[t - 2] } else { 0.0 };
        let n = b.resolves_necro[t - 1] - if t > 1 { b.resolves_necro[t - 2] } else { 0.0 };
        let c = b.resolves_breach[t - 1] - if t > 1 { b.resolves_breach[t - 2] } else { 0.0 };
        // a resolved natural Breach wins on the spot (`after`); it is not a Griselbrand position
        gr += j.disc[t - 1] * ((r - n - c) * gt(t)? + c * j.after); ne += j.disc[t - 1] * (n * nv);
    }
    Ok((gr, ne, (1.0 - b.resolves[2]) * j.late))
}
pub fn win_one(b: &Stats, g: &Gris, necro_model: Option<f64>, j: &J) -> Result<f64, String> {
    let (a, n, l) = parts(b, g, necro_model, j)?; Ok(a + n + l)
}

fn mean(v: &[f64]) -> f64 { v.iter().sum::<f64>() / v.len() as f64 }
fn stdev(v: &[f64]) -> f64 { if v.len() < 2 { return 0.0; } let m = mean(v); (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (v.len() as f64 - 1.0)).sqrt() }

pub struct Data { pub stats: BTreeMap<String, Vec<(i64, Stats)>>, pub conv: Vec<ConvFile> }
impl Data {
    /// stats files named stats_<pod>_<seed>.json
    pub fn add_stats_file(&mut self, path: &str) -> Result<(), String> {
        let base = std::path::Path::new(path).file_name().and_then(|s| s.to_str()).ok_or("bad stats path")?;
        let core = base.strip_prefix("stats_").and_then(|s| s.strip_suffix(".json")).ok_or(format!("{}: name must be stats_<pod>_<seed>.json", base))?;
        let (pod, seed) = core.rsplit_once('_').ok_or(format!("{}: no seed in name", base))?;
        let seed: i64 = seed.parse().map_err(|_| format!("{}: seed is not a number", base))?;
        let v = self.stats.entry(pod.to_string()).or_default();
        if v.iter().any(|x| x.0 == seed) { return Err(format!("{}: pod {} seed {} given twice", path, pod, seed)); }
        v.push((seed, load_stats(path)?));
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct Rate { pub win: f64, pub se: f64, pub se_stats: f64, pub se_conv: f64, pub by: [f64; 3], pub resolves: [f64; 3], pub resolves_necro: [f64; 3],
    pub onspot: f64, pub stuck: f64, pub necro_model: Option<f64>, pub positions: f64, pub trace_games: f64, pub stats_games: f64 }

pub fn rate(d: &Data, pod: &str, j: &J) -> Result<Rate, String> {
    let st = d.stats.get(pod).ok_or(format!("no stats for pod {}", pod))?;
    let cv: Vec<&ConvFile> = d.conv.iter().collect();
    let (g, nm) = pooled(&cv);
    let per_seed: Result<Vec<f64>, String> = st.iter().map(|(_, b)| win_one(b, &g, nm, j)).collect();
    let per_seed = per_seed?;
    let m = mean(&per_seed);
    let se_s = if per_seed.len() > 1 { stdev(&per_seed) / (per_seed.len() as f64).sqrt() } else { 0.0 };
    let avg = |f: &dyn Fn(&Stats) -> [f64; 3]| -> [f64; 3] { let mut o = [0.0; 3]; for i in 0..3 { o[i] = mean(&st.iter().map(|(_, b)| f(b)[i]).collect::<Vec<_>>()); } o };
    let bavg = Stats { by: avg(&|b| b.by), resolves: avg(&|b| b.resolves), resolves_necro: avg(&|b| b.resolves_necro), resolves_breach: avg(&|b| b.resolves_breach) };
    let mut per_trace = vec![];
    for c in &d.conv { let (g1, nm1) = pooled(&[c]); per_trace.push(win_one(&bavg, &g1, nm1, j)?); }
    let se_c = if per_trace.len() > 1 { stdev(&per_trace) / (per_trace.len() as f64).sqrt() } else { 0.0 };
    let all = g.get("all").copied().unwrap_or((0.0, 0.0, 1.0));
    Ok(Rate { win: m, se: (se_s * se_s + se_c * se_c).sqrt(), se_stats: se_s, se_conv: se_c, by: bavg.by, resolves: bavg.resolves, resolves_necro: bavg.resolves_necro,
        onspot: all.0, stuck: all.1, necro_model: nm, positions: d.conv.iter().map(|c| c.positions).sum(), trace_games: d.conv.iter().map(|c| c.trace_games).sum(), stats_games: 100000.0 * st.len() as f64 })
}

impl Rate { pub fn to_json(&self) -> Value { json!({"win": self.win, "se": self.se, "se_stats": self.se_stats, "se_conv": self.se_conv, "by": self.by, "resolves": self.resolves,
    "resolvesNecro": self.resolves_necro, "onspot": self.onspot, "stuck": self.stuck, "necro_model": self.necro_model, "positions": self.positions, "trace_games": self.trace_games, "stats_games": self.stats_games}) } }

/// rate.py's table (`main`): one line per label
pub const PODS3: [&str; 3] = ["3farm_removal", "2farm_removal", "3farm"];
pub fn rate_header() -> String {
    format!("{:<22} {:>6} {:>6} {:>6} | {:>6} {:>6} {:>6} | {:>5} {:>5} {:>5} | {:<15} {:<15} {:<15}", "list", "T1", "byT2", "byT3", "res2", "res3", "necro", "spot", "stuck", "Nmod", "3farm_removal", "2farm_removal", "3farm")
}
pub fn rate_row(label: &str, d: &Data) -> Result<String, String> {
    // every pod of the header is needed: no other pod stands in for a missing one
    let mut r = vec![];
    for p in PODS3 { if !d.stats.contains_key(p) { return Err(format!("no stats file for pod {} (stats_{}_<seed>.json)", p, p)); } r.push(rate(d, p, &CENTRAL)?); }
    let a = &r[0];
    let p = |x: f64| 100.0 * x;
    let nm = a.necro_model.map_or("-".to_string(), |x| format!("{:.1}", p(x)));
    Ok(format!("{:<22} {:6.2} {:6.2} {:6.2} | {:6.2} {:6.2} {:6.2} | {:5.1} {:5.1} {:>5} | {}", label, p(a.by[0]), p(a.by[1]), p(a.by[2]), p(a.resolves[1]), p(a.resolves[2]), p(a.resolves_necro[2]),
        p(a.onspot), p(a.stuck), nm, r.iter().map(|x| format!("{:6.2} +/- {:.2}", p(x.win), p(x.se))).collect::<Vec<_>>().join(" ")))
}

/// final.py columns: range (needs the qhigh / qlow pods) and the Necropotence x 0.8 / x 0.6 values for the main pod
pub fn final_extra(d: &Data) -> Result<String, String> {
    let low = J { after: 0.90, stuck: 0.40, short: 0.25, late: 0.04, necro_factor: 0.6, ..CENTRAL };
    let high = J { after: 0.97, stuck: 0.70, short: 0.45, late: 0.12, necro_factor: 1.0, ..CENTRAL };
    let lo = if d.stats.contains_key("3farm_removal_qhigh") { Some(rate(d, "3farm_removal_qhigh", &low)?.win) } else { None };
    let hi = if d.stats.contains_key("3farm_removal_qlow") { Some(rate(d, "3farm_removal_qlow", &high)?.win) } else { None };
    let n8 = rate(d, "3farm_removal", &J { necro_factor: 0.8, ..CENTRAL })?.win;
    let n6 = rate(d, "3farm_removal", &J { necro_factor: 0.6, ..CENTRAL })?.win;
    let range = match (lo, hi) { (Some(l), Some(h)) => format!("{:.1} to {:.1}", 100.0 * l, 100.0 * h), _ => String::new() };
    Ok(format!("range (main) {:<13} | necro x 0.8 / x 0.6: {:.2} / {:.2}", range, 100.0 * n8, 100.0 * n6))
}

/// sens.py rows
pub fn sens_rows() -> Vec<(&'static str, J)> {
    let c = CENTRAL;
    vec![("central (necro = necro_model.py as written)", c),
        ("necro x 0.8 (some interference in the turn cycle)", J { necro_factor: 0.8, ..c }),
        ("necro x 0.6 (same survival as a stuck Griselbrand)", J { necro_factor: 0.6, ..c }),
        ("necro = 0.75 (old judgment value)", J { necro: Some(0.75), ..c }),
        ("stuck 0.40", J { stuck: 0.40, ..c }), ("stuck 0.70", J { stuck: 0.70, ..c }),
        ("short 0.25", J { short: 0.25, ..c }), ("short 0.45", J { short: 0.45, ..c }),
        ("late 0.04", J { late: 0.04, ..c }), ("late 0.12", J { late: 0.12, ..c }),
        ("after 0.90", J { after: 0.90, ..c }),
        ("turn discount 1 / 0.95 / 0.85", J { disc: [1.0, 0.95, 0.85], ..c }),
        ("turn discount 1 / 0.9 / 0.7", J { disc: [1.0, 0.9, 0.7], ..c }),
        ("turn discount 1 / 0.9 / 0.7 and necro x 0.8", J { disc: [1.0, 0.9, 0.7], necro_factor: 0.8, ..c }),
        ("low: stuck .4 short .25 late .04 after .9 necro x.6", J { stuck: 0.4, short: 0.25, late: 0.04, after: 0.9, necro_factor: 0.6, ..c }),
        ("high: stuck .7 short .45 late .12 after .97 necro x1", J { stuck: 0.7, short: 0.45, late: 0.12, after: 0.97, necro_factor: 1.0, ..c })]
}

/// winrate.py `rate(stats, i, conv)` with a convert_review.py-style outcomes table ({"T1": {"wins","stuck","short"}, ...})
pub fn gris_from_outcomes(full: &Value) -> Gris {
    let mut g = Gris::new();
    if let Some(o) = full.as_object() {
        for (k, v) in o { if k == "activations" { continue; } if let (Some(w), Some(s), Some(h)) = (v["wins"].as_f64(), v["stuck"].as_f64(), v["short"].as_f64()) { g.insert(k.clone(), (w, s, h)); } }
    }
    g
}

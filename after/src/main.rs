use rogsim_after::convert::*;
use rogsim_after::necro::*;
use rogsim_after::rate;
use rogsim_after::rules::Config;
use rogsim_after::trace::*;
use rogsim_after::verify::*;
use rogsim_after::winrate::*;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::time::Instant;

const USAGE: &str = "rogsim-after: analysis scripts of research/13..15 in Rust

  convert  <trace> [--samples 5] [--seed N] [--out file.json] [--with-necro] [--legacy] [--all-variants]
  necro    <trace> [--samples 5] [--seed N] [--keep enabler,mana,counter,piece,tutor,land] [--out file.json]
  winrate  <stats.json> <convert.json> [--judge low|central|high] [--necro V] [--necro-model FACTOR]
           [--after X --stuck X --short X --late X] [--out file.json]
  pipeline --label NAME (--trace FILE ...)|(--conv FILE ...) --stats FILE ... [--samples 5] [--seed N] [--out-dir DIR] [--final] [--sens]
  rate     <mode> <label> ... | <mode> --diff A B [C D ...] | <mode> --dd A B C D   [--runs-dir research/16_engine_additions/runs] [--necro-factor 1]
           [--necro-cycle DIR [--cycle-variant low|central|high] [--race-scale 1]]   (research/21: the Necropotence turn-cycle model)
           [--values FILE]   (research/25: after-attempt values of the first list, per pod, for the engine's mulligan weights)
           (research/28: DIR may be a comma-separated list; the field pods are added as columns when every list has them)
           [--race-before DIR]   (research/26: an attempt on turn t x (1 - P(an opponent has won before it)), from DIR/cycle_<pod>.json
                                  race, variant --cycle-variant, x --race-scale; the same for every list)
  verify   <trace> <dump.json> ...
  scenarios [--otawara] [--otawara-cost] [--trials 200000] [--seed 20261219] [--out-dir DIR] [--cards data/cards.json] [--extra-cards research/10_opponents/cards_extra.json] [--lists research/10_opponents/lists]
  cycle    [--trials 200000] [--seed 20261221] [--out-dir DIR] [--cards ...] [--extra-cards ...] [--lists ...]   (research/21: Necropotence turn-cycle tables)
  verify-pod <pod_dump.json> [--cards ...] [--extra-cards ...] [--lists ...]
  scenarios|cycle --field FILE --field-cards FILE [--field-extra]   (research/28: each trial is an observed TopDeck table, its three
           decks through the same rules; writes scn_field_removal(_qlow, _qhigh).json / cycle_field_removal.json; --field-extra
           maps research/27's interaction groups onto the flags and writes *_field_removal_x*)

rule switches (defaults = run_all.sh): --extra \"Burnt Offering;Sacrifice\" --strict 1 --no-intent 1 --opal 1 --grasp 1 --loop 0
  --standin \"Peer into the Abyss=Demonic Consultation;Yawgmoth's Will=Tainted Pact\"      --threads N (default 8; 0 = all cores)
convert alone writes the conv.py file without \"necro\" (--with-necro adds it); --legacy writes the file convert_review.py writes.
";

struct Args { pos: Vec<String>, opt: HashMap<String, Vec<String>> }
const SWITCHES: [&str; 7] = ["--extra", "--strict", "--no-intent", "--opal", "--grasp", "--loop", "--standin"];
/// (flags, options with a value, fewest and most positional arguments) of each command; anything else is an error
fn spec(cmd: &str) -> Option<(Vec<&'static str>, Vec<&'static str>, usize, usize)> {
    let sw = |v: &[&'static str]| -> Vec<&'static str> { let mut o = v.to_vec(); o.extend(SWITCHES); o };
    Some(match cmd {
        "convert" => (vec!["--with-necro", "--legacy", "--all-variants", "--dominance", "--goryo-exile", "--adn-fix", "--gris2", "--adn-own", "--necro-gris", "--adn-life", "--led-loop", "--led-breach", "--breach-escape", "--consult-no-oracle", "--more-tutors"], sw(&["--necro-cap", "--adn-margin", "--led-fuel", "--consult-cost", "--samples", "--seed", "--out", "--keep", "--threads", "--necro-early", "--necro-main"]), 1, 1),
        "necro" => (vec![], sw(&["--samples", "--seed", "--keep", "--out", "--threads"]), 1, 1),
        "winrate" => (vec![], vec!["--judge", "--necro", "--necro-model", "--after", "--stuck", "--short", "--late", "--out", "--threads"], 2, 2),
        "pipeline" => (vec!["--final", "--sens"], sw(&["--label", "--trace", "--conv", "--stats", "--samples", "--seed", "--out-dir", "--out", "--keep", "--threads"]), 0, 0),
        "rate" => (vec!["--diff", "--dd"], vec!["--runs-dir", "--necro-factor", "--threads", "--necro-cycle", "--cycle-variant", "--race-scale", "--values", "--race-before"], 2, 1000),
        "verify" => (vec![], vec!["--threads"], 2, 1000),
        "cycle" => (vec!["--field-extra"], vec!["--trials", "--seed", "--out-dir", "--cards", "--extra-cards", "--lists", "--threads", "--field", "--field-cards"], 0, 0),
        "scenarios" => (vec!["--otawara", "--otawara-cost", "--field-extra", "--typed"], vec!["--trials", "--seed", "--out-dir", "--cards", "--extra-cards", "--lists", "--threads", "--field", "--field-cards"], 0, 0),
        "verify-pod" => (vec![], vec!["--cards", "--extra-cards", "--lists", "--threads"], 1, 1),
        _ => return None,
    })
}
fn parse_args(cmd: &str, a: &[String]) -> Args {
    let (flags, opts, lo, hi) = spec(cmd).unwrap_or_else(|| die(&format!("unknown command {}\n{}", cmd, USAGE)));
    let mut r = Args { pos: vec![], opt: HashMap::new() };
    let mut i = 0;
    while i < a.len() {
        if a[i].starts_with("--") {
            if flags.contains(&a[i].as_str()) { r.opt.entry(a[i].clone()).or_default().push("1".into()); i += 1; }
            else if opts.contains(&a[i].as_str()) {
                let v = a.get(i + 1).cloned().unwrap_or_else(|| die(&format!("{} needs a value", a[i])));
                if v.starts_with("--") { die(&format!("{} needs a value, got {}", a[i], v)); }
                r.opt.entry(a[i].clone()).or_default().push(v); i += 2;
            } else { die(&format!("{}: unknown option {} (see --help)", cmd, a[i])); }
        } else { r.pos.push(a[i].clone()); i += 1; }
    }
    if r.pos.len() < lo || r.pos.len() > hi { die(&format!("{}: expected {} argument(s), got {}: {:?} (see --help)", cmd, if lo == hi { lo.to_string() } else { format!("{} to {}", lo, hi) }, r.pos.len(), r.pos)); }
    r
}
fn die(m: &str) -> ! { eprintln!("error: {}", m); std::process::exit(2) }
impl Args {
    fn get(&self, k: &str) -> Option<&String> { self.opt.get(k).and_then(|v| v.last()) }
    fn all(&self, k: &str) -> Vec<String> { self.opt.get(k).cloned().unwrap_or_default().iter().flat_map(|s| s.split(',').map(|x| x.to_string()).collect::<Vec<_>>()).collect() }
    fn has(&self, k: &str) -> bool { self.opt.contains_key(k) }
    fn num<T: std::str::FromStr>(&self, k: &str, d: T) -> T { self.get(k).map_or(d, |s| s.parse().unwrap_or_else(|_| die(&format!("{}: bad number {}", k, s)))) }
    fn bool(&self, k: &str, d: bool) -> bool { self.get(k).map_or(d, |s| !(s.is_empty() || s == "0")) }
    fn cfg(&self) -> Config {
        let mut c = Config::review();
        if let Some(e) = self.get("--extra") { c.extra = e.split(';').filter(|x| !x.is_empty()).map(|x| x.to_string()).collect(); }
        c.strict = self.bool("--strict", c.strict); c.no_intent = self.bool("--no-intent", c.no_intent); c.opal = self.bool("--opal", c.opal);
        c.grasp = self.num("--grasp", c.grasp); c.loop_test = self.bool("--loop", c.loop_test);
        c.necro_cap = self.bool("--necro-cap", c.necro_cap); c.dominance = self.has("--dominance"); c.goryo_exile = self.has("--goryo-exile"); c.adn_fix = self.has("--adn-fix");
        c.gris2 = self.has("--gris2"); c.adn_own = self.has("--adn-own"); c.necro_gris = self.has("--necro-gris");
        c.adn_life = self.has("--adn-life"); c.adn_margin = self.num("--adn-margin", c.adn_margin);
        c.led_loop = self.has("--led-loop"); c.led_breach = self.has("--led-breach"); c.breach_escape = self.has("--breach-escape"); c.led_fuel = self.num("--led-fuel", c.led_fuel);
        c.consult_cost = self.num("--consult-cost", c.consult_cost); c.consult_no_oracle = self.has("--consult-no-oracle"); c.more_tutors = self.has("--more-tutors");
        c.necro_early = self.num("--necro-early", c.necro_early); c.necro_main = self.bool("--necro-main", c.necro_main);
        c
    }
    fn standin(&self) -> String { self.get("--standin").cloned().unwrap_or("Peer into the Abyss=Demonic Consultation;Yawgmoth's Will=Tainted Pact".into()) }
}

/// `report`: count what the reader leaves out, print it (first examples) on stderr, and stop above 0.5% of the attempts
fn load_world(path: &str, cfg: Config, standin: &str, report: bool) -> World {
    let mut t = Trace::read(path).unwrap_or_else(|e| die(&e));
    t.apply_standin(standin);
    let w = World::new(t, cfg);
    if report {
        let r = w.parse_report();
        if r.skipped > 0 {
            eprintln!("warning: {}: {}", path, r.summary());
            for e in &r.examples { eprintln!("  e.g. {}", e); }
            if r.too_many() { die(&format!("{}: more than {:.1}% of the attempts could not be read", path, 100.0 * MAX_SKIPPED_SHARE)); }
        }
    }
    w
}
fn write_json(path: Option<&String>, v: &Value) {
    let s = serde_json::to_string_pretty(v).unwrap();
    match path { Some(p) => std::fs::write(p, s).unwrap_or_else(|e| die(&format!("{}: {}", p, e))), None => println!("{}", s) }
}

/// convert + necro for one trace, as the file conv.py writes
fn conv_and_necro(a: &Args, trace: &str, samples: usize, seed: u64) -> (Value, f64, f64) {
    let t0 = Instant::now();
    let w = load_world(trace, a.cfg(), &a.standin(), true);
    let c = convert(&w, samples, seed);
    let t1 = t0.elapsed().as_secs_f64();
    let wn = load_world(trace, a.cfg().for_necro(), &a.standin(), false);
    let keep: Vec<String> = a.get("--keep").map_or(DEFAULT_KEEP, |s| s.as_str()).split(',').map(|s| s.to_string()).collect();
    let n = necro(&wn, samples, seed, &keep);
    let mut j = c.to_json();
    let nj = n.to_json();
    for (k, v) in nj.as_object().unwrap() { j[k] = v.clone(); }
    (j, t1, t0.elapsed().as_secs_f64())
}

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.is_empty() || argv[0] == "--help" || argv[0] == "-h" { print!("{}", USAGE); return; }
    let a = parse_args(&argv[0], &argv[1..]);
    // default 8 threads (0 = all cores)
    rayon::ThreadPoolBuilder::new().num_threads(a.num("--threads", 8usize)).build_global().ok();
    let samples: usize = a.num("--samples", 5);
    let seed: u64 = a.num("--seed", 20261217);
    match argv[0].as_str() {
        "convert" => {
            let trace = a.pos.first().unwrap_or_else(|| die("convert needs a trace"));
            let t0 = Instant::now();
            if a.has("--legacy") {
                let w = load_world(trace, a.cfg(), &a.standin(), true);
                let (j, lines) = convert_review_json(&w, samples, seed, a.has("--all-variants"));
                for l in lines { println!("{}", l); }
                write_json(Some(a.get("--out").unwrap_or(&"convert.json".to_string())), &j);
            } else if a.has("--with-necro") {
                let (j, _, _) = conv_and_necro(&a, trace, samples, seed);
                write_json(a.get("--out"), &j);
            } else {
                let w = load_world(trace, a.cfg(), &a.standin(), true);
                let c = convert(&w, samples, seed);
                let j = c.to_json();
                let all = &c.gris.iter().find(|x| x.0 == "all");
                if let Some((_, t)) = all { let (sw, ss) = t.se(); eprintln!("{} positions, {} samples: wins {:.4} (se {:.4}) stuck {:.4} (se {:.4})", c.positions, t.n, t.wins / t.n as f64, sw, t.stuck / t.n as f64, ss); }
                write_json(a.get("--out"), &j);
            }
            eprintln!("convert: {:.2}s", t0.elapsed().as_secs_f64());
        }
        "necro" => {
            let trace = a.pos.first().unwrap_or_else(|| die("necro needs a trace"));
            let t0 = Instant::now();
            let w = load_world(trace, a.cfg().for_necro(), &a.standin(), true);
            let keep: Vec<String> = a.get("--keep").map_or(DEFAULT_KEEP, |s| s.as_str()).split(',').map(|s| s.to_string()).collect();
            let n = necro(&w, samples, seed, &keep);
            println!("{} Necropotence games x {} samples", n.games, samples);
            let mut tot = n.tot.clone(); tot.sort_by(|x, y| y.1.partial_cmp(&x.1).unwrap());
            for (k, v) in &tot { println!("  {:<42} {:5.1}%", k, 100.0 * v / n.n as f64); }
            write_json(a.get("--out"), &n.to_json());
            eprintln!("necro: {:.2}s", t0.elapsed().as_secs_f64());
        }
        "winrate" => {
            let (sp, cp) = (a.pos.first().unwrap_or_else(|| die("winrate needs stats.json")), a.pos.get(1).unwrap_or_else(|| die("winrate needs convert.json")));
            let i = match a.get("--judge").map(|s| s.as_str()) { None | Some("central") => 1, Some("low") => 0, Some("high") => 2, Some(x) => die(&format!("--judge {}", x)) };
            let stats = load_stats(sp).unwrap_or_else(|e| die(&e));
            let cv: Value = serde_json::from_slice(&std::fs::read(cp).unwrap_or_else(|e| die(&format!("{}: {}", cp, e)))).unwrap_or_else(|e| die(&e.to_string()));
            let (g, nm): (Gris, Option<f64>) = if cv.get("outcomes").is_some() { (gris_from_outcomes(&cv["outcomes"]["full"]), None) } else {
                let c = ConvFile::from_json(&cv).unwrap_or_else(|e| die(&e)); pooled(&[&c]) };
            let mut j = judge13(i);
            if let Some(x) = a.get("--necro") { j.necro = Some(x.parse().unwrap_or_else(|_| die("--necro"))); }
            if let Some(f) = a.get("--necro-model") { j.necro = None; j.necro_factor = f.parse().unwrap_or_else(|_| die("--necro-model")); if nm.is_none() { die("the convert file has no necro model values"); } }
            j.after = a.num("--after", j.after); j.stuck = a.num("--stuck", j.stuck); j.short = a.num("--short", j.short); j.late = a.num("--late", j.late);
            let (gr, ne, later) = parts(&stats, &g, nm, &j).unwrap_or_else(|e| die(&e));
            let early = gr + ne;
            let p = |x: f64| format!("{:5.1}%", 100.0 * x);
            println!("attempt by turn 3 {}   resolves {} (Griselbrand {}, Necropotence {})", p(stats.by[2]), p(stats.resolves[2]), p(stats.resolves[2] - stats.resolves_necro[2]), p(stats.resolves_necro[2]));
            println!("won early {} (Griselbrand {}, Necropotence {})   won later {}", p(early), p(gr), p(ne), p(later));
            println!("WIN RATE {}", p(early + later));
            write_json(a.get("--out"), &json!({"attempt_by_t3": stats.by[2], "resolves_by_t3": stats.resolves[2], "griselbrand_resolves": stats.resolves[2] - stats.resolves_necro[2],
                "necropotence_resolves": stats.resolves_necro[2], "won_by_griselbrand": gr, "won_by_necropotence": ne, "won_early": early, "won_later": later, "win_rate": early + later}));
        }
        "pipeline" => {
            let label = a.get("--label").cloned().unwrap_or("list".into());
            let mut d = Data { stats: Default::default(), conv: vec![] };
            for s in a.all("--stats") { d.add_stats_file(&s).unwrap_or_else(|e| die(&e)); }
            let t0 = Instant::now();
            for (i, t) in a.all("--trace").iter().enumerate() {
                let (j, t1, t2) = conv_and_necro(&a, t, samples, seed.wrapping_add(i as u64 * 1000));
                eprintln!("{}: convert {:.2}s, with necro {:.2}s", t, t1, t2);
                if let Some(dir) = a.get("--out-dir") { std::fs::create_dir_all(dir).ok(); write_json(Some(&format!("{}/conv_{}.json", dir, i)), &j); }
                d.conv.push(ConvFile::from_json(&j).unwrap_or_else(|e| die(&e)));
            }
            for c in a.all("--conv") {
                let v: Value = serde_json::from_slice(&std::fs::read(&c).unwrap_or_else(|e| die(&format!("{}: {}", c, e)))).unwrap_or_else(|e| die(&e.to_string()));
                d.conv.push(ConvFile::from_json(&v).unwrap_or_else(|e| die(&e)));
            }
            if d.conv.is_empty() || d.stats.is_empty() { die("pipeline needs --trace or --conv, and --stats"); }
            eprintln!("traces: {:.2}s", t0.elapsed().as_secs_f64());
            println!("{}", rate_header());
            println!("{}", rate_row(&label, &d).unwrap_or_else(|e| die(&e)));
            if a.has("--final") { println!("{}", final_extra(&d).unwrap_or_else(|e| die(&e))); }
            if a.has("--sens") {
                for (name, j) in sens_rows() { println!("{:<52}{:9.2}", name, 100.0 * rate(&d, "3farm_removal", &j).unwrap_or_else(|e| die(&e)).win); }
            }
            if let Some(o) = a.get("--out") {
                let mut m = serde_json::Map::new();
                for p in d.stats.keys() { m.insert(p.clone(), rate(&d, p, &CENTRAL).unwrap_or_else(|e| die(&e)).to_json()); }
                write_json(Some(o), &Value::Object(m));
            }
        }
        "rate" => {
            let mode = &a.pos[0];
            let dir = format!("{}/{}", a.get("--runs-dir").map_or("research/16_engine_additions/runs", |s| s.as_str()), mode);
            let nf: f64 = a.num("--necro-factor", 1.0);
            // research/21_exploration: --necro-cycle DIR (cycle_<pod>.json from `cycle`) replaces the flat Necropotence value by the
            // turn-cycle model; --cycle-variant low|central|high, --race-scale X (default 1) for the sensitivity
            // research/28_field: DIR may be several, comma separated; each pod's file is taken from the first that has it. The
            // optional pods (rate::OPT_PODS) are loaded when a file is there, the three of before are needed
            let find = |dirs: &str, p: &str| -> Option<String> { dirs.split(',').map(|d| format!("{}/cycle_{}.json", d.trim(), p)).find(|f| std::path::Path::new(f).exists()) };
            let need = |dirs: &str, p: &str| -> String { find(dirs, p).unwrap_or_else(|| die(&format!("no cycle_{}.json in {}", p, dirs))) };
            let cyc: Option<std::collections::BTreeMap<String, rate::CycleModel>> = a.get("--necro-cycle").map(|cd| {
                let var = a.get("--cycle-variant").map_or("central", |s| s.as_str()); let rs: f64 = a.num("--race-scale", 1.0);
                let mut m: std::collections::BTreeMap<String, rate::CycleModel> = rate::PODS.iter().map(|p| (p.to_string(), rate::CycleModel::load(&need(cd, p), var, rs).unwrap_or_else(|e| die(&e)))).collect();
                for p in rate::OPT_PODS { if let Some(f) = find(cd, p) { m.insert(p.to_string(), rate::CycleModel::load(&f, var, rs).unwrap_or_else(|e| die(&e))); } }
                m });
            // research/26_verify_mull: --race-before DIR, the chance an opponent has won before our attempt's turn (the same race
            // chances as the cycle model, its variant and scale)
            let rb: Option<std::collections::BTreeMap<String, [f64; 4]>> = a.get("--race-before").map(|cd| {
                let var = a.get("--cycle-variant").map_or("central", |s| s.as_str()); let rs: f64 = a.num("--race-scale", 1.0);
                let mut m: std::collections::BTreeMap<String, [f64; 4]> = rate::PODS.iter().map(|p| { let m = rate::CycleModel::load(&need(cd, p), var, 1.0).unwrap_or_else(|e| die(&e)); (p.to_string(), rate::before_from_race(&m.race, rs)) }).collect();
                for p in rate::OPT_PODS { if let Some(f) = find(cd, p) { let c = rate::CycleModel::load(&f, var, 1.0).unwrap_or_else(|e| die(&e)); m.insert(p.to_string(), rate::before_from_race(&c.race, rs)); } }
                m });
            let load = |labels: &[String]| -> Vec<rate::Lst> { labels.iter().map(|l| { let mut x = rate::Lst::load(&dir, l, nf).unwrap_or_else(|e| die(&e)); x.cycle = cyc.as_ref().map(|m| m.iter().map(|(k, v)| (k.clone(), rate::CycleModel { race: v.race, big: v.big, race_scale: v.race_scale })).collect()); x.race_before = rb.clone(); x }).collect() };
            // research/25_win_weights: --values FILE writes the after-attempt values of the first list (for the engine's mulligan weights)
            if let Some(vf) = a.get("--values") {
                let ls = load(&a.pos[1..2]);
                let v = rate::values_json(&ls[0]).unwrap_or_else(|e| die(&e));
                std::fs::write(vf, serde_json::to_string_pretty(&v).unwrap()).unwrap_or_else(|e| die(&e.to_string()));
            }
            let lines = if a.has("--dd") { rate::dd_line(&load(&a.pos[1..])).map(|l| vec![l]) }
                else if a.has("--diff") { rate::diff_table(&load(&a.pos[1..])) } else { rate::table(&load(&a.pos[1..])) };
            for l in lines.unwrap_or_else(|e| die(&e)) { println!("{}", l); }
        }
        "verify" => {
            let trace = a.pos.first().unwrap_or_else(|| die("verify <trace> <dump.json>..."));
            let mut bad = 0;
            for dump in &a.pos[1..] {
                let reps = verify_dump(trace, dump).unwrap_or_else(|e| die(&e));
                for r in reps {
                    println!("{:<40} {:<14} inputs {:>7}  mismatches {}", dump, r.name, r.total, r.mismatches);
                    for f in &r.first { println!("    {}", f); }
                    bad += r.mismatches;
                }
            }
            println!("total mismatches: {}", bad);
            if bad > 0 { std::process::exit(1); }
        }
        "scenarios" | "verify-pod" | "cycle" => {
            let rd = |p: &str| -> Value { serde_json::from_slice(&std::fs::read(p).unwrap_or_else(|e| die(&format!("{}: {}", p, e)))).unwrap_or_else(|e| die(&e.to_string())) };
            // research/28_field: --field FILE --field-cards FILE, the observed tables instead of the Blue Farm lists
            let field = a.get("--field").map(|f| {
                if argv[0] == "verify-pod" { die("verify-pod has no field mode"); }
                let fc = a.get("--field-cards").unwrap_or_else(|| die("--field needs --field-cards"));
                rogsim_after::pod::Pod::new_field(&rd(fc), &rd(f), a.has("--field-extra")).unwrap_or_else(|e| die(&e))
            });
            if field.is_none() && (a.has("--field-cards") || a.has("--field-extra")) { die("--field-cards / --field-extra need --field"); }
            let mut db = rd(a.get("--cards").map_or("data/cards.json", |s| s.as_str()));
            let ex = rd(a.get("--extra-cards").map_or("research/10_opponents/cards_extra.json", |s| s.as_str()));
            for (k, v) in ex.as_object().unwrap() { db[k.as_str()] = v.clone(); }
            let dir = a.get("--lists").map_or("research/10_opponents/lists", |s| s.as_str());
            let mut files: Vec<_> = std::fs::read_dir(dir).unwrap_or_else(|e| die(&format!("{}: {}", dir, e))).filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().map_or(false, |x| x == "txt")).collect();
            files.sort();
            let lists: Vec<String> = files.iter().map(|f| std::fs::read_to_string(f).unwrap()).collect();
            let pod = match field { Some(p) => p, None => rogsim_after::pod::Pod::new(&db, &lists).unwrap_or_else(|e| die(&e)) };
            if argv[0] == "cycle" {
                // research/21_exploration: the Necropotence turn-cycle tables, one per pod (the removal pods have the same
                // tables as their counterspell-only twins: removal plays no part in the cycle model)
                let trials: usize = a.num("--trials", 200000); let seed: u64 = a.num("--seed", 20261221);
                let dir = a.get("--out-dir").cloned().unwrap_or(".".into());
                std::fs::create_dir_all(&dir).ok();
                let fname = if pod.extra { "field_removal_x" } else { "field_removal" };
                let bf_pods = [("3farm_removal", 3usize), ("2farm_removal", 2), ("3farm", 3)];
                let field_pods = [(fname, 3usize)];
                let list: &[(&str, usize)] = if pod.tables.is_empty() { &bf_pods } else { &field_pods };
                for &(name, farms) in list {
                    let c = rogsim_after::pod::necro_cycle(&pod, farms, trials, seed);
                    let note = if pod.tables.is_empty() { format!("{} Blue Farm opponents; Necropotence turn cycle (research/21_exploration), {} trials", farms, trials) }
                        else { format!("research/28_field: the three opponents of an observed TopDeck table ({} tables){}; Necropotence turn cycle, {} trials", pod.tables.len(), if pod.extra { ", --field-extra" } else { "" }, trials) };
                    std::fs::write(format!("{}/cycle_{}.json", dir, name), serde_json::to_string_pretty(&c.to_json(&note)).unwrap()).unwrap_or_else(|e| die(&e.to_string()));
                    let j = c.to_json(&note);
                    for v in ["low", "central", "high", "harsh"] { println!("{} {}: race by our Necropotence turn 1/2/3 = {:.3} / {:.3} / {:.3}; attempts {:.3}, wins {:.3} per opponent turn", name, v,
                        j[v]["race"]["1"].as_f64().unwrap(), j[v]["race"]["2"].as_f64().unwrap(), j[v]["race"]["3"].as_f64().unwrap(), j[v]["attempts_per_opponent_turn"].as_f64().unwrap(), j[v]["wins_per_opponent_turn"].as_f64().unwrap()); }
                }
            } else if argv[0] == "verify-pod" {
                let mut bad = 0;
                for r in verify_pod(&pod, &rd(a.pos.first().unwrap_or_else(|| die("verify-pod <dump>")))) {
                    println!("{:<14} inputs {:>7}  mismatches {}", r.name, r.total, r.mismatches); for f in &r.first { println!("    {}", f); } bad += r.mismatches;
                }
                println!("total mismatches: {}", bad); if bad > 0 { std::process::exit(1); }
            } else {
                let t0 = Instant::now();
                let trials: usize = a.num("--trials", 200000); let seed: u64 = a.num("--seed", 20261219);
                let dir = a.get("--out-dir").cloned().unwrap_or(".".into());
                std::fs::create_dir_all(&dir).ok();
                rogsim_after::pod::OTAWARA.store(a.has("--otawara"), std::sync::atomic::Ordering::Relaxed);
                rogsim_after::pod::OTAWARA_COST.store(a.has("--otawara-cost"), std::sync::atomic::Ordering::Relaxed);
                rogsim_after::pod::TYPED.store(a.has("--typed"), std::sync::atomic::Ordering::Relaxed);
                for (name, v) in rogsim_after::pod::scenarios(&pod, trials, seed) {
                    std::fs::write(format!("{}/{}", dir, name), serde_json::to_string(&v).unwrap()).unwrap_or_else(|e| die(&e.to_string()));
                    println!("wrote {}/{}", dir, name);
                }
                eprintln!("scenarios: {:.2}s", t0.elapsed().as_secs_f64());
            }
        }
        _ => die(&format!("unknown command {}\n{}", argv[0], USAGE)),
    }
}

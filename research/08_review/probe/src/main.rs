//! Review probe: plays the same games as `optimize` (same per-game seeds) for one list and prints aggregate facts
//! and the logs of games matching a filter.
//!   probe --deck F --games N --seed S [--grep REGEX] [--not REGEX] [--show M] [--threads T] [engine settings]
use rogsim::pool;
use rogsim::sim::{self, Cfg, Game};
use rogsim::util::Rng;
use std::collections::BTreeMap;

fn seed_of(seed: u32, g: usize) -> u32 { seed ^ ((g as u32).wrapping_add(1)).wrapping_mul(0x9E3779B1) }

#[derive(Default, Clone)]
struct Agg { n: i64, c: BTreeMap<String, i64>, logs: Vec<(usize, String)> }
impl Agg { fn add(&mut self, k: String) { *self.c.entry(k).or_insert(0) += 1; } }

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let opts = pool::parse_args(&args);
    let mut cfg = Cfg::default();
    for k in Cfg::KEYS { if let Some(v) = pool::opt(&opts, k) { cfg.set(k, v); } }
    let games = pool::opt_num(&opts, "games", 20000.0) as usize;
    let seed = rogsim::util::js_to_u32(pool::opt_num(&opts, "seed", 777.0));
    let threads = pool::opt_num(&opts, "threads", 20.0) as usize;
    let show = pool::opt_num(&opts, "show", 0.0) as usize;
    let grep = pool::opt(&opts, "grep").map(|r| regex::Regex::new(r).unwrap());
    let not = pool::opt(&opts, "not").map(|r| regex::Regex::new(r).unwrap());
    let db = sim::load_cards();
    let deck = sim::load_deck(&std::path::absolute(pool::opt(&opts, "deck").expect("--deck")).unwrap(), &db).unwrap();
    let mut tasks = Vec::new();
    let mut from = 0;
    while from < games { tasks.push((from, (from + 200).min(games))); from += 200; }
    let (deck_r, cfg_r, grep_r, not_r) = (&deck, &cfg, &grep, &not);
    let want_logs = show > 0 || grep.is_some();
    let parts = pool::run(threads, tasks, |(a, b)| {
        let mut ctx = sim::make_ctx(deck_r, cfg_r);
        let mut ag = Agg::default();
        for g in a..b {
            let mut game = Game::new(deck_r, cfg_r, &mut ctx, Rng::new(seed_of(seed, g)));
            game.ctx.budget_hit = false;
            if want_logs { game.log = Some(Vec::new()); game.namer = sim::Namer::for_deck(deck_r); }
            let r = game.run();
            let first = !game.ctx.not_first;
            let bh = game.ctx.budget_hit;
            let log = game.log.take().map(|l| l.join("\n  ")).unwrap_or_default();
            if let Some(re) = grep_r { if !re.is_match(&log) { continue; } }
            if let Some(re) = not_r { if re.is_match(&log) { continue; } }
            ag.n += 1;
            let t = if r.turn != 0 && !r.gris_stuck { r.turn } else { 0 };
            ag.add(format!("turn {t}"));
            ag.add(format!("turn {t} {}", if first { "on the play" } else { "not first" }));
            ag.add(format!("mulls {}", r.mulls));
            ag.add(format!("kept {} cards", r.kept));
            if r.kept_plan == 0 { ag.add("kept without a line".into()); }
            if r.fallbacks > 0 { ag.add("used fallback".into()); }
            if r.powder > 0 { ag.add("powder used".into()); }
            if bh { ag.add("budget hit".into()); }
            if r.gris_stuck { ag.add("gris stuck".into()); }
            if r.fail != sim::Fail::None { ag.add(format!("fail {:?}", r.fail)); }
            if t != 0 {
                let w = sim::KN[r.win as usize];
                ag.add(format!("win {w}"));
                ag.add(format!("win T{t} {w}{}", if first { " (on the play)" } else { "" }));
                if r.beseech { ag.add("via beseech".into()); }
                let lv = sim::bk_level(r.bk);
                ag.add(format!("backup level {lv} T{t}"));
                let names = sim::prot_names(r.bk);
                for nm in &names { ag.add(format!("piece {nm}")); }
                if names.len() == 1 { ag.add(format!("sole piece {}", names[0])); }
                if t <= 2 && names.len() == 1 { ag.add(format!("sole piece byT2 {}", names[0])); }
                if t <= 2 && lv > 0 { ag.add("backup by T2".into()); }
            }
            if ag.logs.len() < show { ag.logs.push((g, format!("turn {} | {}", r.turn, log))); }
        }
        ag
    });
    let mut tot = Agg::default();
    for p in parts { tot.n += p.n; for (k, v) in p.c { *tot.c.entry(k).or_insert(0) += v; } for l in p.logs { if tot.logs.len() < show { tot.logs.push(l); } } }
    println!("{} games, {} matched ({:.2}%)", games, tot.n, 100.0 * tot.n as f64 / games as f64);
    for (k, v) in &tot.c { println!("  {:<60} {:>8}  {:>6.2}% of all  {:>6.2}% of matched", k, v, 100.0 * *v as f64 / games as f64, 100.0 * *v as f64 / tot.n.max(1) as f64); }
    for (g, l) in &tot.logs { println!("\n=== game {g} (seed {seed}): {l}"); }
}

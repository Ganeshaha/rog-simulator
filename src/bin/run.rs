//! Usage:
//!   run                              headline comparison of both decks
//!   run --deck A --games 20000 --floor 4
//!   run --deck B --trace 5           print five full games, line by line (--kinds first lists each card's simulated kind)
//!   run --deck decks/custom/x.txt    any list file in place of A or B
//!   run --deck A --noMull            single-hand analysis: keep every opening seven
//!   run --json out.json              also write the raw counts per deck
//!   run --threads 8 --chunk 25       worker threads (default: every logical CPU) and games per work chunk
//! Any setting of sim::Cfg can be set with --key value (the names in `Cfg::KEYS`).
//! Results depend on --seed, --games and --chunk, not on --threads. `--chunk N` with N = ceil(games / T) gives the same
//! numbers as the original JavaScript runner on T threads.
use mimalloc::MiMalloc;
use rogsim::pool::{self, Tally};
use rogsim::sim::{self, Cfg, Deck, Fail, Game, Namer};
use rogsim::util::{locale_int, pad_start, to_fixed, Rng};
use serde_json::{json, Map, Value};
use std::time::Instant;

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

const DECKS: [(&str, &str, &str); 2] = [("A", "rogsi_classic.txt", "Deck A  Ad Nauseam / Necro"), ("B", "poly_rog.txt", "Deck B  Polymorph (THE BIG G)")];

#[derive(Clone, Default, Debug)]
struct Stats {
    games: i64, turn: [i64; 6], necro_t: [i64; 6], kept: Tally, kept_plan: i64, win: Tally, beseech: i64, consult: i64, pact_gris: i64, gamble_miss: i64,
    gris_stuck: [i64; 6], budget: i64, fallbacks: i64, powder: i64, mulls: i64, cards: i64, nodes: i64,
    bk_free: [i64; 6], bk_any: [i64; 6], bk_free_win: [i64; 6], bk_any_win: [i64; 6], piece: Tally, kept_free: i64, kept_any: i64,
}
impl Stats {
    fn merge(&mut self, b: &Stats) {
        let add = |a: &mut [i64; 6], b: &[i64; 6]| for i in 0..6 { a[i] += b[i]; };
        self.games += b.games; add(&mut self.turn, &b.turn); add(&mut self.necro_t, &b.necro_t); self.kept.merge(&b.kept); self.kept_plan += b.kept_plan;
        self.win.merge(&b.win); self.beseech += b.beseech; self.consult += b.consult; self.pact_gris += b.pact_gris; self.gamble_miss += b.gamble_miss;
        add(&mut self.gris_stuck, &b.gris_stuck); self.budget += b.budget; self.fallbacks += b.fallbacks; self.powder += b.powder; self.mulls += b.mulls;
        self.cards += b.cards; self.nodes += b.nodes; add(&mut self.bk_free, &b.bk_free); add(&mut self.bk_any, &b.bk_any); add(&mut self.bk_free_win, &b.bk_free_win);
        add(&mut self.bk_any_win, &b.bk_any_win); self.piece.merge(&b.piece); self.kept_free += b.kept_free; self.kept_any += b.kept_any;
    }
    fn to_json(&self) -> Value {
        let mut m = Map::new();
        m.insert("games".into(), self.games.into()); m.insert("turn".into(), json!(self.turn)); m.insert("necroT".into(), json!(self.necro_t));
        m.insert("kept".into(), self.kept.to_json()); m.insert("keptPlan".into(), self.kept_plan.into()); m.insert("win".into(), self.win.to_json());
        m.insert("beseech".into(), self.beseech.into()); m.insert("consult".into(), self.consult.into()); m.insert("pactGris".into(), self.pact_gris.into());
        m.insert("gambleMiss".into(), self.gamble_miss.into()); m.insert("grisStuck".into(), json!(self.gris_stuck)); m.insert("budget".into(), self.budget.into());
        m.insert("fallbacks".into(), self.fallbacks.into()); m.insert("powder".into(), self.powder.into()); m.insert("mulls".into(), self.mulls.into());
        m.insert("cards".into(), self.cards.into()); m.insert("nodes".into(), self.nodes.into()); m.insert("bkFree".into(), json!(self.bk_free));
        m.insert("bkAny".into(), json!(self.bk_any)); m.insert("bkFreeWin".into(), json!(self.bk_free_win)); m.insert("bkAnyWin".into(), json!(self.bk_any_win));
        m.insert("piece".into(), self.piece.to_json()); m.insert("keptFree".into(), self.kept_free.into()); m.insert("keptAny".into(), self.kept_any.into());
        Value::Object(m)
    }
}

fn run_batch(deck: &Deck, cfg: &Cfg, games: usize, seed: u32, trace_n: usize) -> Stats {
    let mut ctx = sim::make_ctx(deck, cfg);
    let mut rng = Rng::new(seed);
    let mut st = Stats::default();
    for g in 0..games {
        let mut game = Game::new(deck, cfg, &mut ctx, rng);
        if trace_n > 0 && g < trace_n { game.log = Some(Vec::new()); game.namer = Namer::for_deck(deck); }
        game.ctx.budget_hit = false;
        let r = game.run();
        if let Some(log) = game.log.take() {
            println!("--- game {}: {}\n  {}", g + 1, if r.turn != 0 { format!("win attempt on turn {}", r.turn) } else { format!("no attempt by turn {}", cfg.max_turn) }, log.join("\n  "));
        }
        let budget_hit = game.ctx.budget_hit;
        rng = game.rng;
        st.games += 1;
        st.turn[r.turn as usize] += 1;
        let kk = if r.mulls == 0 { "7 (first)".to_string() } else if r.mulls == 1 { "7 (free)".to_string() } else { r.kept.to_string() };
        st.kept.add(&kk, 1);
        st.mulls += r.mulls as i64;
        st.cards += r.kept as i64;
        if r.kept_plan != 0 { st.kept_plan += 1; }
        if r.turn != 0 {
            if r.necro { st.necro_t[r.turn as usize] += 1; }
            st.win.add(sim::KN[r.win as usize], 1);
            if r.beseech { st.beseech += 1; }
            if r.gris_stuck { st.gris_stuck[r.turn as usize] += 1; }
        }
        if r.turn != 0 && r.bk != 0 {
            let lv = sim::bk_level(r.bk);
            let t = r.turn as usize;
            st.bk_any[t] += 1;
            if !r.necro { st.bk_any_win[t] += 1; }
            if lv == 2 { st.bk_free[t] += 1; if !r.necro { st.bk_free_win[t] += 1; } }
            for nm in sim::prot_names(r.bk) { st.piece.add(nm, 1); }
        }
        if r.kept_bk != 0 { st.kept_any += 1; if sim::bk_level(r.kept_bk) == 2 { st.kept_free += 1; } }
        if r.fail == Fail::Consult { st.consult += 1; }
        if r.fail == Fail::PactGris { st.pact_gris += 1; }
        if r.gamble_miss { st.gamble_miss += 1; }
        if budget_hit { st.budget += 1; }
        st.fallbacks += r.fallbacks as i64;
        st.powder += r.powder as i64;
    }
    st.nodes = ctx.nodes;
    st
}

fn pct(x: i64, n: i64) -> String { pad_start(&format!("{}%", to_fixed(100.0 * x as f64 / n as f64, 1)), 6) }
fn pctt(x: i64, n: i64) -> String { pct(x, n).trim().to_string() }
fn cum(a: &[i64; 6], t: usize) -> i64 { a[1..=t].iter().sum() }

struct Res { t1: f64, t2: f64, t3: f64, w1: f64, w2: f64, w3: f64, f1: f64, f2: f64, f3: f64 }

fn report(label: &str, st: &Stats, cfg: &Cfg) -> Res {
    let n = st.games;
    let (c1, c2, c3) = (st.turn[1], st.turn[1] + st.turn[2], st.turn[1] + st.turn[2] + st.turn[3]);
    let (n1, n2) = (st.necro_t[1], st.necro_t[1] + st.necro_t[2]);
    let se = |p: f64| to_fixed(100.0 * (p * (1.0 - p) / n as f64).sqrt(), 2);
    println!("\n=== {}   ({} games)", label, locale_int(n));
    println!("                      real win    cast Necro    either      |  either, with backup in hand:   free      free or paid");
    let row = |lab: &str, t: usize, c: i64, nn: i64, tail: String| {
        println!("  {}           {}       {}    {}      |                               {}     {}{}", lab, pct(c - nn, n), pct(nn, n), pct(c, n), pct(cum(&st.bk_free, t), n), pct(cum(&st.bk_any, t), n), tail);
    };
    row("on turn 1", 1, c1, n1, String::new());
    row("by turn 2", 2, c2, n2, format!("   (either +/- {})", se(c2 as f64 / n as f64)));
    row("by turn 3", 3, c3, n2 + st.necro_t[3], format!("   (either +/- {})", se(c3 as f64 / n as f64)));
    println!("  real win with backup (free / free or paid):   turn 1: {} / {}   by turn 2: {} / {}   by turn 3: {} / {}",
        pctt(cum(&st.bk_free_win, 1), n), pctt(cum(&st.bk_any_win, 1), n), pctt(cum(&st.bk_free_win, 2), n), pctt(cum(&st.bk_any_win, 2), n),
        pctt(cum(&st.bk_free_win, 3), n), pctt(cum(&st.bk_any_win, 3), n));
    let sh = |x: i64, d: i64| if d != 0 { format!("{}%", to_fixed(100.0 * x as f64 / d as f64, 0)) } else { "-".to_string() };
    println!("  share of attempts that had free backup:   turn 1: {}   turn 2: {}   turn 3: {}     (real wins by turn 2: {}, Necros by turn 2: {})",
        sh(st.bk_free[1], st.turn[1]), sh(st.bk_free[2], st.turn[2]), sh(st.bk_free[3], st.turn[3]),
        sh(cum(&st.bk_free_win, 2), c2 - n2), sh(cum(&st.bk_free, 2) - cum(&st.bk_free_win, 2), n2));
    if !cfg.no_mull {
        let order = ["7 (first)", "7 (free)", "6", "5", "4", "3", "2", "1"];
        let parts: Vec<String> = order.iter().filter(|k| st.kept.get(k) != 0).map(|k| format!("{}: {}", k, pctt(st.kept.get(k), n))).collect();
        println!("  kept hand:                    {}", parts.join("   "));
        println!("  average cards kept:           {}     hands that had a guaranteed line when kept: {}", to_fixed(st.cards as f64 / n as f64, 2), pctt(st.kept_plan, n));
    } else {
        println!("  opening seven already holds a guaranteed line by turn {}: {}", cfg.max_turn, pctt(st.kept_plan, n));
    }
    let wins = st.win.sorted_desc();
    println!("  what was cast:                {}{}", wins.iter().map(|(k, v)| format!("{} {}", k, pctt(*v, c3))).collect::<Vec<_>>().join("  "),
        if st.beseech != 0 { format!("   (via Beseech: {})", pctt(st.beseech, c3)) } else { String::new() });
    let pcs = st.piece.sorted_desc();
    if !pcs.is_empty() { println!("  backup available at the attempt: {}   (% of attempts)", pcs.iter().map(|(k, v)| format!("{} {}", k, pctt(*v, c3))).collect::<Vec<_>>().join("  ")); }
    if !cfg.no_mull { println!("  kept hand held a free backup piece: {}   any backup piece: {}", pctt(st.kept_free, n), pctt(st.kept_any, n)); }
    let gs: i64 = st.gris_stuck.iter().sum();
    let mut extra: Vec<String> = Vec::new();
    if st.consult != 0 { extra.push(format!("Consultation exiled its target (and the library): {}", pctt(st.consult, n))); }
    if st.gamble_miss != 0 { extra.push(format!("Gamble discarded its target: {}", pctt(st.gamble_miss, n))); }
    if st.pact_gris != 0 { extra.push(format!("Tainted Pact exiled Griselbrand with no castable Necropotence after (game lost): {}", pctt(st.pact_gris, n))); }
    if gs != 0 { extra.push(format!("polymorph cast but it would not find Griselbrand: {} of games", pctt(gs, n))); }
    if st.powder != 0 { extra.push(format!("Serum Powder used: {}", pctt(st.powder, n))); }
    if st.budget != 0 { extra.push(format!("search budget hit: {}", st.budget)); }
    if !extra.is_empty() { println!("  notes:                        {}", extra.join("; ")); }
    let nf = n as f64;
    let n3 = n2 + st.necro_t[3];
    Res { t1: c1 as f64 / nf, t2: c2 as f64 / nf, t3: c3 as f64 / nf, w1: (c1 - n1) as f64 / nf, w2: (c2 - n2) as f64 / nf, w3: (c3 - n3) as f64 / nf,
        f1: cum(&st.bk_free, 1) as f64 / nf, f2: cum(&st.bk_free, 2) as f64 / nf, f3: cum(&st.bk_free, 3) as f64 / nf }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let opts = pool::parse_args(&args);
    let mut cfg = Cfg::default();
    for k in Cfg::KEYS { if let Some((_, v)) = opts.iter().find(|(kk, _)| kk == k) { cfg.set(k, v); } }
    sim::default_win_weights(&mut cfg, opts.iter().any(|(k, _)| k == "winWeights")); // research/25: on unless --winWeights false
    let games = pool::opt_num(&opts, "games", 20000.0) as usize;
    let seed = rogsim::util::js_to_u32(pool::opt_num(&opts, "seed", 12345.0));
    let threads = pool::opt_num(&opts, "threads", pool::default_threads() as f64) as usize;
    let chunk = pool::opt_num(&opts, "chunk", 25.0).max(1.0) as usize;
    // --deck A or B, or the path of any list file (shown under its own name)
    let file_deck: Option<(&str, &str, &str)> = pool::opt(&opts, "deck").filter(|d| d.ends_with(".txt")).map(|d| ("list", d, d));
    let deck_keys: Vec<&(&str, &str, &str)> = match pool::opt(&opts, "deck") {
        Some(_) if file_deck.is_some() => file_deck.iter().collect(),
        Some(d) => DECKS.iter().filter(|x| x.0 == d.to_uppercase()).collect(),
        None => DECKS.iter().collect(),
    };
    if deck_keys.is_empty() { eprintln!("No such deck (A or B)."); std::process::exit(1); }
    let root = sim::repo_root();
    let db = sim::load_cards();
    let decks: Vec<Deck> = deck_keys.iter().map(|d| sim::load_deck(&if file_deck.is_some() { std::path::PathBuf::from(d.1) } else { root.join("decks").join(d.1) }, &db).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(1) }).for_cfg(&cfg)).collect();
    if let Some(t) = pool::opt(&opts, "trace") {
        let t: usize = t.parse().unwrap_or(0);
        for (d, deck) in deck_keys.iter().zip(decks) {
            println!("\n##### {}", d.2);
            if pool::opt(&opts, "kinds").is_some() { // --kinds: which kind every card of the list is simulated as
                for (i, n) in deck.names.iter().enumerate() { println!("kind {} = {}", sim::KN[deck.cards[i] as usize], n); }
            }
            let cfg = cfg.clone();
            pool::big_stack(move || { run_batch(&deck, &cfg, t, seed, t); });
        }
        return;
    }
    let t0 = Instant::now();
    // every deck's chunks in one pool, so no core waits for the last chunks of one deck before the next deck starts
    let mut tasks: Vec<(usize, u32, usize)> = Vec::new();
    for di in 0..decks.len() { for (s, n) in pool::chunks(games, seed, chunk) { tasks.push((di, s, n)); } }
    let decks_ref = &decks;
    let cfg_ref = &cfg;
    let parts = pool::run(threads, tasks.clone(), |(di, s, n)| run_batch(&decks_ref[di], cfg_ref, n, s, 0));
    let mut raw: Vec<Stats> = vec![Stats::default(); decks.len()];
    for (i, st) in parts.iter().enumerate() { raw[tasks[i].0].merge(st); }
    let mut res = Vec::new();
    for (i, d) in deck_keys.iter().enumerate() { res.push(report(d.2, &raw[i], &cfg)); }
    if let Some(file) = pool::opt(&opts, "json") {
        let mut m = Map::new();
        for (i, d) in deck_keys.iter().enumerate() { m.insert(d.0.to_string(), raw[i].to_json()); }
        std::fs::write(file, pool::json_pretty(&Value::Object(m), 1)).expect("write json");
    }
    if res.len() == 2 {
        let (a, b) = (&res[0], &res[1]);
        println!("\n=== Difference (A minus B, percentage points)");
        let d = |x: f64, y: f64| pad_start(&to_fixed((x - y) * 100.0, 1), 6);
        println!("  either:                  turn 1: {}     by turn 2: {}     by turn 3: {}", d(a.t1, b.t1), d(a.t2, b.t2), d(a.t3, b.t3));
        println!("  real win:                turn 1: {}     by turn 2: {}     by turn 3: {}", d(a.w1, b.w1), d(a.w2, b.w2), d(a.w3, b.w3));
        println!("  either with free backup: turn 1: {}     by turn 2: {}     by turn 3: {}", d(a.f1, b.f1), d(a.f2, b.f2), d(a.f3, b.f3));
    }
    println!("\n({} s on {} threads)", to_fixed(t0.elapsed().as_secs_f64(), 1), threads);
}

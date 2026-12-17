//! Dack Fayden, Helping Hand: how often is {4}{W}{W} available on turn 1 / by turn 2 / by turn 3?
//!   run_dack                       keep a guaranteed turn 2; at 4 cards or fewer a guaranteed turn 3 is also a keep
//!   run_dack --t3at 7              a guaranteed turn-3 hand is a keep at any size
//!   run_dack --t3at 0              the strict rule of the other decks: keep only a guaranteed turn 2
//!   run_dack --noMull              keep every opening seven
//!   run_dack --trace 5             print five whole games
//!   --games N --seed S --threads T --chunk C, and any config key as --key value
//!
//! Games are split into chunks of `--chunk` games (default 25); chunk i has its own random stream seeded
//! `seed + i*7919`, so the result does not depend on the thread count. With `--chunk` equal to the JS runner's
//! games-per-worker (ceil(games/threads)) the games are exactly the ones that runner played.
use rayon::prelude::*;
use rogsim::dack::{self, batch, Cfg};
use rogsim::util::to_fixed;
use std::collections::HashMap;
use std::time::Instant;

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut opt: HashMap<String, String> = HashMap::new();
    let mut i = 0;
    while i < args.len() {
        if let Some(k) = args[i].strip_prefix("--") {
            let v = if i + 1 < args.len() && !args[i + 1].starts_with("--") { i += 1; args[i].clone() } else { "true".to_string() };
            opt.insert(k.to_string(), v);
        }
        i += 1;
    }
    let mut cfg = Cfg::default();
    for k in dack::CFG_KEYS { if let Some(v) = opt.get(k) { cfg.set(k, v); } }
    // JS: +(opt.x || default) -- any given string (even "0") is used
    let num = |k: &str, d: f64| opt.get(k).map(|v| dack::js_number(v)).unwrap_or(d);
    let games = num("games", 10000.0) as u64;
    let seed = num("seed", 12345.0);
    let cpus = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let threads = (num("threads", cpus as f64) as usize).max(1);
    let chunk = (num("chunk", 25.0) as u64).max(1);

    let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).stack_size(64 << 20).build().expect("thread pool");
    let deck = dack::load_default_deck();

    if let Some(t) = opt.get("trace") {
        let n = dack::js_number(t) as u64;
        // one stream, printed as it goes (on a pool thread for the big stack)
        pool.install(|| { batch::run_batch(&deck, &cfg, n, seed, n, |s| println!("{}", s)); });
        return;
    }
    let t0 = Instant::now();
    let n_chunks = (games + chunk - 1) / chunk;
    let parts: Vec<batch::Stats> = pool.install(|| {
        (0..n_chunks).into_par_iter().map(|i| {
            let g = chunk.min(games - i * chunk);
            batch::run_batch(&deck, &cfg, g, seed + (i as f64) * 7919.0, 0, |_| {})
        }).collect()
    });
    let mut st = batch::Stats::new(&cfg);
    for p in &parts { st.merge(p); }
    print!("{}", batch::report(&st, &cfg));
    println!("\n({} s on {} threads)", to_fixed(t0.elapsed().as_secs_f64(), 1), threads);
}

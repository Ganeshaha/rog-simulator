//! Review tool: paired comparison of two lists (same per-game seeds as `optimize cmp`) with a score in which each
//! protection piece can count a fraction of full protection.
//!   pcmp --deck A --with B --games N --seed S [--weights 1.25,1,0.25] [--noBackup 0.5] [--pw "Mental Misstep=0,Vexing Bauble=0.5"] [engine settings]
//! value(game) = w[turn] * (nb + (1-nb) * max over pieces present of pw[piece]); pieces not named count 1.
use rogsim::pool;
use rogsim::sim::{self, Cfg, Deck, Game};
use rogsim::util::Rng;

fn seed_of(seed: u32, g: usize) -> u32 { seed ^ ((g as u32).wrapping_add(1)).wrapping_mul(0x9E3779B1) }
fn names(file: &str, db: &sim::CardDb) -> Vec<String> { sim::load_deck(&std::path::absolute(file).unwrap(), db).unwrap().names }

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let opts = pool::parse_args(&args);
    let mut cfg = Cfg::default();
    for k in Cfg::KEYS { if let Some(v) = pool::opt(&opts, k) { cfg.set(k, v); } }
    let games = pool::opt_num(&opts, "games", 20000.0) as usize;
    let seed = rogsim::util::js_to_u32(pool::opt_num(&opts, "seed", 777.0));
    let threads = pool::opt_num(&opts, "threads", 20.0) as usize;
    let w: Vec<f64> = pool::opt(&opts, "weights").unwrap_or("1.25,1,0.25").split(',').map(|x| x.parse().unwrap()).collect();
    let nb = pool::opt_num(&opts, "noBackup", 0.5);
    let mut pw = vec![1.0f64; sim::PROT_NAMES.len()];
    if let Some(s) = pool::opt(&opts, "pw") {
        for kv in s.split(',') {
            let (k, v) = kv.split_once('=').expect("pw: name=weight");
            let hits: Vec<usize> = (0..sim::PROT_NAMES.len()).filter(|&i| sim::PROT_NAMES[i].starts_with(k.trim())).collect();
            assert!(!hits.is_empty(), "no piece named {k}");
            for i in hits { pw[i] = v.trim().parse().unwrap(); }
        }
    }
    let db = sim::load_cards();
    let base = names(pool::opt(&opts, "deck").expect("--deck"), &db);
    let lists: Vec<Vec<String>> = match pool::opt(&opts, "with") {
        Some(f) => {
            let other = names(f, &db);
            assert_eq!(other.len(), base.len());
            let mut left = other.clone();
            let mut al: Vec<Option<String>> = base.iter().map(|n| left.iter().position(|x| x == n).map(|i| left.remove(i))).collect();
            for a in al.iter_mut() { if a.is_none() { *a = Some(left.remove(0)); } }
            vec![base.clone(), al.into_iter().map(|a| a.unwrap()).collect()]
        }
        None => vec![base.clone()],
    };
    let decks: Vec<Deck> = lists.iter().map(|l| sim::deck_from_names(l, &db).unwrap()).collect();
    let mut tasks = Vec::new();
    for li in 0..decks.len() { let mut from = 0; while from < games { tasks.push((li, from, (from + 200).min(games))); from += 200; } }
    let (dr, cr, pwr, wr) = (&decks, &cfg, &pw, &w);
    let parts = pool::run(threads, tasks.clone(), |(li, a, b)| {
        let mut ctx = sim::make_ctx(&dr[li], cr);
        let mut out: Vec<(f64, u8, bool)> = Vec::with_capacity(b - a);
        for g in a..b {
            let mut game = Game::new(&dr[li], cr, &mut ctx, Rng::new(seed_of(seed, g)));
            let r = game.run();
            let t = if r.turn != 0 && !r.gris_stuck { r.turn as usize } else { 0 };
            let mut best = 0.0f64;
            for i in 0..pwr.len() { if r.bk & (1 << i) != 0 { best = best.max(pwr[i]); } }
            let v = if t == 0 { 0.0 } else { wr[t - 1] * (nb + (1.0 - nb) * best) };
            out.push((v, t as u8, best > 0.0));
        }
        out
    });
    let mut res: Vec<Vec<(f64, u8, bool)>> = vec![Vec::new(); decks.len()];
    for (i, p) in parts.into_iter().enumerate() { res[tasks[i].0].extend(p); }
    let n = games as f64;
    for (li, r) in res.iter().enumerate() {
        let sc: f64 = r.iter().map(|x| x.0).sum::<f64>() / n;
        let t1 = r.iter().filter(|x| x.1 == 1).count() as f64 / n;
        let t2 = r.iter().filter(|x| x.1 >= 1 && x.1 <= 2).count() as f64 / n;
        let t3 = r.iter().filter(|x| x.1 >= 1).count() as f64 / n;
        let bk = r.iter().filter(|x| x.1 >= 1 && x.1 <= 2 && x.2).count() as f64 / n;
        println!("list {}: T1 {:.2}  by T2 {:.2}  by T3 {:.2}  weighted-backup-any by T2 {:.2}  score {:.2}", li + 1, 100.0 * t1, 100.0 * t2, 100.0 * t3, 100.0 * bk, 100.0 * sc);
    }
    if res.len() == 2 {
        let (mut s, mut s2) = (0.0, 0.0);
        for i in 0..games { let x = res[1][i].0 - res[0][i].0; s += x; s2 += x * x; }
        let d = s / n;
        let se = ((s2 / n - d * d).max(0.0) / n).sqrt();
        println!("second minus first: score {:+.3} +/- {:.3}  (z {:+.1})", 100.0 * d, 100.0 * se, d / se.max(1e-12));
    }
}

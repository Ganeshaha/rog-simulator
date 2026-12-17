//! Which cards make a list faster? Everything here is measured with paired games: game number g always gets the same
//! random stream, and a swap replaces a card in place, so two lists that differ by one card play the same shuffles and
//! differ only in the games where that card mattered. That makes a one-card change measurable in a few thousand games.
//!
//!   optimize stats --deck decks/poly_rog.txt                      the list's own numbers
//!   optimize cuts  --deck decks/poly_rog.txt                      what each card is worth (card -> blank)
//!   optimize adds  --deck decks/poly_rog.txt --cands file --slot "Mindbreak Trap"
//!                                                                 what each candidate is worth in that slot
//!   optimize cmp   --deck a.txt --with b.txt                      two lists of the same size against each other
//!   optimize climb --deck decks/poly_rog.txt --cands file --out decks/custom/new.txt
//!                                                                 swap weak cards for better candidates until nothing helps
//!   optimize packs --deck decks/poly_rog.txt --packs file         what whole groups of cards are worth together. Each line of
//!                                                                 the file is "cut Name: A; B" (the list against the list with A
//!                                                                 and B blank), "cut Name: A; B => X; Y" (against the list with
//!                                                                 X and Y in their place) or "add Name: A; B => X; Y" (the list
//!                                                                 with X and Y instead of A and B, against the list as it is)
//!   optimize whatif --deck decks/poly_rog.txt --alt tappedLands=0   one list under two settings, on the same shuffles: which games
//!                                                                 change turn. --alt takes key=value pairs, comma separated;
//!                                                                 --show 5 prints the first games that get faster, both ways
//! Options: --games 4000  --seed 777  --threads N (default: every logical CPU)  --json out.json, and any setting of the
//! engine (--wheel 1 ...).
//!   --weights 1,0.667,0.333   score of an attempt on turn 1, 2, 3 (the default is 1, 2/3, 1/3)
//!   --necroWeight 1           a Necropotence attempt counts this fraction of a real win
//!   --noBackup 1              an attempt cast with no protection in hand (free, or a one-mana counter with the mana for
//!                             it) counts this fraction of a protected one
//!   --resist file.json        instead of --noBackup: each attempt counts for the chance that it resolves against three
//!                             opponents, by turn, by the kind of win and by what our backup is (the file is written by
//!                             research/10_opponents/resist.py from tournament lists; see resist_table below)
//! cuts and adds: --keep file   cards that are not measured (cuts) because they are never cut
//!   --stop            stop each card early, once its value is known well enough: games are played in rounds of --round
//!                     (2000), and a card is finished when the +/- of its score is no more than --tol (0.04 points) or
//!                     --rel (0.1) of the value itself, whichever is larger. --games is then the most any card gets. No
//!                     game is played differently; a card that stops early is measured on the first games of the run.
//!                     A card that has changed no game yet is not stopped on that alone (it needs about 6000 games).
//! climb only: --verify 20000 (games for the check each swap must pass)  --z 1.5 (how many standard errors a swap must
//!   gain)  --keep file (cards that are never cut; Griselbrand never is)  --rounds 12  --title "name of the new list"
//!
//! Score of a game: 1 for an attempt (a win, or Necropotence) on turn 1, 2/3 on turn 2, 1/3 on turn 3, 0 without one.
//! Its average is the mean of "on turn 1", "by turn 2" and "by turn 3". A polymorph that cannot find Griselbrand scores 0.
//! A name written as #KIND (for example #BLANK_0) is a card of that simulator kind; #BLANK_0 is a card that does nothing.
//!
//! climb: each round measures what every card of the list is worth (against a blank) and what every candidate would be
//! worth in the weakest slot, then tries the swaps "best candidate for weakest card" in order. A swap is kept only when
//! the new list beats the old one on --verify paired games by --z standard errors. Cards that are cut go back among the
//! candidates. It stops when a round keeps no swap. The games used to choose are also the games used to measure, so
//! check the final list on another --seed.
//!
//! stats, cuts, adds and cmp give the same numbers as tools/optimize.js did for the same --games, --seed and settings.
use mimalloc::MiMalloc;
use rogsim::pool;
use rogsim::sim::{self, CardDb, Cfg, Deck, Game};
use rogsim::util::{js_to_u32, locale_int, pad_end, pad_start, to_fixed, Rng};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::path::Path;
use std::sync::OnceLock;
use std::time::Instant;

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

const BLANK: &str = "#BLANK_0";
/// games per work chunk; each chunk starts a fresh engine context, as each message to a JavaScript worker did
const CHUNK: usize = 200;

fn seed_of(seed: u32, g: usize) -> u32 { seed ^ ((g as u32).wrapping_add(1)).wrapping_mul(0x9E3779B1) }

fn to_deck(names: &[String], db: &CardDb) -> Result<Deck, String> {
    let mut cards = Vec::with_capacity(names.len());
    for name in names {
        if let Some(kind) = name.strip_prefix('#') {
            cards.push(sim::kid(kind).ok_or_else(|| format!("Unknown kind: {name}"))?);
            continue;
        }
        let info = db.get(name).ok_or_else(|| format!("Unknown card: {name}"))?;
        let key = sim::classify(name, info).key;
        cards.push(sim::kid(&key).ok_or_else(|| format!("no kind {key}"))?);
    }
    Ok(Deck { file: None, cards, names: names.to_vec(), commanders: Vec::new() })
}

/// Sixteen bits per game: turn | necro<<2 | notFound<<3 | failed<<4 | backup<<5, and above them what the backup is:
/// counterspells that cost two or more or nothing (0..3)<<8 | one-mana counterspells (0..2)<<10 | Mental Misstep<<12 |
/// Daze<<13 | Vexing Bauble<<14 | Defense Grid or Conqueror's Flail<<15.
fn sim_chunk(deck: &Deck, cfg: &Cfg, seed: u32, from: usize, to: usize) -> Vec<u16> {
    let mut ctx = sim::make_ctx(deck, cfg);
    let mut out = Vec::with_capacity(to - from);
    for g in from..to {
        let mut game = Game::new(deck, cfg, &mut ctx, Rng::new(seed_of(seed, g)));
        let r = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| game.run())) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("(game {g}, seed {seed}, list: {})", deck.names.join("; "));
                std::panic::resume_unwind(e)
            }
        };
        let b = r.turn
            | if r.necro { 4 } else { 0 }
            | if r.gris_stuck { 8 } else { 0 }
            | if r.fail != sim::Fail::None { 16 } else { 0 }
            | ((sim::bk_level(r.bk) as i32) << 5);
        let strong = (r.bk & (sim::P_FOW | sim::P_PACT | sim::P_FIERCE | sim::P_SWAT | sim::P_MISDIR | sim::P_CMDR | sim::P_FON | sim::P_SHOAL)).count_ones().min(3) as i32;
        let cheap = (r.bk & (sim::P_CTRU | sim::P_BLAST)).count_ones() as i32;
        let cls = strong | (cheap << 2) | if r.bk & sim::P_MISSTEP != 0 { 16 } else { 0 } | if r.bk & sim::P_DAZE != 0 { 32 } else { 0 }
            | if r.bk & sim::P_BAUBLE != 0 { 64 } else { 0 } | if r.bk & (sim::P_GRID | sim::P_FLAIL) != 0 { 128 } else { 0 };
        out.push((b | (cls << 8)) as u16);
    }
    out
}

/// Every list the run needs, simulated together on one pool: results per list, `games` bytes each.
fn run_lists(lists: &[Vec<String>], db: &CardDb, cfg: &Cfg, seed: u32, games: usize, threads: usize) -> Vec<Vec<u16>> { run_range(lists, db, cfg, seed, 0, games, threads) }
/// The same for games `first..games` only.
fn run_range(lists: &[Vec<String>], db: &CardDb, cfg: &Cfg, seed: u32, first: usize, games: usize, threads: usize) -> Vec<Vec<u16>> {
    let decks: Vec<Deck> = lists.iter().map(|l| to_deck(l, db).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(1) })).collect();
    let mut tasks = Vec::new();
    for li in 0..lists.len() {
        let mut from = first;
        while from < games { tasks.push((li, from, (from + CHUNK).min(games))); from += CHUNK; }
    }
    let decks_ref = &decks;
    let parts = pool::run(threads, tasks.clone(), |(li, from, to)| sim_chunk(&decks_ref[li], cfg, seed, from, to));
    let mut out = vec![Vec::with_capacity(games - first); lists.len()];
    for (i, p) in parts.into_iter().enumerate() { out[tasks[i].0].extend(p); }
    out
}

/// Score of an attempt on turn 1, 2, 3 (index 0 unused) and the factor for a Necropotence attempt.
static WEIGHTS: OnceLock<([f64; 4], f64, f64)> = OnceLock::new();
const DEFAULT_WEIGHTS: [f64; 4] = [0.0, 3.0 / 3.0, 2.0 / 3.0, 1.0 / 3.0];
fn weights() -> &'static ([f64; 4], f64, f64) { WEIGHTS.get_or_init(|| (DEFAULT_WEIGHTS, 1.0, 1.0)) }
/// Results per list, kept for the whole run: a list is only ever simulated once per game count.
struct Lab<'a> { db: &'a CardDb, cfg: &'a Cfg, seed: u32, threads: usize, memo: HashMap<(Vec<String>, usize), std::rc::Rc<Vec<u16>>>, sims: usize }
impl Lab<'_> {
    fn run(&mut self, lists: &[Vec<String>], games: usize) -> Vec<std::rc::Rc<Vec<u16>>> {
        let mut todo: Vec<Vec<String>> = Vec::new();
        for l in lists { if !self.memo.contains_key(&(l.clone(), games)) && !todo.contains(l) { todo.push(l.clone()); } }
        if !todo.is_empty() {
            self.sims += todo.len() * games;
            let res = run_lists(&todo, self.db, self.cfg, self.seed, games, self.threads);
            for (l, r) in todo.into_iter().zip(res) { self.memo.insert((l, games), std::rc::Rc::new(r)); }
        }
        lists.iter().map(|l| self.memo[&(l.clone(), games)].clone()).collect()
    }
    fn one(&mut self, list: &[String], games: usize) -> std::rc::Rc<Vec<u16>> { self.run(&[list.to_vec()], games).pop().unwrap() }
}

/// --resist file: the chance that an attempt resolves, [Necropotence?][turn][what our backup is] (see resist_table).
type Resist = Box<[[[f64; 256]; 4]; 2]>;
static RESIST: OnceLock<Option<Resist>> = OnceLock::new();
fn resist() -> &'static Option<Resist> { RESIST.get_or_init(|| None) }
/// Our side of a counterspell fight, from the per-game class bits.
#[derive(Clone, Copy)]
struct Ours { strong: i64, cheap: i64, misstep: bool, daze: bool }
/// Does the attempt resolve when the opponents hold `free` free counterspells, `paid` one-mana stops with the mana open
/// and `mis` Mental Missteps? Each of ours answers one of theirs: the dearer ones first, then Daze (it works with chance
/// `daze`), then the one-mana ones, which their Missteps answer in turn. Our own Misstep answers a one-mana stop or a Misstep.
fn fight(o: Ours, daze: f64, free: i64, paid: i64, mis: i64) -> f64 {
    let left = |d: i64| -> f64 {
        let k = free + paid - o.strong - d;
        if k <= 0 { return 1.0; }
        let own_mis = if o.misstep && (paid >= 1 || mis >= 1) { 1 } else { 0 };
        if k + mis <= o.cheap + own_mis { 1.0 } else { 0.0 }
    };
    if o.daze { daze * left(1) + (1.0 - daze) * left(0) } else { left(0) }
}
/// The same with Defense Grid / Conqueror's Flail or Vexing Bauble in play. Untouched, the first two stop everything and
/// the Bauble every free spell. With chance `answer` an opponent who can counters the piece itself when it is cast
/// (a Misstep for the Bauble if they have one, else a free counterspell), and the fight goes on without it.
fn stand(o: Ours, daze: f64, answer: f64, free: i64, paid: i64, mis: i64, grid: bool, bauble: bool) -> f64 {
    if grid {
        return if free >= 1 { answer * stand(o, daze, answer, free - 1, paid, mis, false, bauble) + (1.0 - answer) } else { 1.0 };
    }
    if bauble {
        let through = fight(o, daze, 0, paid, 0);
        return if mis >= 1 { answer * fight(o, daze, free, paid, mis - 1) + (1.0 - answer) * through }
            else if free >= 1 { answer * fight(o, daze, free - 1, paid, mis) + (1.0 - answer) * through }
            else { through };
    }
    fight(o, daze, free, paid, mis)
}
/// Reads the opponents' model (research/10_opponents/resist.py writes it):
/// {"q": {"1": .., "2": .., "3": ..}, "daze": .., "answer": .., "pods": {"poly": {"1": [[free, paid, missteps, p], ...], ...}, "necro": {...}}}
/// "pods": for a polymorph and for Necropotence, on our turn 1, 2 and 3, the chance that the three opponents between them
/// hold that many free counterspells, one-mana stops and Mental Missteps. q: the chance that a one-mana stop is live (its
/// owner kept the mana open).
fn resist_table(file: &str) -> Resist {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(file).unwrap_or_else(|e| { eprintln!("--resist {file}: {e}"); std::process::exit(1) })).expect("--resist: not JSON");
    let daze = v["daze"].as_f64().expect("--resist: daze");
    let answer = v["answer"].as_f64().expect("--resist: answer");
    let mut t: Resist = Box::new([[[1.0f64; 256]; 4]; 2]);
    for (wi, win) in ["poly", "necro"].iter().enumerate() {
        for turn in 1..=3usize {
            let q = v["q"][turn.to_string()].as_f64().expect("--resist: q");
            let pods = v["pods"][*win][turn.to_string()].as_array().expect("--resist: pods");
            for c in 0..256usize {
                let o = Ours { strong: (c & 3) as i64, cheap: ((c >> 2) & 3) as i64, misstep: c & 16 != 0, daze: c & 32 != 0 };
                let (bauble, grid) = (c & 64 != 0, c & 128 != 0);
                let mut p_ok = 0.0;
                for e in pods {
                    let (f, m, x, p) = (e[0].as_i64().unwrap(), e[1].as_i64().unwrap(), e[2].as_i64().unwrap(), e[3].as_f64().unwrap());
                    for j in 0..=m {      // j of their m one-mana stops are live
                        let mut w = q.powi(j as i32) * (1.0 - q).powi((m - j) as i32);
                        for i in 0..j { w *= (m - i) as f64 / (i + 1) as f64; }
                        if w > 0.0 { p_ok += p * w * stand(o, daze, answer, f, j, x, grid, bauble); }
                    }
                }
                t[wi][turn][c] = p_ok;
            }
        }
    }
    t
}
/// The chance that the attempt of this game resolves (1 without --resist).
fn resolves(b: u16) -> f64 { match resist() { Some(t) => t[((b >> 2) & 1) as usize][(b & 3) as usize][(b >> 8) as usize], None => 1.0 } }
fn val(b: u16) -> f64 {
    if (b & 3) != 0 && (b & 8) == 0 {
        let (w, nw, nb) = weights();
        let mut v = w[(b & 3) as usize];
        if b & 4 != 0 && *nw != 1.0 { v *= nw; }
        if resist().is_some() { v *= resolves(b); }
        else if (b >> 5) & 3 == 0 && *nb != 1.0 { v *= nb; }
        v
    } else { 0.0 }
}

/// The numbers of one list: shares of games, as fractions.
struct St { n: usize, res_necro: [f64; 3], res: [f64; 3], by: [f64; 3], win: [f64; 3], necro: [f64; 3], stuck: [f64; 3], free: [f64; 3], any: [f64; 3], fail: f64, score: f64 }
fn stats(buf: &[u16]) -> St {
    let n = buf.len();
    let (mut t_, mut win, mut necro, mut stuck, mut free, mut any) = ([0i64; 4], [0i64; 4], [0i64; 4], [0i64; 4], [0i64; 4], [0i64; 4]);
    let (mut fail, mut score, mut res, mut res_n) = (0i64, 0.0f64, [0.0f64; 4], [0.0f64; 4]);
    for &b in buf {
        let t = (b & 3) as usize;
        if b & 16 != 0 { fail += 1; }
        if t == 0 { continue; }
        if b & 8 != 0 { stuck[t] += 1; continue; }
        t_[t] += 1;
        if b & 4 != 0 { necro[t] += 1; } else { win[t] += 1; }
        if (b >> 5) & 3 == 2 { free[t] += 1; }
        if (b >> 5) & 3 != 0 { any[t] += 1; }
        score += val(b);
        res[t] += resolves(b);
        if b & 4 != 0 { res_n[t] += resolves(b); }
    }
    let nf = n as f64;
    let cum = |a: &[i64; 4]| [a[1] as f64 / nf, (a[1] + a[2]) as f64 / nf, (a[1] + a[2] + a[3]) as f64 / nf];
    St { n, res_necro: [res_n[1] / nf, (res_n[1] + res_n[2]) / nf, (res_n[1] + res_n[2] + res_n[3]) / nf], res: [res[1] / nf, (res[1] + res[2]) / nf, (res[1] + res[2] + res[3]) / nf], by: cum(&t_), win: cum(&win), necro: cum(&necro), stuck: cum(&stuck), free: cum(&free), any: cum(&any), fail: fail as f64 / nf, score: score / nf }
}

/// Paired difference a - b of the score and of the three "by turn" shares.
struct Diff { n: usize, d: f64, se: f64, by: [f64; 3], se_by: [f64; 3] }
fn diff(a: &[u16], b: &[u16]) -> Diff {
    let n = a.len();
    let nf = n as f64;
    let (mut s, mut s2) = (0.0f64, 0.0f64);
    let (mut sb, mut sb2) = ([0.0f64; 3], [0.0f64; 3]);
    for i in 0..n {
        let x = val(a[i]) - val(b[i]);
        s += x;
        s2 += x * x;
        let ta = if (a[i] & 3) != 0 && (a[i] & 8) == 0 { a[i] & 3 } else { 9 };
        let tb = if (b[i] & 3) != 0 && (b[i] & 8) == 0 { b[i] & 3 } else { 9 };
        for t in 1..=3u16 {
            let y = (if ta <= t { 1.0 } else { 0.0 }) - (if tb <= t { 1.0 } else { 0.0 });
            sb[t as usize - 1] += y;
            sb2[t as usize - 1] += y * y;
        }
    }
    let se = |sum: f64, sq: f64| ((sq / nf - (sum / nf) * (sum / nf)).max(0.0) / nf).sqrt();
    Diff { n, d: s / nf, se: se(s, s2), by: sb.map(|x| x / nf), se_by: [se(sb[0], sb2[0]), se(sb[1], sb2[1]), se(sb[2], sb2[2])] }
}

/// Turn of the attempt in a game's byte: 1..3, or 0 for none (or a polymorph that cannot find Griselbrand).
fn turn_of(b: u16) -> usize { if (b & 3) != 0 && (b & 8) == 0 { (b & 3) as usize } else { 0 } }
/// Games by turn in `a` (rows) and in `b` (columns): 1, 2, 3, none.
fn moves(a: &[u16], b: &[u16]) -> [[i64; 4]; 4] {
    let mut m = [[0i64; 4]; 4];
    for i in 0..a.len().min(b.len()) { m[(turn_of(a[i]) + 3) % 4][(turn_of(b[i]) + 3) % 4] += 1; }
    m
}
fn print_moves(m: &[[i64; 4]; 4], from: &str, to: &str) {
    let n: i64 = m.iter().flatten().sum();
    let names = ["turn 1", "turn 2", "turn 3", "none"];
    println!("  Games by turn of the attempt: rows {from}, columns {to}");
    println!("  {}{}", pad_end("", 10), names.iter().map(|x| pad_start(x, 10)).collect::<String>());
    for r in 0..4 { println!("  {}{}", pad_end(names[r], 10), (0..4).map(|c| pad_start(&locale_int(m[r][c]), 10)).collect::<String>()); }
    let (mut fast, mut slow) = (0i64, 0i64);
    for r in 0..4 { for c in 0..4 { if c < r { fast += m[r][c]; } else if c > r { slow += m[r][c]; } } }
    println!("  earlier in the second: {} ({}%)   later: {} ({}%)   same turn: {}%", locale_int(fast), to_fixed(100.0 * fast as f64 / n as f64, 2),
        locale_int(slow), to_fixed(100.0 * slow as f64 / n as f64, 2), to_fixed(100.0 * (n - fast - slow) as f64 / n as f64, 2));
}
fn moves_json(m: &[[i64; 4]; 4]) -> Value { Value::Array(m.iter().map(|r| json!(r.to_vec())).collect()) }
/// One game again, with its log.
fn replay(deck: &Deck, cfg: &Cfg, seed: u32, g: usize) -> (i32, Vec<String>) {
    let mut ctx = sim::make_ctx(deck, cfg);
    let mut game = Game::new(deck, cfg, &mut ctx, Rng::new(seed_of(seed, g)));
    game.log = Some(Vec::new());
    game.namer = sim::Namer::for_deck(deck);
    let r = game.run();
    (r.turn as i32, game.log.take().unwrap_or_default())
}

/// --show N: the first N games whose attempt comes earlier in the second run (--showDir later: later), replayed with their logs.
/// --showFrom g starts at game g; --showTurn t keeps the games whose earlier attempt is on turn t.
#[allow(clippy::too_many_arguments)]
fn show_games(opts: &[(String, String)], a: &[u16], b: &[u16], da: &Deck, ca: &Cfg, db_: &Deck, cb: &Cfg, seed: u32, la: &str, lb: &str) {
    let show = pool::opt_num(opts, "show", 0.0) as usize;
    if show == 0 { return; }
    let later = pool::opt(opts, "showDir") == Some("later");
    let from = pool::opt_num(opts, "showFrom", 0.0) as usize;
    let want_t = pool::opt_num(opts, "showTurn", 0.0) as usize;
    let names = ["turn 1", "turn 2", "turn 3", "no attempt"];
    let mut left = show;
    for g in from..a.len().min(b.len()) {
        let (ta, tb) = ((turn_of(a[g]) + 3) % 4, (turn_of(b[g]) + 3) % 4);
        if ta == tb || (tb > ta) != later || (want_t != 0 && ta.min(tb) + 1 != want_t) { continue; }
        let (_, xa) = replay(da, ca, seed, g);
        let (_, xb) = replay(db_, cb, seed, g);
        println!("\n=== game {g}: {} {la}, {} {lb}\n--- {la}\n  {}\n--- {lb}\n  {}", names[ta], names[tb], xa.join("\n  "), xb.join("\n  "));
        left -= 1;
        if left == 0 { break; }
    }
}

/// A JavaScript number as JSON.stringify writes it (whole numbers without ".0").
fn jn(x: f64) -> Value { if x.fract() == 0.0 && x.abs() < 9e15 { json!(x as i64) } else { json!(x) } }
fn jn3(a: &[f64; 3]) -> Value { Value::Array(a.iter().map(|&x| jn(x)).collect()) }
fn st_json(s: &St) -> Value {
    let mut m = Map::new();
    m.insert("n".into(), json!(s.n));
    m.insert("by".into(), jn3(&s.by));
    m.insert("win".into(), jn3(&s.win));
    m.insert("necro".into(), jn3(&s.necro));
    m.insert("stuck".into(), jn3(&s.stuck));
    m.insert("free".into(), jn3(&s.free));
    m.insert("any".into(), jn3(&s.any));
    m.insert("fail".into(), jn(s.fail));
    m.insert("score".into(), jn(s.score));
    if resist().is_some() { m.insert("resolves".into(), jn3(&s.res)); m.insert("resolvesNecro".into(), jn3(&s.res_necro)); }
    Value::Object(m)
}
fn diff_json(x: &Diff) -> Value {
    let mut m = Map::new();
    m.insert("d".into(), jn(x.d));
    m.insert("se".into(), jn(x.se));
    m.insert("by".into(), jn3(&x.by));
    m.insert("seBy".into(), jn3(&x.se_by));
    Value::Object(m)
}

fn swap(names: &[String], out: &str, inn: &str) -> Vec<String> {
    let i = names.iter().position(|n| n == out).unwrap_or_else(|| { eprintln!("{out} is not in the list"); std::process::exit(1) });
    let mut c = names.to_vec();
    c[i] = inn.to_string();
    c
}
fn pc(x: f64, w: usize) -> String { pad_start(&to_fixed(100.0 * x, 1), w) }
fn sg(x: f64) -> String { format!("{}{}", if x >= 0.0 { "+" } else { "" }, to_fixed(100.0 * x, 2)) }
fn line(st: &St) -> String {
    // with --noBackup the line also gives the share of games with any protection at the attempt (free or paid)
    let any = if weights().2 != 1.0 || resist().is_some() { format!(", any backup T1 {} by T2 {} by T3 {}", pc(st.any[0], 5), pc(st.any[1], 5), pc(st.any[2], 5)) } else { String::new() };
    let any = if resist().is_some() { format!("{any}; resolves T1 {} by T2 {} by T3 {}", pc(st.res[0], 5), pc(st.res[1], 5), pc(st.res[2], 5)) } else { any };
    format!("T1 {}   by T2 {}   by T3 {}   score {}   (win {}/{}/{}, Necro {}/{}/{}; not found {}, free backup by T2 {}{})",
        pc(st.by[0], 5), pc(st.by[1], 5), pc(st.by[2], 5), pc(st.score, 5), pc(st.win[0], 5), pc(st.win[1], 5), pc(st.win[2], 5),
        pc(st.necro[0], 5), pc(st.necro[1], 5), pc(st.necro[2], 5), pc(st.stuck[2], 4), pc(st.free[1], 5), any)
}
/// A plain list of names: "4 Dark Ritual" or "Dark Ritual", # comments, ~~ headers skipped, #KIND kept.
fn read_list(file: &Path) -> Vec<String> {
    let txt = std::fs::read_to_string(file).unwrap_or_else(|e| { eprintln!("{}: {e}", file.display()); std::process::exit(1) });
    let comment = regex::Regex::new(r"\s+#.*$").unwrap();
    let kind = regex::Regex::new(r"^#[A-Z0-9_]+$").unwrap();
    let counted = regex::Regex::new(r"^(\d+)\s+(.+)$").unwrap();
    let mut out = Vec::new();
    for raw in txt.split('\n') {
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        let l = comment.replace(raw, "");
        let l = l.trim();
        if l.is_empty() || l.starts_with("~~") || (l.starts_with('#') && !kind.is_match(l)) { continue; }
        let name = match counted.captures(l) { Some(m) => m.get(2).unwrap().as_str().to_string(), None => l.to_string() };
        out.push(name.split(" // ").next().unwrap().trim().to_string());
    }
    out
}
fn load_names(file: &Path, db: &CardDb) -> Vec<String> {
    sim::load_deck(file, db).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(1) }).names
}
fn uniq(v: &[String]) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    v.iter().filter(|n| seen.insert(n.as_str())).cloned().collect()
}

struct ClimbOpts { games: usize, verify: usize, z: f64, rounds: usize }
/// See the notes at the top of the file. Returns the final list and a log of the swaps kept.
fn climb(lab: &mut Lab, base: &[String], cands: &[String], keep: &[String], o: &ClimbOpts) -> (Vec<String>, Vec<Value>) {
    let mut cur = base.to_vec();
    let mut pool: Vec<String> = cands.iter().filter(|n| !cur.contains(n)).cloned().collect();
    let mut log: Vec<Value> = Vec::new();
    let locked = |n: &str| n == "Griselbrand" || keep.iter().any(|k| k == n);
    for round in 1..=o.rounds {
        let b0 = lab.one(&cur, o.games);
        let free: Vec<String> = uniq(&cur).into_iter().filter(|n| !locked(n)).collect();
        if free.is_empty() || pool.is_empty() { break; }
        let cut_lists: Vec<Vec<String>> = free.iter().map(|n| swap(&cur, n, BLANK)).collect();
        let cut_res = lab.run(&cut_lists, o.games);
        let mut cuts: Vec<(String, f64)> = free.iter().zip(&cut_res).map(|(n, r)| (n.clone(), diff(&b0, r).d)).collect();
        cuts.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        let slot = cuts[0].0.clone();
        let empty = lab.one(&swap(&cur, &slot, BLANK), o.games);
        let add_lists: Vec<Vec<String>> = pool.iter().map(|n| swap(&cur, &slot, n)).collect();
        let add_res = lab.run(&add_lists, o.games);
        let mut adds: Vec<(String, f64)> = pool.iter().zip(&add_res).map(|(n, r)| (n.clone(), diff(r, &empty).d)).collect();
        adds.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        println!("round {round}: {}", line(&stats(&lab.one(&cur, o.verify))));
        let (mut kept, mut misses, mut ci) = (0, 0, 0);
        for (a, av) in &adds {
            if ci >= cuts.len() || misses >= 4 { break; }
            let (c, cv) = &cuts[ci];
            if av - cv <= 0.0003 { break; }
            let next = swap(&cur, c, a);
            let x = diff(&lab.one(&next, o.verify), &lab.one(&cur, o.verify));
            let ok = x.d > o.z * x.se;
            println!("  {} {} -> {}   expected {} ({} - {}), measured {} +/- {}   by T2 {}", if ok { "swap" } else { "    no" }, c, a, sg(av - cv), sg(*av), sg(*cv),
                sg(x.d), to_fixed(100.0 * x.se, 2), sg(x.by[1]));
            if ok {
                log.push(json!({ "round": round, "out": c, "in": a, "x": diff_json(&x) }));
                pool.retain(|n| n != a);
                if !c.starts_with('#') { pool.push(c.clone()); }
                cur = next;
                kept += 1; misses = 0; ci += 1;
            } else { misses += 1; }
        }
        if kept == 0 { break; }
    }
    (cur, log)
}

fn usage() -> ! {
    println!("{}", include_str!("optimize.rs").lines().take_while(|l| l.starts_with("//!")).map(|l| l.trim_start_matches("//!").strip_prefix(' ').unwrap_or("")).collect::<Vec<_>>().join("\n"));
    std::process::exit(1)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = args.first().cloned().unwrap_or_default();
    let opts = pool::parse_args(&args[args.len().min(1)..]);
    if !["stats", "cuts", "adds", "cmp", "climb", "packs", "whatif"].contains(&mode.as_str()) || pool::opt(&opts, "deck").is_none() { usage(); }
    let mut cfg = Cfg::default();
    for k in Cfg::KEYS { if let Some(v) = pool::opt(&opts, k) { cfg.set(k, v); } }
    if pool::opt(&opts, "weights").is_some() || pool::opt(&opts, "necroWeight").is_some() || pool::opt(&opts, "noBackup").is_some() {
        let mut w = DEFAULT_WEIGHTS;
        if let Some(t) = pool::opt(&opts, "weights") {
            let v: Vec<f64> = t.split(',').map(|x| x.trim().parse().unwrap_or(f64::NAN)).collect();
            if v.len() != 3 || v.iter().any(|x| x.is_nan()) { eprintln!("--weights takes three numbers, for example 1,1,0.25"); std::process::exit(1); }
            w = [0.0, v[0], v[1], v[2]];
        }
        WEIGHTS.set((w, pool::opt_num(&opts, "necroWeight", 1.0), pool::opt_num(&opts, "noBackup", 1.0))).ok();
    }
    if let Some(f) = pool::opt(&opts, "resist") { RESIST.set(Some(resist_table(f))).ok(); }
    let games = pool::opt_num(&opts, "games", 4000.0) as usize;
    let seed = js_to_u32(pool::opt_num(&opts, "seed", 777.0));
    let threads = pool::opt_num(&opts, "threads", pool::default_threads() as f64) as usize;
    let deck_arg = pool::opt(&opts, "deck").unwrap().to_string();
    let db = sim::load_cards();
    let base = load_names(&std::path::absolute(&deck_arg).unwrap(), &db);
    let t0 = Instant::now();
    let mut json = Map::new();
    json.insert("mode".into(), json!(mode));
    json.insert("deck".into(), json!(deck_arg));
    json.insert("games".into(), json!(games));
    json.insert("seed".into(), json!(seed));

    if mode == "whatif" {
        let Some(alt) = pool::opt(&opts, "alt") else { eprintln!("whatif needs --alt key=value[,key=value]"); std::process::exit(1) };
        let mut cfg2 = cfg.clone();
        for kv in alt.split(',') {
            let ok = kv.split_once('=').map(|(k, v)| Cfg::KEYS.contains(&k.trim()) && cfg2.set(k.trim(), v.trim())).unwrap_or(false);
            if !ok { eprintln!("--alt: not a setting: {kv}"); std::process::exit(1); }
        }
        let a = run_lists(&[base.clone()], &db, &cfg, seed, games, threads).pop().unwrap();
        let b = run_lists(&[base.clone()], &db, &cfg2, seed, games, threads).pop().unwrap();
        let (sa, sb, x, m) = (stats(&a), stats(&b), diff(&b, &a), moves(&a, &b));
        println!("{deck_arg}  ({} cards, {} games)\n  as set:      {}\n  {}:  {}\n\n  second minus first: score {} +/- {}   T1 {} +/- {}   by T2 {} +/- {}   by T3 {} +/- {}\n", base.len(), locale_int(a.len() as i64),
            line(&sa), alt, line(&sb), sg(x.d), to_fixed(100.0 * x.se, 2), sg(x.by[0]), to_fixed(100.0 * x.se_by[0], 2), sg(x.by[1]), to_fixed(100.0 * x.se_by[1], 2),
            sg(x.by[2]), to_fixed(100.0 * x.se_by[2], 2));
        print_moves(&m, "as set", alt);
        let deck = to_deck(&base, &db).unwrap();
        show_games(&opts, &a, &b, &deck, &cfg, &deck, &cfg2, seed, "as set", alt);
        json.insert("base".into(), st_json(&sa));
        json.insert("alt".into(), json!(alt));
        json.insert("other".into(), st_json(&sb));
        json.insert("diff".into(), diff_json(&x));
        json.insert("moves".into(), moves_json(&m));
        if let Some(f) = pool::opt(&opts, "json") { std::fs::write(f, pool::json_pretty(&Value::Object(json), 1)).expect("write json"); }
        println!("\n({} s, {} games simulated on {threads} threads)", to_fixed(t0.elapsed().as_secs_f64(), 0), locale_int(2 * a.len() as i64));
        return;
    }
    if mode == "climb" {
        let Some(cands) = pool::opt(&opts, "cands") else { eprintln!("climb needs --cands <file>"); std::process::exit(1) };
        let cands = uniq(&read_list(&std::path::absolute(cands).unwrap()));
        let keep = pool::opt(&opts, "keep").map(|f| read_list(&std::path::absolute(f).unwrap())).unwrap_or_default();
        for n in cands.iter().chain(&keep) { if !n.starts_with('#') && !db.contains_key(n) { eprintln!("Unknown card: {n}"); std::process::exit(1); } }
        let o = ClimbOpts { games, verify: pool::opt_num(&opts, "verify", 20000.0) as usize, z: pool::opt_num(&opts, "z", 1.5), rounds: pool::opt_num(&opts, "rounds", 12.0) as usize };
        let mut lab = Lab { db: &db, cfg: &cfg, seed, threads, memo: HashMap::new(), sims: 0 };
        println!("{deck_arg}  ({} cards; {} games to rank, {} to check each swap)", base.len(), locale_int(o.games as i64), locale_int(o.verify as i64));
        let (fin, log) = climb(&mut lab, &base, &cands, &keep, &o);
        let (b0, b1) = (lab.one(&base, o.verify), lab.one(&fin, o.verify));
        let x = diff(&b1, &b0);
        println!("\nbefore: {}\nafter:  {}\n  after minus before: score {} +/- {}   T1 {}   by T2 {}   by T3 {}", line(&stats(&b0)), line(&stats(&b1)), sg(x.d), to_fixed(100.0 * x.se, 2),
            sg(x.by[0]), sg(x.by[1]), sg(x.by[2]));
        let out_cards: Vec<&String> = base.iter().filter(|n| !fin.contains(n)).collect();
        let in_cards: Vec<&String> = fin.iter().filter(|n| !base.contains(n)).collect();
        println!("\nout ({}): {}\nin  ({}): {}", out_cards.len(), out_cards.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "), in_cards.len(),
            in_cards.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "));
        if let Some(out) = pool::opt(&opts, "out") {
            let title = pool::opt(&opts, "title").unwrap_or("Climbed list").to_string();
            let cmd = sim::load_deck(&std::path::absolute(&deck_arg).unwrap(), &db).map(|d| d.commanders).unwrap_or_default();
            let mut sorted = fin.clone();
            sorted.sort();
            let mut txt = format!("# {title}\n~~Commanders~~\n");
            for c in &cmd { txt += &format!("1 {c}\n"); }
            txt += "\n~~Mainboard~~\n";
            for c in &sorted { txt += &format!("1 {c}\n"); }
            if let Some(dir) = Path::new(out).parent() { std::fs::create_dir_all(dir).ok(); }
            std::fs::write(out, txt).expect("write list");
            println!("\nwritten to {out}");
        }
        json.insert("base".into(), st_json(&stats(&b0)));
        json.insert("final".into(), st_json(&stats(&b1)));
        json.insert("diff".into(), diff_json(&x));
        json.insert("swaps".into(), Value::Array(log));
        json.insert("list".into(), json!(fin));
        if let Some(f) = pool::opt(&opts, "json") { std::fs::write(f, pool::json_pretty(&Value::Object(json), 1)).expect("write json"); }
        println!("\n({} s, {} games simulated on {threads} threads)", to_fixed(t0.elapsed().as_secs_f64(), 0), locale_int(lab.sims as i64));
        return;
    }
    // every list this mode needs, deduplicated, then one parallel run over all of them
    let mut lists: Vec<Vec<String>> = Vec::new();
    let mut index: HashMap<Vec<String>, usize> = HashMap::new();
    let mut want = |l: Vec<String>| -> usize { *index.entry(l.clone()).or_insert_with(|| { lists.push(l); lists.len() - 1 }) };
    let i_base = want(base.clone());
    enum Plan { Stats, Cuts(Vec<(String, usize)>), Adds(String, usize, Vec<(String, usize)>), Cmp(String, usize), Packs(Vec<(String, bool, usize)>) }
    let plan = match mode.as_str() {
        "cuts" => {
            let keep = pool::opt(&opts, "keep").map(|f| read_list(&std::path::absolute(f).unwrap())).unwrap_or_default();
            for n in &keep { if !base.contains(n) { eprintln!("(--keep: {n} is not in the list)"); } }
            let rows: Vec<String> = uniq(&base).into_iter().filter(|n| !keep.contains(n)).collect();
            if !keep.is_empty() { println!("{} cards measured, {} kept without measuring", rows.len(), uniq(&base).len() - rows.len()); }
            Plan::Cuts(rows.into_iter().map(|n| { let i = want(swap(&base, &n, BLANK)); (n, i) }).collect())
        }
        "adds" => {
            let (Some(cands), Some(slot)) = (pool::opt(&opts, "cands"), pool::opt(&opts, "slot")) else {
                eprintln!("adds needs --cands <file> and --slot \"<card in the list>\""); std::process::exit(1)
            };
            let empty = want(swap(&base, slot, BLANK));
            let cands: Vec<String> = uniq(&read_list(&std::path::absolute(cands).unwrap())).into_iter().filter(|n| !base.contains(n)).collect();
            let rows = cands.into_iter().map(|n| { let i = want(swap(&base, slot, &n)); (n, i) }).collect();
            Plan::Adds(slot.to_string(), empty, rows)
        }
        "cmp" => {
            let with = pool::opt(&opts, "with").unwrap_or_else(|| { eprintln!("cmp needs --with <file>"); std::process::exit(1) }).to_string();
            let other = load_names(&std::path::absolute(&with).unwrap(), &db);
            if other.len() != base.len() { eprintln!("the two lists are not the same size"); std::process::exit(1); }
            // line the second list up with the first: shared cards keep their position, so the same shuffle deals them the same way
            let mut left = other.clone();
            let mut aligned: Vec<Option<String>> = base.iter().map(|n| left.iter().position(|x| x == n).map(|i| left.remove(i))).collect();
            for a in aligned.iter_mut() { if a.is_none() { *a = Some(left.remove(0)); } }
            let aligned: Vec<String> = aligned.into_iter().map(|a| a.unwrap()).collect();
            Plan::Cmp(with, want(aligned))
        }
        "packs" => {
            let file = pool::opt(&opts, "packs").unwrap_or_else(|| { eprintln!("packs needs --packs <file>"); std::process::exit(1) });
            let txt = std::fs::read_to_string(file).unwrap_or_else(|e| { eprintln!("{file}: {e}"); std::process::exit(1) });
            let bad = |l: &str, why: &str| -> ! { eprintln!("{file}: {why}: {l}"); std::process::exit(1) };
            let names = |t: &str| -> Vec<String> { t.split(';').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect() };
            let mut rows = Vec::new();
            for raw in txt.lines() {
                let l = raw.trim();
                if l.is_empty() || l.starts_with('#') { continue; }
                let Some((kind, rest)) = l.split_once(' ') else { bad(l, "expected \"cut Name: cards\" or \"add Name: cards => cards\"") };
                let Some((label, spec)) = rest.split_once(':') else { bad(l, "no colon after the name") };
                if kind != "cut" && kind != "add" { bad(l, "a line starts with cut or add"); }
                let (outs, ins) = match spec.split_once("=>") { Some((a, b)) => (names(a), names(b)), None => (names(spec), Vec::new()) };
                if ins.len() > outs.len() || (kind == "add" && ins.is_empty()) { bad(l, "more cards in than out, or nothing to add"); }
                let mut v = base.clone();
                for o in &outs { if !v.contains(o) { bad(l, &format!("{o} is not in the list")); } }
                for n in &ins { if !n.starts_with('#') && (!db.contains_key(n) || (base.contains(n) && !outs.contains(n))) { bad(l, &format!("{n} is unknown or already in the list")); } }
                for (j, o) in outs.iter().enumerate() { v = swap(&v, o, ins.get(j).map_or(BLANK, |x| x.as_str())); }
                rows.push((label.trim().to_string(), kind == "add", want(v)));
            }
            Plan::Packs(rows)
        }
        _ => Plan::Stats,
    };
    // --stop (cuts and adds): rounds of games; a card whose value is known well enough gets no more of them
    let early = pool::opt(&opts, "stop").is_some() && matches!(plan, Plan::Cuts(_) | Plan::Adds(..));
    let mut sims = lists.len() * games;
    let res = if !early { run_lists(&lists, &db, &cfg, seed, games, threads) } else {
        let (round, tol, rel) = ((pool::opt_num(&opts, "round", 2000.0) as usize).max(CHUNK), pool::opt_num(&opts, "tol", 0.04) / 100.0, pool::opt_num(&opts, "rel", 0.1));
        // each row is a pair of lists (with the card, without it); a list is played for as long as a row needs it
        let pairs: Vec<(usize, usize)> = match &plan {
            Plan::Cuts(r) => r.iter().map(|(_, i)| (i_base, *i)).collect(),
            Plan::Adds(_, empty, r) => r.iter().map(|(_, i)| (*i, *empty)).collect(),
            _ => unreachable!(),
        };
        let wmax = weights().0.iter().cloned().fold(0.0, f64::max);
        let mut res: Vec<Vec<u16>> = vec![Vec::new(); lists.len()];
        let mut open = vec![true; pairs.len()];
        let mut done = 0;
        sims = 0;
        while done < games && (open.iter().any(|&o| o) || done == 0) {
            let to = (done + round).min(games);
            let mut need = vec![false; lists.len()];
            need[i_base] = done == 0; // the list's own numbers come from the first round at least
            for (j, &(a, b)) in pairs.iter().enumerate() { if open[j] { need[a] = true; need[b] = true; } }
            let idx: Vec<usize> = (0..lists.len()).filter(|&i| need[i]).collect();
            let part = run_range(&idx.iter().map(|&i| lists[i].clone()).collect::<Vec<_>>(), &db, &cfg, seed, done, to, threads);
            sims += idx.len() * (to - done);
            for (i, p) in idx.into_iter().zip(part) { res[i].extend(p); }
            done = to;
            for (j, &(a, b)) in pairs.iter().enumerate() {
                if !open[j] { continue; }
                let x = diff(&res[a][..done], &res[b][..done]);
                // a card that changed no game so far has a +/- of zero, which says nothing yet: count it as if three games had changed
                let floor = 3f64.sqrt() * wmax / done as f64;
                if x.se.max(floor) <= tol.max(rel * x.d.abs()) { open[j] = false; }
            }
        }
        res
    };
    let b0 = &res[i_base];
    let s0 = stats(b0);
    println!("{deck_arg}  ({} cards, {} games)\n  {}\n", base.len(), locale_int(b0.len() as i64), line(&s0));
    json.insert("base".into(), st_json(&s0));
    match plan {
        Plan::Stats => {}
        Plan::Cuts(_) | Plan::Adds(..) => {
            let mut rows: Vec<(String, Diff)> = match plan {
                Plan::Cuts(r) => {
                    println!("What each card adds (the list as it is, minus the list with that card replaced by a blank), percentage points:");
                    r.into_iter().map(|(n, i)| { let m = b0.len().min(res[i].len()); (n, diff(&b0[..m], &res[i][..m])) }).collect()
                }
                Plan::Adds(slot, empty, r) => {
                    println!("What each candidate adds in the slot of {slot} (against a blank there), percentage points:");
                    r.into_iter().map(|(n, i)| { let m = res[i].len().min(res[empty].len()); (n, diff(&res[i][..m], &res[empty][..m])) }).collect()
                }
                _ => unreachable!(),
            };
            // (b.d - a.d) as a JavaScript comparator: stable, NaN counts as equal
            rows.sort_by(|a, b| b.1.d.partial_cmp(&a.1.d).unwrap_or(std::cmp::Ordering::Equal));
            println!("  card                              score    +/-      T1    by T2   by T3{}", if early { "    games" } else { "" });
            for (name, x) in &rows {
                println!("  {}{}{}{}{}{}{}", pad_end(name, 32), pad_start(&sg(x.d), 7), pad_start(&to_fixed(100.0 * x.se, 2), 7),
                    pad_start(&sg(x.by[0]), 8), pad_start(&sg(x.by[1]), 8), pad_start(&sg(x.by[2]), 8), if early { pad_start(&locale_int(x.n as i64), 9) } else { String::new() });
            }
            json.insert("rows".into(), Value::Array(rows.iter().map(|(n, x)| if early { json!({ "name": n, "x": diff_json(x), "games": x.n }) } else { json!({ "name": n, "x": diff_json(x) }) }).collect()));
        }
        Plan::Cmp(with, i1) => {
            let b1 = &res[i1];
            let x = diff(b1, b0);
            let s1 = stats(b1);
            println!("{with}\n  {}\n\n  second minus first: score {} +/- {}   T1 {} +/- {}   by T2 {} +/- {}   by T3 {} +/- {}", line(&s1),
                sg(x.d), to_fixed(100.0 * x.se, 2), sg(x.by[0]), to_fixed(100.0 * x.se_by[0], 2), sg(x.by[1]), to_fixed(100.0 * x.se_by[1], 2),
                sg(x.by[2]), to_fixed(100.0 * x.se_by[2], 2));
            let m = moves(b0, b1);
            println!();
            print_moves(&m, "the first list", "the second");
            show_games(&opts, b0, b1, &to_deck(&lists[i_base], &db).unwrap(), &cfg, &to_deck(&lists[i1], &db).unwrap(), &cfg, seed, "first list", "second list");
            json.insert("other".into(), st_json(&s1));
            json.insert("diff".into(), diff_json(&x));
            json.insert("moves".into(), moves_json(&m));
        }
        Plan::Packs(rows) => {
            println!("What each group is worth (the list with it, minus the list without it), percentage points.\nbackup: share of games with an attempt by turn 2 that has protection.");
            println!("  {}  score    +/-      T1    by T2   by T3   backup   earlier    later", pad_end("group", 58));
            let mut out = Vec::new();
            for (label, add, i) in rows {
                let (w, wo): (&[u16], &[u16]) = if add { (&res[i], b0) } else { (b0, &res[i]) };
                let x = diff(w, wo);
                let bk = stats(w).any[1] - stats(wo).any[1];
                // games whose attempt comes earlier, and later, with the group than without it
                let m = moves(wo, w);
                let (mut fast, mut slow) = (0i64, 0i64);
                for r in 0..4 { for c in 0..4 { if c < r { fast += m[r][c]; } else if c > r { slow += m[r][c]; } } }
                let nf = w.len() as f64;
                println!("  {}{}{}{}{}{}{}{}{}", pad_end(&label, 58), pad_start(&sg(x.d), 7), pad_start(&to_fixed(100.0 * x.se, 2), 7),
                    pad_start(&sg(x.by[0]), 8), pad_start(&sg(x.by[1]), 8), pad_start(&sg(x.by[2]), 8), pad_start(&sg(bk), 9),
                    pad_start(&to_fixed(100.0 * fast as f64 / nf, 2), 10), pad_start(&to_fixed(100.0 * slow as f64 / nf, 2), 9));
                out.push(json!({ "name": label, "x": diff_json(&x), "backup": jn(bk), "moves": moves_json(&m) }));
            }
            json.insert("rows".into(), Value::Array(out));
        }
    }
    if let Some(f) = pool::opt(&opts, "json") { std::fs::write(f, pool::json_pretty(&Value::Object(json), 1)).expect("write json"); }
    println!("\n({} s, {} games simulated on {threads} threads)", to_fixed(t0.elapsed().as_secs_f64(), 0), locale_int(sims as i64));
}

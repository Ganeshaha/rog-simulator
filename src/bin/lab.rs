//! The simulation process behind the deck lab page (gui/server.js starts it and talks to it over stdin / stdout).
//!
//!   lab [--threads N]        N defaults to every logical CPU
//!
//! One JSON object per line each way. Requests:
//!   {"op":"hello"}
//!       -> {"op":"hello","threads":N,"defaults":{"oppHand":6}}
//!   {"op":"classify","id":1,"cards":{"Dark Ritual":{...Scryfall fields...}}}
//!       -> {"op":"classify","id":1,"cards":{"Dark Ritual":{"key":"DARKRIT","how":"named","note":"","role":"mana"}}}
//!   {"op":"run","job":"7","n":2500,"seed":777,"sides":[{"names":[...],"cards":{...},"cfg":{"wheel":1},"from":0}]}
//!       -> many {"op":"chunk","job":"7","side":0,"start":0,"count":50,"b64":"...","errors":0,"firstError":""}
//!       Games `from`..n of every side, the sides taking turns so that paired results build up together.
//!   {"op":"stop","job":"7"}                 the chunks of that job that have not started are dropped
//!   {"op":"trace","id":2,"names":[...],"cards":{...},"cfg":{},"seed":777,"start":0,"max":1500,"count":3,"filter":"t1"}
//!       -> {"op":"trace","id":2,"games":[...],"next":12,"scanned":12,"error":""}
//!
//! `cards` holds the card data for the names used (the page can add cards that are not in data/cards.json yet, and
//! its "[blank UB]" stand-ins). `cfg` holds only the settings that differ from the defaults, by their --flag names.
//!
//! Three bytes per game:
//!   byte 0: turn of the attempt (0 = none) | Necropotence << 2 | backup level << 3 | (cards kept - 3) << 5
//!   byte 1: turn of the first wheel | the same game without wheeling: turn << 2, Necropotence << 4 | Serum Powder used << 5
//!           | first seven kept << 6 | kept for a wheel << 7
//!   byte 2: a polymorph was cast but would not have found Griselbrand | Tainted Pact exiled Griselbrand (game lost) << 1
//!           | the attempt is the natural Underworld Breach win << 2
use mimalloc::MiMalloc;
use rogsim::pool;
use rogsim::sim::{self, CardDb, Cfg, Deck, Fail, Game, Namer, Rec};
use rogsim::util::Rng;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::io::{BufRead, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

/// bytes per game
const REC: usize = 3;
/// games per chunk: small enough that the page sees results build up, large enough that starting a chunk costs nothing
const CHUNK: usize = 25;

fn seed_of(seed: u32, g: usize) -> u32 { seed ^ ((g as u32).wrapping_add(1)).wrapping_mul(0x9E3779B1) }

fn say(v: Value) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{v}");
    let _ = out.flush();
}

fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        s.push(T[(n >> 18) as usize & 63] as char);
        s.push(T[(n >> 12) as usize & 63] as char);
        s.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        s.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    s
}

fn panic_text(e: Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = e.downcast_ref::<&str>() { s.to_string() } else if let Some(s) = e.downcast_ref::<String>() { s.clone() } else { "the simulator stopped on this game".into() }
}

// ---------------------------------------------------------------- what a card is to the simulator
const WINS: [&str; 17] = ["ADN", "POLY", "TRANSMOG", "SCRAMBLE", "CHAOS", "DIVERGENT", "LUKKA", "ORACLE", "SHADOW", "PSTAFF",
    "REANIMATE", "ANIMATE", "GORYO", "EXHUME", "SHALLOW", "NECROMANCY", "BREACH"];
const OTHER: [&str; 20] = ["ROLLICK", "CURSE", "ARTISAN", "RAGAVAN", "BIRGI", "GEIST", "FLARE", "POWDER", "VART2", "GRISEL", "BRAINSTORM", "PONDER", "PREORDAIN", "PROBE",
    "LOOTING", "DRAW2", "STUDY", "BFREEZE", "BETRAYAL", "GRASP"];
/// The group the page files a card kind under.
fn role_of(key: &str) -> &'static str {
    let Some(k) = sim::kid(key) else { return "blank" };
    let k = k as usize;
    if key == "NECRO" { "necro" }
    else if WINS.contains(&key) { "win" }
    else if sim::IS_WHEEL[k] != 0 { "wheel" }
    else if sim::IS_TUTOR[k] != 0 || key == "ENTOMB" || key == "BURIED" { "tutor" }
    else if sim::PB[k] != 0 { "backup" }
    else if sim::KT[k] & 1 != 0 { "land" }
    else if key.starts_with("BLANK") || key == "REMORA" || key == "RHYSTIC" { "blank" } // the two draw engines only do something under a what-if setting
    else if OTHER.contains(&key) { "other" }
    else { "mana" }
}

// ---------------------------------------------------------------- requests
fn obj<'a>(v: &'a Value, k: &str) -> Option<&'a Map<String, Value>> { v.get(k).and_then(|x| x.as_object()) }
fn num(v: &Value, k: &str, d: usize) -> usize { v.get(k).and_then(|x| x.as_f64()).map_or(d, |x| if x > 0.0 { x as usize } else { 0 }) }
fn text<'a>(v: &'a Value, k: &str) -> &'a str { v.get(k).and_then(|x| x.as_str()).unwrap_or("") }
/// A job or request id as it was sent (a string or a number), to send back unchanged.
fn same(v: &Value, k: &str) -> Value { v.get(k).cloned().unwrap_or(Value::Null) }

/// The deck and settings of one request (or of one side of a run).
fn side_of(v: &Value) -> Result<(Deck, Cfg), String> {
    let names: Vec<String> = v.get("names").and_then(|x| x.as_array()).ok_or("no card names")?.iter().filter_map(|x| x.as_str().map(String::from)).collect();
    let empty = Map::new();
    let db: &CardDb = obj(v, "cards").unwrap_or(&empty);
    let deck = sim::deck_from_names(&names, db)?;
    let mut cfg = Cfg::default();
    // research/25_win_weights: the mulligans by V are on unless the page sends winWeights "false"
    sim::default_win_weights(&mut cfg, obj(v, "cfg").is_some_and(|c| c.contains_key("winWeights")));
    if let Some(c) = obj(v, "cfg") {
        for (k, x) in c {
            let s = match x { Value::String(s) => s.clone(), other => other.to_string() };
            if !cfg.set(k, &s) { return Err(format!("unknown setting {k}")); }
        }
    }
    Ok((deck.for_cfg(&cfg), cfg))
}

/// One game, with the engine context put back the way a fresh one starts.
fn play(deck: &Deck, cfg: &Cfg, ctx: &mut sim::Ctx, seed: u32, g: usize, log: Option<&Namer>) -> (Rec, Vec<String>) {
    ctx.budget_hit = false; ctx.fut = None; ctx.want_backup = false; ctx.wheel_goal = false;
    let mut game = Game::new(deck, cfg, ctx, Rng::new(seed_of(seed, g)));
    if let Some(nm) = log { game.log = Some(Vec::new()); game.namer = nm.clone(); }
    let r = game.run();
    let lines = game.log.take().unwrap_or_default();
    (r, lines)
}

fn encode(r: &Rec, out: &mut [u8]) {
    let kept = r.kept.clamp(3, 7) - 3;
    out[0] = (r.turn | if r.necro { 4 } else { 0 } | (sim::bk_level(r.bk) as i32) << 3 | kept << 5) as u8;
    let cf = if r.wheel_turn != 0 { r.cf.as_ref().map_or(0, |c| c.turn << 2 | if c.necro { 16 } else { 0 }) } else { 0 };
    out[1] = (r.wheel_turn | cf | if r.powder != 0 { 32 } else { 0 } | if r.mulls == 0 { 64 } else { 0 } | if r.kept_wheel != 0 { 128 } else { 0 }) as u8;
    out[2] = (if r.gris_stuck { 1 } else { 0 }) | (if r.fail == Fail::PactGris { 2 } else { 0 }) | (if r.breach { 4 } else { 0 });
}

fn run_chunk(deck: &Deck, cfg: &Cfg, seed: u32, start: usize, count: usize) -> (Vec<u8>, usize, String) {
    let mut out = vec![0u8; REC * count];
    let (mut errors, mut first) = (0, String::new());
    let mut ctx = sim::make_ctx(deck, cfg);
    for i in 0..count {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| play(deck, cfg, &mut ctx, seed, start + i, None))) {
            Ok((r, _)) => encode(&r, &mut out[REC * i..REC * i + REC]),
            Err(e) => {
                errors += 1;
                if first.is_empty() { first = panic_text(e); }
                ctx = sim::make_ctx(deck, cfg); // the old one stopped half-way through a search
            }
        }
    }
    (out, errors, first)
}

fn keep(filter: &str, r: &Rec) -> bool {
    match filter {
        "t1" => r.turn == 1, "t2" => r.turn == 2, "t3" => r.turn == 3, "none" => r.turn == 0,
        "win" => r.turn > 0 && !r.necro, "necro" => r.necro, "breach" => r.breach, "nogris" => r.gris_stuck, "pactloss" => r.fail == Fail::PactGris,
        "wheel" => r.wheel_turn != 0, "mull" => r.kept <= 5, "powder" => r.powder != 0,
        _ => true,
    }
}

fn trace(m: &Value) -> Value {
    let (start, max, count) = (num(m, "start", 0), num(m, "max", 1500), num(m, "count", 3));
    let seed = num(m, "seed", 777) as u32;
    let filter = text(m, "filter").to_string();
    let mut games: Vec<Value> = Vec::new();
    let mut g = start;
    let mut error = String::new();
    match side_of(m) {
        Err(e) => error = e,
        Ok((deck, cfg)) => {
            let nm = Namer::for_deck(&deck);
            let mut ctx = sim::make_ctx(&deck, &cfg);
            while g < start + max && games.len() < count {
                match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| play(&deck, &cfg, &mut ctx, seed, g, Some(&nm)))) {
                    Err(e) => { error = panic_text(e); break; }
                    Ok((r, lines)) => {
                        if keep(&filter, &r) {
                            let what = if r.turn != 0 { format!("{}{}", if r.beseech { "Beseech the Mirror into " } else { "" }, nm.name(r.win)) } else { String::new() };
                            let no_wheel = match (&r.cf, r.wheel_turn != 0) { (Some(c), true) => json!(c.turn), _ => Value::Null };
                            games.push(json!({ "game": g + 1, "turn": r.turn, "necro": r.necro, "what": what, "kept": r.kept, "mulls": r.mulls,
                                "wheelTurn": r.wheel_turn, "noWheelTurn": no_wheel, "backup": sim::prot_names(r.bk), "lines": lines }));
                        }
                    }
                }
                g += 1;
            }
        }
    }
    json!({ "op": "trace", "id": same(m, "id"), "games": games, "next": g, "scanned": g - start, "error": error })
}

fn classify(m: &Value) -> Value {
    let mut cards = Map::new();
    if let Some(db) = obj(m, "cards") {
        for (name, info) in db {
            let c = sim::classify(name, info);
            cards.insert(name.clone(), json!({ "key": c.key, "how": c.how, "note": c.note, "role": role_of(&c.key) }));
        }
    }
    json!({ "op": "classify", "id": same(m, "id"), "cards": cards })
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let opts = pool::parse_args(&args);
    let threads = match pool::opt_num(&opts, "threads", 0.0) as usize { 0 => pool::default_threads(), n => n.min(256) };
    let workers = pool::pool(threads);
    let mut stops: HashMap<String, Arc<AtomicBool>> = HashMap::new();
    for line in std::io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() { continue; }
        let m: Value = match serde_json::from_str(&line) { Ok(v) => v, Err(e) => { say(json!({ "op": "error", "error": format!("bad request: {e}") })); continue } };
        match text(&m, "op") {
            "hello" => say(json!({ "op": "hello", "threads": threads, "defaults": { "oppHand": Cfg::default().opp_hand } })),
            "classify" => say(classify(&m)),
            "stop" => { if let Some(f) = stops.get(&same(&m, "job").to_string()) { f.store(true, Ordering::Relaxed); } }
            "trace" => workers.spawn_fifo(move || say(trace(&m))),
            "run" => {
                let job = same(&m, "job");
                let (n, seed) = (num(&m, "n", 0), num(&m, "seed", 777) as u32);
                let stop = Arc::new(AtomicBool::new(false));
                if stops.len() > 200 { stops.clear(); }
                stops.insert(job.to_string(), stop.clone());
                let empty = Vec::new();
                let sides = m.get("sides").and_then(|x| x.as_array()).unwrap_or(&empty);
                let mut ready: Vec<Option<(Arc<Deck>, Arc<Cfg>, usize)>> = Vec::new();
                for (i, s) in sides.iter().enumerate() {
                    let from = num(s, "from", 0).min(n);
                    match side_of(s) {
                        Ok((deck, cfg)) => ready.push(Some((Arc::new(deck), Arc::new(cfg), from))),
                        Err(e) => { // the whole side fails: say so once, for every game it still owed
                            say(json!({ "op": "chunk", "job": job, "side": i, "start": from, "count": n - from, "b64": base64(&vec![0u8; REC * (n - from)]), "errors": n - from, "firstError": e }));
                            ready.push(None);
                        }
                    }
                }
                let mut start = 0;
                while start < n {
                    let end = (start + CHUNK).min(n);
                    for (i, side) in ready.iter().enumerate() {
                        let Some((deck, cfg, from)) = side else { continue };
                        let a = start.max(*from);
                        if a >= end { continue; }
                        let (deck, cfg, stop, job) = (deck.clone(), cfg.clone(), stop.clone(), job.clone());
                        workers.spawn_fifo(move || {
                            if stop.load(Ordering::Relaxed) { return; }
                            let (out, errors, first) = run_chunk(&deck, &cfg, seed, a, end - a);
                            say(json!({ "op": "chunk", "job": job, "side": i, "start": a, "count": end - a, "b64": base64(&out), "errors": errors, "firstError": first }));
                        });
                    }
                    start = end;
                }
            }
            other => say(json!({ "op": "error", "error": format!("unknown request: {other}") })),
        }
    }
}

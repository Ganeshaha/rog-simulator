//! The deck lab's simulation process (src/bin/lab.rs): what it answers over stdin / stdout must be what the engine
//! gives when called directly, whatever order the chunks come back in.
//! `cargo test --release --test test_lab -- --nocapture` prints the lines.
use rogsim::pool::big_stack;
use rogsim::sim::*;
use rogsim::util::Rng;
use serde_json::{json, Map, Value};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

const SEED: u32 = 777;
fn seed_of(seed: u32, g: usize) -> u32 { seed ^ ((g as u32).wrapping_add(1)).wrapping_mul(0x9E3779B1) }

fn unbase64(s: &str) -> Vec<u8> {
    let val = |c: u8| -> u32 { match c { b'A'..=b'Z' => (c - b'A') as u32, b'a'..=b'z' => (c - b'a') as u32 + 26, b'0'..=b'9' => (c - b'0') as u32 + 52, b'+' => 62, b'/' => 63, _ => 0 } };
    let mut out = Vec::new();
    for q in s.as_bytes().chunks(4) {
        let n = val(q[0]) << 18 | val(q[1]) << 12 | val(q[2]) << 6 | val(q[3]);
        out.push((n >> 16) as u8);
        if q[2] != b'=' { out.push((n >> 8) as u8); }
        if q[3] != b'=' { out.push(n as u8); }
    }
    out
}

struct Lab { child: Child, stdin: ChildStdin, out: BufReader<ChildStdout> }
impl Lab {
    fn start() -> Lab {
        let mut child = Command::new(env!("CARGO_BIN_EXE_lab")).args(["--threads", "4"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("start lab");
        let (stdin, out) = (child.stdin.take().unwrap(), BufReader::new(child.stdout.take().unwrap()));
        Lab { child, stdin, out }
    }
    fn tell(&mut self, m: Value) { writeln!(self.stdin, "{m}").unwrap(); self.stdin.flush().unwrap(); }
    fn hear(&mut self) -> Value { let mut line = String::new(); assert!(self.out.read_line(&mut line).unwrap() > 0, "the lab stopped"); serde_json::from_str(&line).unwrap() }
    /// Every chunk of a run, put together: three bytes per game for each side, and the number of failed games.
    fn run(&mut self, job: &str, n: usize, sides: Vec<Value>) -> (Vec<Vec<u8>>, u64) {
        let owed: usize = sides.iter().map(|s| n - s["from"].as_u64().unwrap_or(0) as usize).sum();
        let mut res = vec![vec![0u8; 3 * n]; sides.len()];
        self.tell(json!({ "op": "run", "job": job, "n": n, "seed": SEED, "sides": sides }));
        let (mut got, mut errors) = (0, 0);
        while got < owed {
            let m = self.hear();
            assert_eq!(m["op"], "chunk"); assert_eq!(m["job"], job);
            let (side, start, count) = (m["side"].as_u64().unwrap() as usize, m["start"].as_u64().unwrap() as usize, m["count"].as_u64().unwrap() as usize);
            let bytes = unbase64(m["b64"].as_str().unwrap());
            assert_eq!(bytes.len(), 3 * count);
            res[side][3 * start..3 * (start + count)].copy_from_slice(&bytes);
            got += count; errors += m["errors"].as_u64().unwrap();
        }
        (res, errors)
    }
}
impl Drop for Lab { fn drop(&mut self) { let _ = self.child.kill(); } }

/// The same three bytes, straight from the engine.
/// The settings the lab starts from: Cfg::default() plus the default win weights (research/25_win_weights, as run and optimize).
fn lab_cfg() -> Cfg { let mut c = Cfg::default(); default_win_weights(&mut c, false); c }
fn direct(deck: &Deck, cfg: &Cfg, n: usize) -> Vec<u8> {
    let (deck, cfg) = (deck.clone(), cfg.clone());
    big_stack(move || {
        let mut ctx = make_ctx(&deck, &cfg);
        let mut out = Vec::with_capacity(3 * n);
        for g in 0..n {
            ctx.budget_hit = false; ctx.fut = None; ctx.want_backup = false; ctx.wheel_goal = false;
            let r = Game::new(&deck, &cfg, &mut ctx, Rng::new(seed_of(SEED, g))).run();
            out.push((r.turn | if r.necro { 4 } else { 0 } | (bk_level(r.bk) as i32) << 3 | (r.kept.clamp(3, 7) - 3) << 5) as u8);
            let cf = if r.wheel_turn != 0 { r.cf.as_ref().map_or(0, |c| c.turn << 2 | if c.necro { 16 } else { 0 }) } else { 0 };
            out.push((r.wheel_turn | cf | if r.powder != 0 { 32 } else { 0 } | if r.mulls == 0 { 64 } else { 0 } | if r.kept_wheel != 0 { 128 } else { 0 }) as u8);
            out.push(if r.gris_stuck { 1 } else { 0 } | if r.fail == Fail::PactGris { 2 } else { 0 });
        }
        out
    })
}

fn sub_db(names: &[String], db: &CardDb) -> Value {
    let mut m = Map::new();
    for n in names { m.insert(n.clone(), db[n].clone()); }
    Value::Object(m)
}

#[test]
fn lab_process() {
    let db = load_cards();
    let root = repo_root();
    let poly = load_deck(&root.join("decks").join("poly_rog.txt"), &db).unwrap();
    let classic = load_deck(&root.join("decks").join("rogsi_classic.txt"), &db).unwrap();
    let mut fails: Vec<String> = Vec::new();
    let mut ok = |label: &str, cond: bool| { if !cond { fails.push(label.to_string()); } println!("{} {}", if cond { "ok  " } else { "FAIL" }, label); };
    let mut lab = Lab::start();

    lab.tell(json!({ "op": "hello" }));
    let h = lab.hear();
    ok("hello: threads and the default opposing hand size", h["op"] == "hello" && h["threads"] == 4 && h["defaults"]["oppHand"] == Cfg::default().opp_hand);

    // classification
    let names: Vec<String> = ["Dark Ritual", "Polymorph", "Necropotence", "Force of Will", "Underground Sea", "Demonic Tutor", "Entomb", "Reanimate", "Rhystic Study", "Wheel of Fortune"]
        .iter().map(|s| s.to_string()).collect();
    let mut cards = sub_db(&names, &db);
    cards["[blank UB]"] = json!({ "name": "[blank]", "mana_cost": "", "cmc": 0, "type_line": "Stand-in", "colors": ["U", "B"], "oracle_text": "" });
    lab.tell(json!({ "op": "classify", "id": 9, "cards": cards }));
    let c = lab.hear();
    let role = |n: &str| c["cards"][n]["role"].as_str().unwrap_or("").to_string();
    ok("classify: the answer carries the request's id", c["op"] == "classify" && c["id"] == 9);
    ok("classify: roles", role("Dark Ritual") == "mana" && role("Polymorph") == "win" && role("Necropotence") == "necro" && role("Force of Will") == "backup"
        && role("Underground Sea") == "land" && role("Demonic Tutor") == "tutor" && role("Entomb") == "tutor" && role("Reanimate") == "win"
        && role("Rhystic Study") == "blank" && role("Wheel of Fortune") == "wheel");
    ok("classify: a stand-in is a blank of its colours", c["cards"]["[blank UB]"]["key"] == "BLANK_3" && c["cards"]["[blank UB]"]["how"] == "blank");
    ok("classify: kind and how", c["cards"]["Dark Ritual"]["key"] == "DARKRIT" && c["cards"]["Dark Ritual"]["how"] == "named" && c["cards"]["Rhystic Study"]["how"] == "blank");

    // a run: two sides with different settings, the second one owed only its later games
    let n = 230;
    let mut wheel = lab_cfg();
    for (k, v) in [("wheel", "1"), ("wheelKeep", "1"), ("oppHand", "4"), ("usePowder", "false")] { assert!(wheel.set(k, v)); }
    let (res, errors) = lab.run("j1", n, vec![
        json!({ "names": poly.names, "cards": sub_db(&poly.names, &db), "cfg": {}, "from": 0 }),
        json!({ "names": classic.names, "cards": sub_db(&classic.names, &db), "cfg": { "wheel": 1, "wheelKeep": 1, "oppHand": 4, "usePowder": false }, "from": 60 }),
    ]);
    ok("run: no game failed", errors == 0);
    ok("run: the polymorph list gives the engine's own bytes", res[0] == direct(&poly, &lab_cfg(), n));
    let want = direct(&classic, &wheel, n);
    ok("run: settings are applied (wheels on, Serum Powder off) and the games before `from` are left alone", res[1][..180].iter().all(|&b| b == 0) && res[1][180..] == want[180..]);
    ok("run: the wheel settings change something", want != direct(&classic, &lab_cfg(), n));

    // a list that cannot be built fails as a whole, and the other side still runs
    let (res, errors) = lab.run("j2", 40, vec![
        json!({ "names": ["No Such Card"], "cards": {}, "cfg": {}, "from": 0 }),
        json!({ "names": poly.names, "cards": sub_db(&poly.names, &db), "cfg": {}, "from": 0 }),
    ]);
    ok("run: an unknown card fails every game of that side only", errors == 40 && res[1] == direct(&poly, &lab_cfg(), 40));

    // traces
    lab.tell(json!({ "op": "trace", "id": 3, "names": poly.names, "cards": sub_db(&poly.names, &db), "cfg": {}, "seed": SEED, "start": 0, "max": 300, "count": 2, "filter": "t1" }));
    let t = lab.hear();
    let games = t["games"].as_array().cloned().unwrap_or_default();
    let bytes = direct(&poly, &lab_cfg(), 300);
    let first_t1: Vec<usize> = (0..300).filter(|&g| bytes[3 * g] & 3 == 1).take(2).collect();
    ok("trace: the first two turn-1 games, by number", t["id"] == 3 && t["error"] == "" && games.len() == 2
        && games.iter().zip(&first_t1).all(|(g, &want)| g["game"] == want + 1 && g["turn"] == 1));
    ok("trace: each game has its log and says what was cast", games.iter().all(|g| g["lines"].as_array().is_some_and(|l| l.len() > 2 && l[0].as_str().unwrap().starts_with("keep "))
        && !g["what"].as_str().unwrap_or("").is_empty()));
    ok("trace: `next` is where the search stopped", t["next"].as_u64() == first_t1.last().map(|&g| g as u64 + 1) && t["scanned"] == t["next"]);

    // stop: nothing more has to arrive, and the process still answers
    lab.tell(json!({ "op": "run", "job": "j3", "n": 4000, "seed": SEED, "sides": [{ "names": poly.names, "cards": sub_db(&poly.names, &db), "cfg": {}, "from": 0 }] }));
    lab.tell(json!({ "op": "stop", "job": "j3" }));
    lab.tell(json!({ "op": "hello" }));
    let mut games = 0;
    let answered = loop { let m = lab.hear(); if m["op"] == "hello" { break true; } if m["op"] != "chunk" { break false; } games += m["count"].as_u64().unwrap(); };
    ok("stop: the rest of a stopped run is dropped", answered && games < 4000);

    assert!(fails.is_empty(), "{} FAILED:\n  {}", fails.len(), fails.join("\n  "));
}

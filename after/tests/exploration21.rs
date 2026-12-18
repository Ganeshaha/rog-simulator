//! research/21_exploration: the Necropotence turn-cycle model (pod::necro_cycle, necro::prot_cell, rate::CycleModel).
use rogsim_after::pod::*;
use rogsim_after::rate::*;
use rogsim_after::winrate::ConvFile;

// the optimiser's fight rule, ported: each of ours answers one of theirs, Daze with its chance, cheap ones against their
// one-mana stops, their Missteps against our cheap ones
#[test]
fn fight_rule() {
    assert_eq!(fight_n(0, 0, false, false, 0.75, 0, 0, 0), 1.0);
    assert_eq!(fight_n(0, 0, false, false, 0.75, 1, 0, 0), 0.0);
    assert_eq!(fight_n(1, 0, false, false, 0.75, 1, 0, 0), 1.0);
    assert_eq!(fight_n(1, 0, false, false, 0.75, 1, 1, 0), 0.0);
    assert_eq!(fight_n(1, 1, false, false, 0.75, 1, 1, 0), 1.0);
    assert_eq!(fight_n(1, 1, false, false, 0.75, 1, 1, 1), 0.0);   // their Misstep answers our cheap one
    assert_eq!(fight_n(1, 1, true, false, 0.75, 1, 1, 1), 1.0);    // our Misstep answers theirs
    assert!((fight_n(0, 0, false, true, 0.75, 1, 0, 0) - 0.75).abs() < 1e-12);
    // Defense Grid (128): stops everything unless a free counterspell takes it (chance `answer`)
    assert_eq!(stand_n(128, 0.75, 0.5, 0, 3, 0), 1.0);
    assert_eq!(stand_n(128, 0.75, 0.5, 1, 0, 0), 1.0);           // their one free counterspell goes on the Grid
    assert!((stand_n(128, 0.75, 0.5, 2, 0, 0) - 0.5).abs() < 1e-12);
    assert_eq!(stand_n(128 | 1, 0.75, 0.5, 2, 0, 0), 1.0);
}

// an opponent attempts Thassa's Oracle + Consultation when it holds both pieces (or tutors) and three mana plus the tutors
#[test]
fn race_attempt_rule() {
    assert!(race_attempt(true, true, &[], &[], false, 3, 0, 3));
    assert!(!race_attempt(true, true, &[], &[], false, 3, 0, 2));       // two lands in play by turn 2
    assert!(race_attempt(true, true, &[], &[], false, 2, 1, 2));        // a fast mana makes the third
    assert!(!race_attempt(true, false, &[], &[], false, 9, 9, 4));      // no Consultation, no tutor
    assert!(race_attempt(true, false, &[], &[1], false, 4, 0, 4));      // Mystical Tutor for the Consultation
    assert!(!race_attempt(false, true, &[], &[1], false, 9, 9, 4));     // Mystical cannot find the Oracle
    assert!(race_attempt(false, false, &[1, 2], &[], false, 3, 3, 3));  // 3 + 1 + 2
    assert!(!race_attempt(false, false, &[1, 2], &[], false, 3, 2, 3));
    assert!(race_attempt(false, false, &[], &[], true, 3, 3, 3));       // Ad Nauseam with six mana
}

fn conv(cyc: &[((i32, u8), f64)], n: [f64; 5]) -> ConvFile {
    let mut c = ConvFile::default();
    c.has_cycle = true; c.cycn = n; c.necro_n = n.iter().sum(); c.necro_wins = cyc.iter().map(|x| x.1).sum();
    for (k, w) in cyc { c.cyc.insert(*k, *w); }
    c
}

// with no race and nothing on the big turn the cycle value is the flat model's; the race scales it; the big turn's table
// is applied per protection cell; a turn with few samples uses the cells of all turns
#[test]
fn cycle_value() {
    let c = conv(&[((2, 0), 400.0), ((2, 1), 100.0), ((3, 1), 50.0)], [0.0, 0.0, 1000.0, 100.0, 0.0]);
    let flat = c.necro_wins / c.necro_n;
    let mut m = CycleModel { race: [0.0; 4], big: [[1.0; 256]; 4], race_scale: 1.0 };
    let v = m.value(&[&c]).unwrap();
    assert!((v[2] - 0.5).abs() < 1e-12);
    assert!((v[3] - flat).abs() < 1e-12, "turn 3 has 100 < {} samples: all turns", MIN_TURN_SAMPLES);
    m.race = [0.0, 0.0, 0.1, 0.0];
    assert!((m.value(&[&c]).unwrap()[2] - 0.45).abs() < 1e-12);
    m.race_scale = 2.0;
    assert!((m.value(&[&c]).unwrap()[2] - 0.40).abs() < 1e-12);
    // one free counterspell on their side: the cell without protection loses, the cell with one wins
    let big = CycleModel::big_row([(1, 0, 0, 1.0)].into_iter(), 0.75, 0.5);
    assert_eq!(big[0], 0.0); assert_eq!(big[1], 1.0);
    let m2 = CycleModel { race: [0.0; 4], big: [big; 4], race_scale: 1.0 };
    assert!((m2.value(&[&c]).unwrap()[2] - 0.1).abs() < 1e-12);
    // a conversion without the tally is refused when it has Necropotence games, accepted without
    let mut old = ConvFile::default(); old.necro_n = 10.0;
    assert!(m2.value(&[&old]).is_err());
    old.necro_n = 0.0;
    assert!(m2.value(&[&old]).is_ok());
}

// the cycle tables from the Blue Farm lists: deterministic, rows sum to one, the race grows with our turn, a warier table
// (more answers live) stops more of the race and more of the big turn
#[test]
fn cycle_tables() {
    let rd = |p: &str| -> serde_json::Value { serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap() };
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
    let mut db = rd(&format!("{}/data/cards.json", root));
    let ex = rd(&format!("{}/research/10_opponents/cards_extra.json", root));
    for (k, v) in ex.as_object().unwrap() { db[k.as_str()] = v.clone(); }
    let dir = format!("{}/research/10_opponents/lists", root);
    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().filter_map(|e| e.ok()).map(|e| e.path()).collect(); files.sort();
    let lists: Vec<String> = files.iter().map(|f| std::fs::read_to_string(f).unwrap()).collect();
    let pod = Pod::new(&db, &lists).unwrap();
    let a = necro_cycle(&pod, 3, 4000, 7).to_json("t");
    let b = necro_cycle(&pod, 3, 4000, 7).to_json("t");
    assert_eq!(a, b);
    for v in ["low", "central", "high"] {
        let r = |t: &str| a[v]["race"][t].as_f64().unwrap();
        assert!(r("1") < r("2") && r("2") < r("3"), "{v}");
        for t in ["1", "2", "3"] { let s: f64 = a[v]["big"][t].as_array().unwrap().iter().map(|e| e[3].as_f64().unwrap()).sum(); assert!((s - 1.0).abs() < 1e-9); }
    }
    assert!(a["high"]["race"]["3"].as_f64().unwrap() < a["low"]["race"]["3"].as_f64().unwrap());
    let paid = |v: &str| -> f64 { a[v]["big"]["2"].as_array().unwrap().iter().map(|e| e[1].as_f64().unwrap() * e[3].as_f64().unwrap()).sum() };
    assert!(paid("high") > paid("central") && paid("central") > paid("low"));
    let two = necro_cycle(&pod, 2, 4000, 7).to_json("t");
    let free = |j: &serde_json::Value| -> f64 { j["central"]["big"]["2"].as_array().unwrap().iter().map(|e| e[0].as_f64().unwrap() * e[3].as_f64().unwrap()).sum() };
    assert!(free(&two) < free(&a), "two Blue Farm opponents hold less than three");
}

// our protection cell on the big turn: free counterspells (no Pact in Final Fortune's line), cheap ones, Misstep, Daze, and
// Defense Grid only among the cards kept on the Necropotence turn
#[test]
fn prot_cell_encoding() {
    use rogsim_after::rules::*;
    let names: Vec<String> = ["Force of Will", "Pact of Negation", "Pyroblast", "Dispel", "Mental Misstep", "Daze", "Defense Grid", "Junk"].iter().map(|s| s.to_string()).collect();
    let r = Rules::new(Config::review().for_necro(), &names, &["Underground Sea".to_string()], &[]);
    let s = |v: &[&str]| Set::from_ids(&v.iter().map(|x| r.id(x).unwrap()).collect::<Vec<_>>());
    let pool = s(&["Force of Will", "Pact of Negation", "Pyroblast", "Dispel", "Mental Misstep", "Daze", "Defense Grid"]);
    assert_eq!(r.prot_cell(&pool, &s(&["Junk"]), false), 2 | (2 << 2) | 16 | 32);
    assert_eq!(r.prot_cell(&pool, &s(&["Junk"]), true), 1 | (2 << 2) | 16 | 32);
    assert_eq!(r.prot_cell(&pool, &s(&["Defense Grid"]), false), 2 | (2 << 2) | 16 | 32 | 128);
}

// --goryo-exile: a Goryo's Vengeance position is read as such and has no stuck value (Griselbrand is exiled at the end
// step); its wins are unchanged, and other lines are untouched
#[test]
fn goryo_exile_no_stuck() {
    use rogsim_after::convert::*;
    use rogsim_after::rules::*;
    use rogsim_after::trace::*;
    let text = "kind GORYO = Goryo's Vengeance\nkind REANIMATE = Reanimate\nkind LED = Lion's Eye Diamond\nkind DARKRIT = Dark Ritual\nkind GRISEL = Griselbrand\nkind RAINBOW = City of Brass\nkind BREACH = Underworld Breach\nkind BFREEZE = Brain Freeze\n\
--- game 1: win attempt on turn 2\n  T2: WIN: Goryo's Vengeance\n  state: land=1 mana=0 hand=DARKRIT | bf=RAINBOW | lib=DARKRIT,BREACH,GRISEL,RAINBOW,BFREEZE,LED\n\
--- game 2: win attempt on turn 2\n  T2: WIN: Reanimate\n  state: land=1 mana=0 hand=DARKRIT | bf=RAINBOW | lib=DARKRIT,BREACH,GRISEL,RAINBOW,BFREEZE,LED\n";
    let run = |on: bool| { let mut c = Config::review(); c.goryo_exile = on; let w = World::new(Trace::parse_text(text), c);
        let p = position_res(&w, &w.trace.games[0]).ok().unwrap(); assert!(p.goryo && !p.reanimate);
        let q = position_res(&w, &w.trace.games[1]).ok().unwrap(); assert!(!q.goryo && q.reanimate);
        convert(&w, 50, 3) };
    let (off, on) = (run(false), run(true));
    let all = |c: &ConvertResult| c.gris.iter().find(|x| x.0 == "all").unwrap().1.clone();
    let (a, b) = (all(&off), all(&on));
    assert_eq!(a.wins, b.wins);
    assert!(b.stuck <= a.stuck);
    // the Reanimate game keeps its stuck value: the difference is the Goryo game's alone
    let g0 = &off.gris; let _ = g0;
    assert!(a.pos.len() == 2 && b.pos.len() == 2);
    assert_eq!(b.pos[0].1, 0.0);
    assert_eq!(a.pos[1], b.pos[1]);
    // Shallow Grave is read the same way
    let t2 = "kind SHALLOW = Shallow Grave\nkind DARKRIT = Dark Ritual\nkind GRISEL = Griselbrand\nkind RAINBOW = City of Brass\n--- game 1: win attempt on turn 2\n  T2: WIN: Shallow Grave\n  state: land=1 mana=0 hand=DARKRIT | bf=RAINBOW | lib=DARKRIT,GRISEL\n";
    let w = World::new(Trace::parse_text(t2), Config::review());
    assert!(position_res(&w, &w.trace.games[0]).ok().unwrap().goryo);
}

// --adn-fix: an Ad Nauseam position costs five and has no stuck value (no Griselbrand stays in play); without the switch
// it is read as before (cost four, stuck value kept); other lines are untouched
#[test]
fn adn_fix_cost_and_no_stuck() {
    use rogsim_after::convert::*;
    use rogsim_after::rules::*;
    use rogsim_after::trace::*;
    let text = "kind ADN = Ad Nauseam\nkind REANIMATE = Reanimate\nkind LED = Lion's Eye Diamond\nkind DARKRIT = Dark Ritual\nkind GRISEL = Griselbrand\nkind RAINBOW = City of Brass\nkind BREACH = Underworld Breach\nkind BFREEZE = Brain Freeze\n\
--- game 1: win attempt on turn 2\n  T2: WIN: Ad Nauseam\n  state: land=1 mana=6 hand=DARKRIT | bf=RAINBOW | lib=DARKRIT,BREACH,GRISEL,RAINBOW,BFREEZE,LED\n\
--- game 2: win attempt on turn 2\n  T2: WIN: Reanimate\n  state: land=1 mana=0 hand=DARKRIT | bf=RAINBOW | lib=DARKRIT,BREACH,GRISEL,RAINBOW,BFREEZE,LED\n";
    let run = |on: bool| { let mut c = Config::review(); c.goryo_exile = true; c.adn_fix = on; let w = World::new(Trace::parse_text(text), c);
        let p = position_res(&w, &w.trace.games[0]).ok().unwrap(); assert!(p.adn && !p.goryo && !p.reanimate);
        assert_eq!(p.core.left, if on { 1 } else { 2 });
        let q = position_res(&w, &w.trace.games[1]).ok().unwrap(); assert!(!q.adn && q.reanimate);
        convert(&w, 50, 3) };
    let (off, on) = (run(false), run(true));
    let all = |c: &ConvertResult| c.gris.iter().find(|x| x.0 == "all").unwrap().1.clone();
    let (a, b) = (all(&off), all(&on));
    assert!(a.pos.len() == 2 && b.pos.len() == 2);
    assert_eq!(b.pos[0].1, 0.0);
    assert!(b.stuck <= a.stuck);
    assert_eq!(a.pos[1], b.pos[1]);
}

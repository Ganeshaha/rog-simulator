//! Tests of the rules fixes of research/16_engine_additions (the port differs from the Python on these points on purpose).
use rogsim_after::necro::*;
use rogsim_after::rules::*;
use rogsim_after::trace::*;
use rogsim_after::winrate::*;
use serde_json::{json, Value};

fn rules() -> Rules {
    let lands: Vec<String> = ["Underground Sea", "Badlands"].iter().map(|s| s.to_string()).collect();
    Rules::new(Config::review().for_necro(), &[], &lands, &[])
}
fn rules_junk() -> Rules {
    let lands: Vec<String> = ["Underground Sea", "Badlands"].iter().map(|s| s.to_string()).collect();
    Rules::new(Config::review().for_necro(), &["Junk".to_string()], &lands, &[])
}
/// a library whose 37 first cards are drawn with Necropotence (3 life paid): `last` comes after them
fn deep(r: &Rules, last: &[&str]) -> Vec<Id> { let mut v = vec![r.id("Junk").unwrap(); 37]; v.extend(ids(r, last)); v }
fn ids(r: &Rules, names: &[&str]) -> Vec<Id> { names.iter().map(|n| r.id(n).unwrap_or_else(|| panic!("{}", n))).collect() }
fn keep() -> Vec<String> { DEFAULT_KEEP.split(',').map(|s| s.to_string()).collect() }
fn cards() -> Value { serde_json::from_slice(&std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/cards.json")).unwrap()).unwrap() }
fn wins(res: &[(&'static str, f64)]) -> f64 { res.iter().find(|x| x.0 == KEY_WINS).map_or(0.0, |x| x.1) }

// 1. Imperial Seal costs 2 life
#[test]
fn imperial_seal_costs_two_life() {
    assert!(cards()["Imperial Seal"]["oracle_text"].as_str().unwrap().contains("You lose 2 life"));
    assert_eq!(life_loss(0, 0, 1), 5, "3 for the cast + 2 for one Imperial Seal");
    assert_eq!(life_loss(1, 1, 1), 1 + 2 + 2 + 3);
    // Griselbrand side: 4 Seals = 8 life = 31 left = 4 activations (the Python counted 4 life: 5 activations)
    let p = PositionCore { left: 0, fetches: 0, turn: 1, land_drop: false, first_played: 1, vamp: 0, seal: 4, reanimate: false, bf_land: vec![], bf_tomb: vec![], wishclaw: false, chain: (0, 0) };
    let (_, _, acts) = rules().sample_core(&p, &[], &[], &[], 5, true);
    assert_eq!(acts, 4);
}

// 2. Wishclaw Talisman: NOT changed. It costs {1}{B} to cast and {1} to activate, 3 in all (1 on the battlefield), as the code has it.
#[test]
fn wishclaw_costs_three_in_hand_one_on_the_battlefield() {
    let c = cards();
    assert_eq!(c["Wishclaw Talisman"]["mana_cost"], "{1}{B}");
    assert!(c["Wishclaw Talisman"]["oracle_text"].as_str().unwrap().contains("{1}, {T}"));
    let r = rules();
    let k = r.k.wishclaw;
    assert_eq!(r.hand_tutor.iter().find(|x| x.0 == k).unwrap().1, 2 + 1);
    // on the battlefield ("Wishclaw*"): activation only, so the way to a piece costs 1 + the piece
    let pool = Set::from_ids(&[r.k.wishstar]);
    let lib = Set::from_ids(&[r.k.breach]);
    let w = r.ways(r.k.breach, &pool, &lib, 0, &pool, &Used::none(), false, &Set::new());
    assert!(w.iter().any(|x| x.cost == 1 + 2 && x.used.has(r.k.wishstar)));
}

// 3. Personal Tutor finds sorceries only; both enablers are instants
#[test]
fn personal_tutor_cannot_find_the_enablers() {
    let c = cards();
    assert_eq!(c["Personal Tutor"]["type_line"], "Sorcery");
    assert!(c["Personal Tutor"]["oracle_text"].as_str().unwrap().contains("a sorcery card"));
    assert_eq!(c["Borne Upon a Wind"]["type_line"], "Instant");
    assert_eq!(c["Final Fortune"]["type_line"], "Instant");
    let r = rules();
    let out = ids(&r, &["Underground Sea", "Badlands"]);
    let res = r.necro_core(&keep(), false, 3, &[], &ids(&r, &["Personal Tutor", "Underground Sea"]), &out);
    assert_eq!(res[0].0, KEY_NOENABLER, "{:?}", res);
    // control: Vampiric Tutor finds an instant
    let res = r.necro_core(&keep(), false, 3, &[], &ids(&r, &["Vampiric Tutor", "Underground Sea"]), &out);
    assert_ne!(res[0].0, KEY_NOENABLER, "{:?}", res);
}

// 4. Rain of Filth: one black per LAND we control (not per permanent)
#[test]
fn rain_of_filth_counts_lands_not_permanents() {
    let r = rules();
    let hand = ids(&r, &["Borne Upon a Wind", "Rain of Filth", "Underworld Breach", "Brain Freeze", "Mnemonic Betrayal", "Lion's Eye Diamond"]);
    // three Moxen and no land: Rain adds nothing (and needs two lands to be cast at all in this model)
    let res = r.necro_core(&keep(), false, 3, &[], &hand, &ids(&r, &["Chrome Mox", "Mox Diamond", "Mox Amber"]));
    assert_eq!(wins(&res), 0.0, "{:?}", res);
    // control: three lands in play, Rain of Filth makes the mana and the line wins
    let lands: Vec<String> = ["Underground Sea", "Badlands", "Volcanic Island"].iter().map(|s| s.to_string()).collect();
    let r3 = Rules::new(Config::review().for_necro(), &[], &lands, &[]);
    let hand = ids(&r3, &["Borne Upon a Wind", "Rain of Filth", "Underworld Breach", "Brain Freeze", "Mnemonic Betrayal", "Lion's Eye Diamond"]);
    // (research/17_audit_fixes: with Necropotence in play the Diamond's discard is exiled, so the line needs 7 before the
    // Diamond: five lands, 3 after Borne Upon a Wind, and Rain of Filth's 5 for 1)
    let res = r3.necro_core(&keep(), false, 3, &[], &hand, &[r3.id("Underground Sea").unwrap(); 5]);
    assert_eq!(wins(&res), 1.0, "{:?}", res);
    let hand = ids(&r3, &["Borne Upon a Wind", "Underworld Breach", "Brain Freeze", "Mnemonic Betrayal", "Lion's Eye Diamond"]);
    let res = r3.necro_core(&keep(), false, 3, &[], &hand, &[r3.id("Underground Sea").unwrap(); 5]);
    assert_eq!(wins(&res), 0.0, "without Rain of Filth {:?}", res);
}

// 5. Final Fortune: paid for, and the rituals spent on the first turn are gone in the extra turn
#[test]
fn final_fortune_does_not_reuse_spent_rituals() {
    // (research/17_audit_fixes: rebuilt so that the Diamond's discard, exiled under Necropotence, does not decide it.)
    // Final Fortune is found with Demonic Tutor (2 more) deep in the library, Mnemonic Betrayal after it; the extra turn
    // needs Breach 2 + Brain Freeze 2 before the Diamond.
    let r = rules_junk();
    let hand = ids(&r, &["Demonic Tutor", "Dark Ritual", "Lion's Eye Diamond", "Underworld Breach", "Brain Freeze"]);
    let lib = deep(&r, &["Final Fortune", "Mnemonic Betrayal"]);
    // two lands: Demonic Tutor and Final Fortune (4) need the Dark Ritual, so there is none left for the extra turn (2)
    let res = r.necro_core(&keep(), false, 3, &lib, &hand, &ids(&r, &["Underground Sea", "Badlands"]));
    assert_eq!(wins(&res), 0.0, "{:?}", res);
    // control: four lands pay for both
    let res = r.necro_core(&keep(), false, 3, &lib, &hand, &[r.id("Underground Sea").unwrap(); 4]);
    assert_eq!(wins(&res), 1.0, "{:?}", res);
}

// 5b. Mana Vault does not untap in the extra turn: like a ritual, its mana is had in one of the two turns
#[test]
fn final_fortune_does_not_reuse_mana_vault() {
    // (research/17_audit_fixes: rebuilt as the test above)
    let r = rules_junk();
    let hand = ids(&r, &["Demonic Tutor", "Mana Vault", "Lion's Eye Diamond", "Underworld Breach", "Brain Freeze"]);
    let lib = deep(&r, &["Final Fortune", "Mnemonic Betrayal"]);
    // two lands: Demonic Tutor and Final Fortune need the Vault's mana, so there is none left for the extra turn
    let res = r.necro_core(&keep(), false, 3, &lib, &hand, &ids(&r, &["Underground Sea", "Badlands"]));
    assert_eq!(wins(&res), 0.0, "{:?}", res);
    // control: four lands pay for Demonic Tutor and Final Fortune, the Vault is still unused in the extra turn
    let res = r.necro_core(&keep(), false, 3, &lib, &hand, &[r.id("Underground Sea").unwrap(); 4]);
    assert_eq!(wins(&res), 1.0, "{:?}", res);
}

// 6. The cost of the winning spell comes from the card, not a default of 4
#[test]
fn spell_costs_match_the_cards() {
    let c = cards();
    for (n, cost) in SPELL_COST { assert_eq!(c[n]["cmc"].as_i64().unwrap() as i32, cost, "{}", n); }
    assert_eq!(spell_cost("Reanimate"), 1);
    assert_eq!(spell_cost("Animate Dead"), 2);
    assert_eq!(spell_cost("Necromancy"), 3);
    assert_eq!(spell_cost("Exhume"), 2);
    assert_eq!(spell_cost("Beseech the Mirror (bargained)"), 4);
    // through the trace reader: 6 mana left after a Necromancy at 3 leaves 3 (a default of 4 left 2)
    let text = "kind GRISEL = Griselbrand\nkind NECROMANCY = Necromancy\nkind DUAL_UB = Underground Sea\n--- game 1: win attempt on turn 1\n  T1: WIN: Necromancy\n     state: land=0 mana=6 hand=NECROMANCY | bf=DUAL_UB | lib=GRISEL,\n";
    let w = World::new(Trace::parse_text(text), Config::review());
    let p = position_res(&w, &w.trace.games[0]).ok().unwrap();
    assert_eq!(p.core.left, 3);
}

// 7. a resolved natural Breach is worth `after`, not a Griselbrand position
#[test]
fn natural_breach_is_worth_after() {
    let st = stats_from_value(&json!({"base": {"by": [0.1, 0.1, 0.1], "resolves": [0.1, 0.1, 0.1], "resolvesNecro": [0.0, 0.0, 0.0], "resolvesBreach": [0.02, 0.02, 0.02]}})).unwrap();
    let mut g = Gris::new();
    g.insert("all".into(), (0.8, 0.1, 0.1));      // a Griselbrand resolve is worth 0.8 x 0.95 + 0.1 x 0.55 + 0.1 x 0.35 = 0.85
    let (gr, ne, late) = parts(&st, &g, None, &CENTRAL).unwrap();
    assert!((gr - (0.08 * 0.85 + 0.02 * 0.95)).abs() < 1e-12, "{}", gr);
    assert_eq!(ne, 0.0);
    assert!((late - 0.9 * 0.08).abs() < 1e-12);
}

// loud parsing: an attempt that cannot be read is counted, and 0.5% is the limit
#[test]
fn unreadable_attempts_are_counted() {
    let head = "kind GRISEL = Griselbrand\nkind REANIMATE = Reanimate\nkind DUAL_UB = Underground Sea\n";
    let ok = "--- game 1: win attempt on turn 1\n  T1: WIN: Reanimate\n     state: land=0 mana=6 hand=REANIMATE | bf=DUAL_UB | lib=GRISEL,\n";
    let bad_state = "--- game 2: win attempt on turn 1\n  T1: WIN: Reanimate\n     state: land=oops\n";
    // research/20_adversarial: the Lion's Eye Diamond suffix is now read (adversarial20.rs); a spell in no kind list is the example
    let bad_spell = "--- game 3: win attempt on turn 1\n  T1: WIN: Shallow Grave\n     state: land=0 mana=6 hand=REANIMATE | bf=DUAL_UB | lib=GRISEL,\n";
    let bad_head = "--- game 4: win attempt on turn x\n  T1: WIN: Reanimate\n";
    let w = World::new(Trace::parse_text(&format!("{}{}{}{}{}", head, ok, bad_state, bad_spell, bad_head)), Config::review());
    let rep = w.parse_report();
    assert_eq!((rep.attempts, rep.skipped, rep.bad_header, rep.bad_state, rep.unknown_spell), (4, 3, 1, 1, 1), "{}", rep.summary());
    assert_eq!(rep.examples.len(), 3);
    assert!(rep.too_many());
    let w = World::new(Trace::parse_text(&format!("{}{}", head, ok)), Config::review());
    assert_eq!(w.parse_report().skipped, 0);
}

// a pod without its stats file is an error, not another pod in its place
#[test]
fn missing_pod_is_an_error() {
    let st = stats_from_value(&json!({"base": {"by": [0.1, 0.1, 0.1], "resolves": [0.1, 0.1, 0.1], "resolvesNecro": [0.0, 0.0, 0.0]}})).unwrap();
    let mut d = Data { stats: Default::default(), conv: vec![] };
    d.stats.insert("3farm".into(), vec![(101, st)]);
    let e = rate_row("x", &d).unwrap_err();
    assert!(e.contains("3farm_removal"), "{}", e);
}

fn run(args: &[&str]) -> (i32, String) {
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_rogsim-after")).args(args).output().unwrap();
    (o.status.code().unwrap_or(-1), String::from_utf8_lossy(&o.stderr).to_string())
}

// mistyped options are rejected; so is a trace of which more than 0.5% of the attempts cannot be read
#[test]
fn bad_options_and_bad_traces_stop_the_run() {
    let dir = std::env::temp_dir().join("rogsim_after_test_loud");
    std::fs::create_dir_all(&dir).unwrap();
    let t = dir.join("t.txt");
    std::fs::write(&t, "kind GRISEL = Griselbrand\nkind REANIMATE = Reanimate\nkind DUAL_UB = Underground Sea\n--- game 1: win attempt on turn 1\n  T1: WIN: Reanimate\n     state: land=0 mana=6 hand=REANIMATE | bf=DUAL_UB | lib=GRISEL,\n--- game 2: win attempt on turn 1\n  T1: WIN: Reanimate\n     state: land=oops\n").unwrap();
    let ts = t.to_str().unwrap();
    let (rc, err) = run(&["convert", ts, "--sample", "3"]);
    assert_eq!(rc, 2); assert!(err.contains("unknown option --sample"), "{}", err);
    let (rc, err) = run(&["convert", ts, "--samples", "3", "--out", dir.join("o.json").to_str().unwrap()]);
    assert_eq!(rc, 2, "{}", err);
    assert!(err.contains("1 of 2 attempts skipped") && err.contains("e.g. game 2: unreadable state line"), "{}", err);
    std::fs::remove_dir_all(&dir).ok();
}

// Mox Opal: a Wishclaw Talisman cast this turn or already in play is an artifact for metalcraft (Opal is tapped before Wishclaw is activated)
#[test]
fn wishclaw_counts_for_mox_opal() {
    let r = rules();
    assert!(r.arts.has(r.k.wishclaw), "Wishclaw in play (art_bf) counts");
    let k = &r.k;
    // cast this turn: Opal + Lotus Petal + Wishclaw = metalcraft, one more mana than without Wishclaw
    let with = r.mana(&Set::from_ids(&[k.opal, k.petal, k.wishclaw]), false, 0, false, 0, 0).0;
    let without = r.mana(&Set::from_ids(&[k.opal, k.petal]), false, 0, false, 0, 0).0;
    assert_eq!((with, without), (2, 1));
    // already in play (art_bf = 1) with a Petal in hand
    assert_eq!(r.mana(&Set::from_ids(&[k.opal, k.petal]), false, 0, false, 0, 1).0, 2);
}

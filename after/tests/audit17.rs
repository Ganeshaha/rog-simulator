//! Tests of the after-attempt fixes of research/17_audit_fixes (the card audit of research/16_engine_additions).
//! These use only functions the model had before the fixes, so each one was run against the code of before and failed there.
use rogsim_after::necro::*;
use rogsim_after::rules::*;
use rogsim_after::trace::*;

fn s(v: &[&str]) -> Vec<String> { v.iter().map(|x| x.to_string()).collect() }
fn ids(r: &Rules, names: &[&str]) -> Vec<Id> { names.iter().map(|n| r.id(n).unwrap_or_else(|| panic!("{}", n))).collect() }
fn keep() -> Vec<String> { DEFAULT_KEEP.split(',').map(|s| s.to_string()).collect() }
fn get<'a>(res: &[(&'static str, f64)], k: &str) -> f64 { res.iter().find(|x| x.0 == k).map_or(0.0, |x| x.1) }
fn core(seal: i32, turn: i32, left: i32, n_out: usize) -> PositionCore {
    PositionCore { left, fetches: 0, turn, land_drop: false, first_played: 1, vamp: 0, seal, reanimate: false,
        bf_land: vec![true; n_out], bf_tomb: vec![false; n_out], wishclaw: false, chain: (0, 0) }
}

// 16a. Steam Vents is a shock land (2 life), Shivan Reef a pain land (1 a turn it taps): Griselbrand draws fewer
#[test]
fn steam_vents_and_shivan_reef_cost_life() {
    let r = Rules::new(Config::review(), &[], &s(&["Underground Sea", "Shivan Reef", "Steam Vents"]), &[]);
    // two Imperial Seals: 4 life, 35 left = 5 activations; one more life is 4
    let p = core(2, 1, 0, 1);
    let acts = |land: &str| r.sample_core(&p, &[], &[], &[r.id(land)], 5, true).2;
    assert_eq!(acts("Underground Sea"), 5);
    assert_eq!(acts("Shivan Reef"), 4, "Shivan Reef: 1 damage");
    assert_eq!(acts("Steam Vents"), 4, "Steam Vents: 2 life");
}

// 16b. Sandstone Needle and Dwarven Ruins are lands; a land that enters tapped gives no mana the turn it is played
#[test]
fn needle_and_ruins_are_lands_and_enter_tapped() {
    for k in ["NEEDLE", "SACL_R", "DEPL_B", "SACL_B", "TOWER"] { assert!(is_land_kind(k), "{}", k); }
    let text = "kind NEEDLE = Sandstone Needle\nkind SACL_R = Dwarven Ruins\nkind DUAL_UB = Underground Sea\n";
    let w = World::new(Trace::parse_text(text), Config::review());
    let r = &w.rules;
    for n in ["Sandstone Needle", "Dwarven Ruins", "Underground Sea"] { assert!(r.land.has(r.id(n).unwrap()), "{}", n); }
    let needle = Set::from_ids(&ids(r, &["Sandstone Needle"]));
    assert_eq!(r.mana(&needle, true, 1, false, 0, 0).0, 0, "Sandstone Needle enters tapped");
    let sea = Set::from_ids(&ids(r, &["Underground Sea"]));
    assert_eq!(r.mana(&sea, true, 1, false, 0, 0).0, 1);
}

// 16c. The burst lands give two the next turn (the Necropotence model's mana of the turn after)
#[test]
fn burst_lands_give_two_next_turn() {
    let names = s(&["Peat Bog", "Ebon Stronghold", "Crystal Vein", "Sandstone Needle", "Dwarven Ruins", "Underground Sea"]);
    let r = Rules::new(Config::review().for_necro(), &names, &names, &[]);
    for n in ["Peat Bog", "Ebon Stronghold", "Crystal Vein", "Sandstone Needle", "Dwarven Ruins"] {
        assert_eq!(r.perm[r.id(n).unwrap() as usize], Some(2), "{}", n);
    }
    assert_eq!(r.perm[r.id("Underground Sea").unwrap() as usize], None, "a plain land: 1 by default");
}

/// A Necropotence game: Necropotence cast on turn 3 with one land in play, a library of 40 blanks and Borne Upon a Wind.
fn necro_trace(land_kind: &str, land: &str) -> String {
    let mut t = format!("kind NECRO = Necropotence\nkind BORNE = Borne Upon a Wind\nkind {} = {}\n", land_kind, land);
    for _ in 0..40 { t.push_str("kind JUNK = Junk\n"); }
    t.push_str("--- game 1: win attempt on turn 3\n");
    t.push_str(&format!("  T1: land {}\n", land));
    t.push_str("  T3: CAST NECRO: Necropotence\n");
    t.push_str(&format!("     state: land=0 mana=0 hand=NECRO | bf={} | lib=BORNE,{}| pool=0:1\n", land_kind, "JUNK,".repeat(40)));
    t
}

// 10. The Necropotence model counts the life paid to lands: Ancient Tomb on turns 1-3 is 6 life, 6 cards fewer
#[test]
fn necropotence_counts_ancient_tomb() {
    let share = |land_kind: &str, land: &str| {
        let w = World::new(Trace::parse_text(&necro_trace(land_kind, land)), Config::review().for_necro());
        let res = necro(&w, 4000, 7, &keep());
        let n = res.n as f64;
        res.tot.iter().find(|x| x.0 == KEY_NOENABLER).map_or(0.0, |x| x.1) / n
    };
    // 41 cards: 8 + (40 - 3 - 9) = 36 seen with an Underground Sea (5/41 miss), 8 + (40 - 9 - 9) = 30 with the Tomb (11/41)
    let sea = share("DUAL_UB", "Underground Sea");
    let tomb = share("TOMB", "Ancient Tomb");
    assert!((sea - 5.0 / 41.0).abs() < 0.025, "{}", sea);
    assert!((tomb - 11.0 / 41.0).abs() < 0.025, "{}", tomb);
}

// 11. Necropotence exiles discarded cards: cracking Lion's Eye Diamond exiles the hand, so Breach, Brain Freeze and the
// finisher in hand are paid before the Diamond's mana
#[test]
fn necropotence_exiles_the_diamond_discard() {
    let r = Rules::new(Config::review().for_necro(), &[], &s(&["Underground Sea"]), &[]);
    let hand = ids(&r, &["Borne Upon a Wind", "Lion's Eye Diamond", "Underworld Breach", "Brain Freeze", "Mnemonic Betrayal"]);
    let lands = |n: usize| vec![r.id("Underground Sea").unwrap(); n];
    // four lands: Borne Upon a Wind leaves 2: Breach, then the Diamond's 3 for Brain Freeze; but the hand is exiled
    let res = r.necro_core(&keep(), false, 3, &[], &hand, &lands(4));
    assert_eq!(get(&res, KEY_WINS), 0.0, "{:?}", res);
    // control: nine lands leave 7: Breach 2 + Brain Freeze 2 + Mnemonic Betrayal 3 before the Diamond
    let res = r.necro_core(&keep(), false, 3, &[], &hand, &lands(9));
    assert_eq!(get(&res, KEY_WINS), 1.0, "{:?}", res);
}

// 13. One Griselbrand to sacrifice: Diabolic Intent (for Breach) and Culling the Weak cannot both have him
#[test]
fn one_body_for_intent_and_culling() {
    let r = Rules::new(Config::review(), &[], &s(&["Underground Sea"]), &[]);
    let hand = ids(&r, &["Diabolic Intent", "Culling the Weak", "Brain Freeze", "Lion's Eye Diamond", "Mnemonic Betrayal"]);
    let lib = ids(&r, &["Underworld Breach"]);
    // 3 mana: Intent + Breach is 4, so it needs Culling's mana, which needs Griselbrand too
    let p = core(0, 1, 3, 0);
    assert_eq!(r.sample_core(&p, &lib, &hand, &[], 0, false).0, 0.0);
    // control: after a Reanimate Rograkh is the second body
    let p2 = PositionCore { reanimate: true, ..p.clone() };
    assert_eq!(r.sample_core(&p2, &lib, &hand, &[], 0, false).0, 1.0);
    // control: 4 mana pay for Intent + Breach without Culling
    let p4 = core(0, 1, 4, 0);
    assert_eq!(r.sample_core(&p4, &lib, &hand, &[], 0, false).0, 1.0);
}

// 14. Lotus Petal is no Breach loop (one mana a cycle against Brain Freeze's two): the finisher's five mana are charged
#[test]
fn lotus_petal_is_no_loop() {
    let r = Rules::new(Config::review(), &[], &s(&["Underground Sea"]), &[]);
    let pool = Set::from_ids(&ids(&r, &["Underworld Breach", "Brain Freeze", "Lotus Petal", "Mnemonic Betrayal"]));
    let none = Set::new();
    // 3 + Petal = 4: Breach and Brain Freeze, no loop
    assert_eq!(r.wins(&pool, &pool, &none, false, 0, 0, false, 3, &none, 0).0, 0.0);
    // control: 8 + Petal pay Breach, Brain Freeze and the finisher's five
    assert_eq!(r.wins(&pool, &pool, &none, false, 0, 0, false, 8, &none, 0).0, 1.0);
    // control: Lion's Eye Diamond is the loop
    let pool = Set::from_ids(&ids(&r, &["Underworld Breach", "Brain Freeze", "Lion's Eye Diamond", "Mnemonic Betrayal"]));
    assert_eq!(r.wins(&pool, &pool, &none, false, 0, 0, false, 2, &none, 0).0, 1.0);
}

// 12a. Final Fortune paid with Lotus Petal: the Petal is gone in the extra turn
#[test]
fn final_fortune_does_not_reuse_lotus_petal() {
    let r = Rules::new(Config::review().for_necro(), &[], &s(&["Underground Sea"]), &[]);
    let hand = ids(&r, &["Final Fortune", "Lotus Petal", "Dark Ritual", "Underworld Breach", "Brain Freeze", "Mnemonic Betrayal", "Cabal Ritual"]);
    let lands = |n: usize| vec![r.id("Underground Sea").unwrap(); n];
    let res = r.necro_core(&keep(), false, 3, &[], &hand, &lands(1));
    assert_eq!(get(&res, KEY_WINS), 0.0, "{:?}", res);
    // control: two lands pay for Final Fortune, the Petal is still there in the extra turn
    let res = r.necro_core(&keep(), false, 3, &[], &hand, &lands(2));
    assert_eq!(get(&res, KEY_WINS), 1.0, "{:?}", res);
}

// 12b. Final Fortune paid with Rain of Filth: the lands sacrificed are gone in the extra turn
#[test]
fn final_fortune_does_not_reuse_rain_of_filth_lands() {
    let r = Rules::new(Config::review().for_necro(), &s(&["Junk"]), &s(&["Underground Sea"]), &[]);
    // Final Fortune is found with Demonic Tutor (2 more), deep in the library
    let hand = ids(&r, &["Demonic Tutor", "Rain of Filth", "Underworld Breach", "Brain Freeze", "Mnemonic Betrayal", "Dark Ritual"]);
    let mut lib = vec![r.id("Junk").unwrap(); 36]; lib.push(r.id("Final Fortune").unwrap());
    let lands = |n: usize| vec![r.id("Underground Sea").unwrap(); n];
    let res = r.necro_core(&keep(), false, 3, &lib, &hand, &lands(3));
    assert_eq!(get(&res, KEY_WINS), 0.0, "{:?}", res);
    // control: five lands pay for both without Rain of Filth
    let res = r.necro_core(&keep(), false, 3, &lib, &hand, &lands(5));
    assert_eq!(get(&res, KEY_WINS), 1.0, "{:?}", res);
}

// 12c. In Final Fortune's line Pact of Negation is no free counterspell: its {3}{U}{U} is due in the extra turn's upkeep
#[test]
fn final_fortune_line_has_no_free_pact() {
    let r = Rules::new(Config::review().for_necro(), &[], &s(&["Underground Sea"]), &[]);
    let lands = vec![r.id("Underground Sea").unwrap(); 9];
    let hand = ids(&r, &["Final Fortune", "Pact of Negation", "Lion's Eye Diamond", "Underworld Breach", "Brain Freeze", "Mnemonic Betrayal"]);
    let res = r.necro_core(&keep(), false, 3, &[], &hand, &lands);
    assert_eq!(get(&res, KEY_WINS), 1.0, "{:?}", res);
    assert_eq!(get(&res, KEY_CTR), 0.0, "{:?}", res);
    // control: Force of Will is free in either line
    let hand = ids(&r, &["Final Fortune", "Force of Will", "Lion's Eye Diamond", "Underworld Breach", "Brain Freeze", "Mnemonic Betrayal"]);
    let res = r.necro_core(&keep(), false, 3, &[], &hand, &lands);
    assert_eq!(get(&res, KEY_CTR), 1.0, "{:?}", res);
    // control: with Borne Upon a Wind the Pact is free (no extra turn)
    let hand = ids(&r, &["Borne Upon a Wind", "Pact of Negation", "Lion's Eye Diamond", "Underworld Breach", "Brain Freeze", "Mnemonic Betrayal"]);
    let res = r.necro_core(&keep(), false, 3, &[], &hand, &lands);
    assert_eq!(get(&res, KEY_CTR), 1.0, "{:?}", res);
}

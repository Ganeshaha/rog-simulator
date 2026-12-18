//! research/18_overnight: checks of the Necropotence fixes the owner asked about that had no test of their own.
use rogsim_after::necro::*;
use rogsim_after::rules::*;

fn ids(r: &Rules, names: &[&str]) -> Vec<Id> { names.iter().map(|n| r.id(n).unwrap_or_else(|| panic!("{}", n))).collect() }
fn keep() -> Vec<String> { DEFAULT_KEEP.split(',').map(|s| s.to_string()).collect() }
fn wins(res: &[(&'static str, f64)]) -> f64 { res.iter().find(|x| x.0 == KEY_WINS).map_or(0.0, |x| x.1) }
fn rules_junk() -> Rules {
    let lands: Vec<String> = ["Underground Sea", "Badlands"].iter().map(|s| s.to_string()).collect();
    Rules::new(Config::review().for_necro(), &["Junk".to_string()], &lands, &[])
}
fn deep(r: &Rules, last: &[&str]) -> Vec<Id> { let mut v = vec![r.id("Junk").unwrap(); 37]; v.extend(ids(r, last)); v }

// Grim Monolith does not untap in Final Fortune's extra turn (it makes its mana in one of the two turns), as Mana Vault
#[test]
fn final_fortune_does_not_reuse_grim_monolith() {
    let r = rules_junk();
    let hand = ids(&r, &["Demonic Tutor", "Grim Monolith", "Lion's Eye Diamond", "Underworld Breach", "Brain Freeze"]);
    let lib = deep(&r, &["Final Fortune", "Mnemonic Betrayal"]);
    // two lands pay Grim Monolith; Demonic Tutor and Final Fortune need its three, so none is left for the extra turn
    let res = r.necro_core(&keep(), false, 3, &lib, &hand, &ids(&r, &["Underground Sea", "Badlands"]));
    assert_eq!(wins(&res), 0.0, "{:?}", res);
    // control: six lands pay for Demonic Tutor and Final Fortune, the Monolith is still unused in the extra turn
    let res = r.necro_core(&keep(), false, 3, &lib, &hand, &[r.id("Underground Sea").unwrap(); 6]);
    assert_eq!(wins(&res), 1.0, "{:?}", res);
}

// Spent rituals are gone in the extra turn: Dark Ritual that paid for Final Fortune is not cast again
#[test]
fn final_fortune_does_not_reuse_dark_ritual() {
    let r = rules_junk();
    let hand = ids(&r, &["Final Fortune", "Dark Ritual", "Lion's Eye Diamond", "Underworld Breach", "Brain Freeze", "Mnemonic Betrayal"]);
    // one land: Final Fortune needs Dark Ritual (1 -> 3); the extra turn has one land, too little for Breach and Brain Freeze
    let res = r.necro_core(&keep(), false, 3, &[], &hand, &[r.id("Underground Sea").unwrap(); 1]);
    assert_eq!(wins(&res), 0.0, "{:?}", res);
}

fn rules_cfg(cap: bool, dominance: bool) -> Rules {
    let lands: Vec<String> = ["Underground Sea", "Badlands"].iter().map(|s| s.to_string()).collect();
    let mut c = Config::review().for_necro(); c.necro_cap = cap; c.dominance = dominance;
    Rules::new(c, &["Junk".to_string()], &lands, &[])
}

// Necrodominance: every card that would go to our graveyard is exiled, so Underworld Breach has nothing to escape
#[test]
fn necrodominance_has_no_breach_loop() {
    let hand = ["Demonic Tutor", "Grim Monolith", "Lion's Eye Diamond", "Underworld Breach", "Brain Freeze"];
    let lib = ["Final Fortune", "Mnemonic Betrayal"];
    let r = rules_cfg(true, false);
    let res = r.necro_core(&keep(), false, 3, &deep(&r, &lib), &ids(&r, &hand), &[r.id("Underground Sea").unwrap(); 6]);
    assert_eq!(wins(&res), 1.0, "{:?}", res);
    let r = rules_cfg(true, true);
    let res = r.necro_core(&keep(), false, 3, &deep(&r, &lib), &ids(&r, &hand), &[r.id("Underground Sea").unwrap(); 6]);
    assert_eq!(wins(&res), 0.0, "{:?}", res);
}

// Final Fortune is cast in the big turn's end step, when the Necropotence cards arrive; the cleanup step then discards down
// to seven, so a line that needs more than seven cards in the extra turn fails (rule 514.1)
#[test]
fn final_fortune_hand_is_seven_cards() {
    // one land in play: the extra turn needs Breach, Brain Freeze, the finisher, the Diamond and the mana of five rituals
    // the big turn's cards (library from the ninth card on): the pieces, the Diamond and rituals
    let big = ["Underworld Breach", "Brain Freeze", "Mnemonic Betrayal", "Lion's Eye Diamond",
        "Dark Ritual", "Cabal Ritual", "Desperate Ritual", "Pyretic Ritual", "Rite of Flame", "Seething Song"];
    let lib = |r: &Rules, n: usize| -> Vec<Id> { let mut v = vec![r.id("Junk").unwrap(); 8]; v.extend(ids(r, &big[..n])); v };
    let out = ["Underground Sea"];
    let w = |cap: bool, n: usize| { let r = rules_cfg(cap, false); wins(&r.necro_core(&keep(), false, 3, &lib(&r, n), &ids(&r, &["Final Fortune"]), &ids(&r, &out))) };
    // with every card in the extra turn the ten cards win; seven cards (Breach, Brain Freeze, Betrayal, the Diamond and the
    // three best rituals) are not enough mana from one land
    eprintln!("uncapped {} capped {}", w(false, 10), w(true, 10));
    assert_eq!(w(false, 10), 1.0);
    assert_eq!(w(true, 10), 0.0);
    // seven cards or fewer: the cap changes nothing
    assert_eq!(w(true, 7), w(false, 7));
}

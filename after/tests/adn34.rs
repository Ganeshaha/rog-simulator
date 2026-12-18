//! research/34_ad_nauseam: Ad Nauseam paid in life card by card (`convert --adn-life`, src/adn.rs).
use rogsim_after::rules::*;

fn s(v: &[&str]) -> Vec<String> { v.iter().map(|x| x.to_string()).collect() }
const LANDS: [&str; 5] = ["Underground Sea", "Volcanic Island", "Badlands", "Command Tower", "Exotic Orchard"];
fn setup() -> (Rules, Vec<i32>) {
    let r = Rules::new(Config::review(), &s(&["Griselbrand"]), &s(&LANDS), &[]);
    let mut mv = vec![0; r.names.len()];
    for (n, v) in [("Griselbrand", 8), ("Demonic Tutor", 2), ("Underworld Breach", 2), ("Brain Freeze", 2), ("Mnemonic Betrayal", 3)] { mv[r.id(n).unwrap() as usize] = v; }
    (r, mv)
}
fn core(fetches: i32, left: i32) -> PositionCore {
    PositionCore { left, fetches, turn: 2, land_drop: false, first_played: 1, vamp: 0, seal: 0, reanimate: false,
        bf_land: vec![], bf_tomb: vec![], wishclaw: false, chain: (0, 0) }
}
fn ids(r: &Rules, v: &[&str]) -> Vec<Id> { v.iter().map(|n| r.id(n).unwrap()).collect() }

// zero-mana-value cards are revealed until the hand wins; the owner's rule of thumb (Breach castable, Lion's Eye Diamond,
// another tutor: win) holds through the Diamond's escape loop, where wins_xc alone (one crack) says no
#[test]
fn reveals_until_the_rule_of_thumb_wins() {
    let (r, mv) = setup();
    let mut lib = ids(&r, &LANDS);
    lib.extend(ids(&r, &["Lion's Eye Diamond", "Brain Freeze", "Mnemonic Betrayal", "Griselbrand"]));
    let hand = ids(&r, &["Underworld Breach", "Demonic Tutor"]);
    let a = r.adn_core(&mv, &core(0, 2), false, &lib, &hand, &[], true);
    assert_eq!(a.win, 1.0);
    assert_eq!(a.stop, 0);
    assert_eq!(a.cards, 6, "stops on the Diamond");
    assert_eq!(a.life, 40, "every card revealed costs 0");
    assert!(a.plain < 1.0, "wins_xc alone: Breach 2 + Demonic Tutor 2 + Brain Freeze 2 > 2 + 3");
}

// the cautious rule: with Griselbrand (8) in the library, stop at life <= 9; never go below the margin
#[test]
fn cautious_stop_before_griselbrand() {
    let (r, mv) = setup();
    let lib = ids(&r, &["Underground Sea", "Griselbrand", "Volcanic Island", "Badlands"]);
    let hand: Vec<Id> = vec![];
    let a = r.adn_core(&mv, &core(31, 0), false, &lib, &hand, &[], true);   // 40 - 31 = 9 life
    assert_eq!((a.stop, a.cards, a.life), (1, 0, 9));
    let b = r.adn_core(&mv, &core(30, 0), false, &lib, &hand, &[], true);   // 10 life: Griselbrand can be risked (10 - 8 = 2)
    assert_eq!(b.cards, 4, "then only zero-cost cards are left");
    assert_eq!((b.stop, b.life), (2, 2));
    assert!(b.life >= 1);
}

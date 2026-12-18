//! research/28_field: Flare of Duplication as protection for the attempt (owner's rulings, 2026-12-18).
use rogsim::sim::*;

fn pool(c: i32, r: i32) -> Pool { let mut p = [0; 8]; p[0] = c; p[4] = r; p }

#[test]
fn flare_free_needs_a_red_creature_and_a_line_that_does_not_need_it() {
    let mut memo = PayMemo::default();
    let rog = [ROG as u16];
    let none = [pool(0, 0)];
    // free: Rograkh on the battlefield, the attempt does not need him (Necropotence, reanimation, Breach)
    assert_eq!(backup_mask(&mut memo, &[FLARE], &rog, -1, -1, &none, true, false, 2), P_FLARE);
    // a polymorph aimed at Rograkh: hard cast only, and no mana is left
    assert_eq!(backup_mask(&mut memo, &[FLARE], &rog, -1, -1, &none, true, false, 1), 0);
    // {1}{R}{R} left: hard cast
    assert_eq!(backup_mask(&mut memo, &[FLARE], &rog, -1, -1, &[pool(1, 2)], true, false, 1), P_FLARE_HARD);
    assert_eq!(backup_mask(&mut memo, &[FLARE], &rog, -1, -1, &[pool(2, 1)], true, false, 1), 0);
    // no creature to sacrifice: hard cast or nothing
    assert_eq!(backup_mask(&mut memo, &[FLARE], &[], -1, -1, &none, true, false, 2), 0);
    assert_eq!(backup_mask(&mut memo, &[FLARE], &[], -1, -1, &[pool(1, 2)], true, false, 2), P_FLARE_HARD);
    // a Treasure pays a red
    assert_eq!(backup_mask(&mut memo, &[FLARE], &[TREASURE as u16], -1, -1, &[pool(1, 1)], true, false, 1), P_FLARE_HARD);
    // Vexing Bauble in play counters a spell cast for no mana
    assert_eq!(backup_mask(&mut memo, &[FLARE], &[ROG as u16, BAUBLE as u16], -1, -1, &none, true, false, 2), P_BAUBLE);
    // --flareProt false: the ritual copy of research/16 only
    assert_eq!(backup_mask(&mut memo, &[FLARE], &rog, -1, -1, &[pool(1, 2)], true, false, 0), 0);
    // with the other pieces, as before
    let m = backup_mask(&mut memo, &[FLARE, PACTNEG], &rog, -1, -1, &none, true, false, 2);
    assert_eq!(m, P_FLARE | P_PACT);
    // Silas is no red creature
    assert_eq!(backup_mask(&mut memo, &[FLARE], &[SILAS as u16], -1, -1, &none, true, false, 2), 0);
}

#[test]
fn flare_is_a_strong_counter_in_the_tables() {
    assert_eq!(prot_cell(P_FLARE), 1);
    assert_eq!(prot_cell(P_FLARE_HARD), 1);
    assert_eq!(prot_cell(P_FOW | P_FLARE), 2);
    assert_eq!(bk_level(P_FLARE), 2);
    assert_eq!(bk_level(P_FLARE_HARD), 1);
    assert_eq!(prot_names(P_FOW | P_FLARE), vec!["Force of Will", PROT_NAMES_X[0]]);
    assert_eq!(pb(FLARE), P_FLARE | P_FLARE_HARD);
    assert_eq!(pb(FOW), P_FOW);
}

#[test]
fn flare_mode_follows_the_switch() {
    assert_eq!(flare_mode(true, true), 2);
    assert_eq!(flare_mode(true, false), 1);
    assert_eq!(flare_mode(false, true), 0);
    let mut c = Cfg::default();
    assert!(c.flare_prot);
    assert!(c.set("flareProt", "false"));
    assert!(!c.flare_prot);
}

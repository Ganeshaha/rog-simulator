//! research/38_probe: Gitaxian Probe draws the card a top-deck tutor (Vampiric, Mystical, Imperial Seal, Scheming Symmetry,
//! Lim-Dûl's Vault, Personal Tutor) put on top, in the same main phase.
use rogsim::sim::*;

fn tpa() -> Deck { load_deck(&repo_root().join("research/28_field/lists/TPa.txt"), &load_cards()).unwrap().for_cfg(&Cfg::default()) }
fn ctx() -> Ctx {
    let d = tpa();
    let mut ctx = make_ctx(&d, &Cfg::default());
    for &k in &d.cards { ctx.lib[k as usize] += 1; }
    ctx
}
fn pos(hand: &[u8]) -> St {
    let mut s = mk_state(hand);
    s.t = 2; s.ph = 1; s.rog_n = 1; s.land = 1;
    s.bf.push(ROG as u16 | TAP);
    s
}
fn probes(acts: &[Act]) -> Vec<Act> { acts.iter().filter(|a| a.t == AT::Cast && a.k == PROBE as i32).copied().collect() }

#[test]
fn probe_draws_the_tutored_card_now() {
    let mut ctx = ctx();
    let mut s = pos(&[PROBE]);
    s.top = W_ANY as i32;
    let p = probes(&expand(&s, &mut ctx, 2));
    assert_eq!(p.len(), 1);
    let a = p[0];
    assert_eq!(a.s.top, -1, "the top card is drawn");
    assert!(a.s.hand.contains(&W_ANY) && !a.s.hand.contains(&PROBE));
    assert_eq!(a.s.pool.iter().sum::<i32>(), 0, "paid with life");
    assert!(!a.lib, "the card is already known: nothing to concretize");
}

#[test]
fn no_tutored_card_no_probe_play() {
    let mut ctx = ctx();
    let s = pos(&[PROBE]);
    assert!(probes(&expand(&s, &mut ctx, 2)).is_empty(), "with an unknown top card Probe stays a blank to the planner");
}

/// research/38: Lim-Dûl's Vault is an instant: cast in the upkeep (before the draw) with one blue and one black source
#[test]
fn vault_is_cast_in_the_upkeep_with_two_sources() {
    let mut ctx = ctx();
    let mut s = mk_state(&[LDVAULT]);
    s.t = 2; s.ph = 0; s.land = 0;
    s.bf.push(DUAL_UB as u16);
    let acts = expand(&s, &mut ctx, 2);
    assert!(!acts.iter().any(|a| a.k == LDVAULT as i32), "one land cannot pay {{U}}{{B}}");
    s.bf.push(DUAL_UR as u16);
    let acts = expand(&s, &mut ctx, 2);
    let v: Vec<&Act> = acts.iter().filter(|a| a.t == AT::Tutor && a.k == LDVAULT as i32).collect();
    assert_eq!(v.len(), 1, "Volcanic Island for blue, Underground Sea for black");
    let a = v[0];
    assert!(a.up && a.lib && a.s.top == W_ANY as i32 && !a.s.hand.contains(&LDVAULT));
    assert!(a.s.bf.iter().all(|&c| c & TAP != 0), "both lands tapped");
}

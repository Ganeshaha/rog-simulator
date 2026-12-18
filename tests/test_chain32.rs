//! research/32_chain_of_vapor: Chain of Vapor returns our own tapped mana rocks to hand to be cast again untapped; each copy
//! after the first costs a (tapped) land.
use rogsim::sim::*;

fn tpa() -> Deck { load_deck(&repo_root().join("research/28_field/lists/TPa.txt"), &load_cards()).unwrap().for_cfg(&Cfg::default()) }
fn ctx() -> Ctx {
    let d = tpa();
    let mut ctx = make_ctx(&d, &Cfg::default());
    for &k in &d.cards { ctx.lib[k as usize] += 1; }
    ctx
}
/// a main-phase position on turn 2: Rograkh in play (cast on turn 1), these permanents, this hand and pool
fn pos(hand: &[u8], bf: &[u16], pool: &[(usize, i32)]) -> St {
    let mut s = mk_state(hand);
    s.t = 2; s.ph = 1; s.rog_n = 1; s.land = 1;
    s.bf.push(ROG as u16 | TAP);
    for &c in bf { s.bf.push(c); }
    for &(m, n) in pool { s.pool[m] += n; }
    s
}
fn chains(acts: &[Act]) -> Vec<Act> { acts.iter().filter(|a| a.t == AT::Cast && a.k == CHAIN as i32).copied().collect() }
fn lands(s: &St) -> Vec<u8> { s.bf.iter().map(|&c| (c & 255) as u8).filter(|&k| kt(k) & T_LAND != 0).collect() }

#[test]
fn chain_of_vapor_is_a_kind() {
    assert_eq!(CHAIN, 206);
    assert_eq!(NAME2KEY.iter().find(|(n, _)| *n == "Chain of Vapor").map(|x| x.1), Some("CHAIN"));
    assert_eq!((KT[CHAIN as usize], KM[CHAIN as usize], KC[CHAIN as usize], KV[CHAIN as usize]), (T_INST, U, [0, 1, 0, 0], 1));
    assert_eq!(PB[CHAIN as usize], 0);
    assert_eq!(*WIS_ORDER.last().unwrap(), CHAIN);
    assert_eq!(*WANY_ORDER.last().unwrap(), CHAIN);
}

#[test]
fn chain_bounces_a_tapped_vault_and_the_line_recasts_it() {
    let mut ctx = ctx();
    // {U} for Chain and one colourless for the Vault: 2 mana before, 3 after
    let s = pos(&[CHAIN], &[VAULT as u16 | TAP, RAINBOW as u16 | TAP], &[(0, 1), (1, 1)]);
    let acts = expand(&s, &mut ctx, 2);
    let c = chains(&acts);
    assert_eq!(c.len(), 1, "one target, so one play (a second copy would need a second target)");
    let a = c[0];
    assert_eq!(a.x, VAULT as i32);
    assert_eq!(a.fuel, 1, "Vault nets 2, Chain costs 1");
    assert!(a.s.hand.contains(&VAULT) && find_perm(&a.s, VAULT) < 0);
    assert_eq!(lands(&a.s), vec![RAINBOW], "no copy: no land sacrificed");
    assert_eq!(a.s.pool.iter().sum::<i32>(), 1);
    // recast the Vault (1), then tap it (3)
    let acts = expand(&a.s, &mut ctx, 2);
    let cast = acts.iter().find(|x| x.t == AT::Cast && x.k == VAULT as i32).expect("the Vault is cast again");
    assert_eq!(cast.s.pool.iter().sum::<i32>(), 0);
    let acts = expand(&cast.s, &mut ctx, 2);
    let tap = acts.iter().find(|x| x.t == AT::Mana && x.k == VAULT as i32).expect("and tapped");
    assert_eq!(tap.s.pool.iter().sum::<i32>(), 3, "+2 over the 1 left after Chain, +1 over the 2 we started with");
}

#[test]
fn a_second_copy_costs_the_least_valuable_tapped_land() {
    let mut ctx = ctx();
    let s = pos(&[CHAIN], &[VAULT as u16 | TAP, SOLRING as u16 | TAP, RAINBOW as u16 | TAP, DUAL_UB as u16 | TAP], &[(1, 1)]);
    let c = chains(&expand(&s, &mut ctx, 2));
    assert_eq!(c.len(), 2);
    let one = c.iter().find(|a| a.fuel == 1).unwrap();
    assert!(one.s.hand.contains(&VAULT) && !one.s.hand.contains(&SOLRING));
    assert_eq!(lands(&one.s).len(), 2);
    let two = c.iter().find(|a| a.fuel == 2).unwrap();
    assert!(two.s.hand.contains(&VAULT) && two.s.hand.contains(&SOLRING));
    assert_eq!(lands(&two.s), vec![RAINBOW], "the dual goes, the five-colour land stays");
    // with no land to sacrifice only the first target can be taken
    let s = pos(&[CHAIN], &[VAULT as u16 | TAP, SOLRING as u16 | TAP], &[(1, 1)]);
    assert_eq!(chains(&expand(&s, &mut ctx, 2)).len(), 1);
}

#[test]
fn nothing_when_no_target_nets_mana() {
    let mut ctx = ctx();
    // a tapped Sol Ring alone nets 1, which only pays Chain back; untapped rocks, Rograkh, Defense Grid: nothing
    for bf in [vec![SOLRING as u16 | TAP], vec![VAULT as u16, MONOLITH as u16], vec![GRID as u16 | TAP, DRUM as u16 | TAP], vec![]] {
        let mut b = bf.clone(); b.push(RAINBOW as u16 | TAP);
        let s = pos(&[CHAIN], &b, &[(1, 1)]);
        assert!(chains(&expand(&s, &mut ctx, 2)).is_empty(), "{bf:?}");
    }
    // no blue mana: nothing
    let s = pos(&[CHAIN], &[VAULT as u16 | TAP], &[(4, 1)]);
    assert!(chains(&expand(&s, &mut ctx, 2)).is_empty());
    // Mox Opal without metalcraft is no target; with it (three artifacts) it is
    let s = pos(&[], &[OPAL as u16 | TAP, VAULT as u16 | TAP], &[]);
    assert_eq!(chain_yield(&s, s.bf[1], false), 0);
    let s = pos(&[], &[OPAL as u16 | TAP, VAULT as u16 | TAP, SOLRING as u16 | TAP], &[]);
    assert_eq!(chain_yield(&s, s.bf[1], false), 1);
    assert_eq!(chain_yield(&s, s.bf[1], true), 0, "Vexing Bauble counters the free recast");
}

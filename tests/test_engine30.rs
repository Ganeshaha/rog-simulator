//! research/30_engine_fixes: tutors that fetch protection (owner's ruling), Redirect Lightning and Scheming Symmetry as kinds
//! of their own, the typed result-word bits.
use rogsim::sim::*;

fn cfg(kv: &[(&str, &str)]) -> Cfg { let mut c = Cfg::default(); for (k, v) in kv { assert!(c.set(k, v), "unknown setting {k}"); } c }
fn tpa(c: &Cfg) -> Deck { load_deck(&repo_root().join("research/28_field/lists/TPa.txt"), &load_cards()).unwrap().for_cfg(c) }
fn big_stack<F: FnOnce() + Send + 'static>(f: F) { std::thread::Builder::new().stack_size(256 << 20).spawn(f).unwrap().join().unwrap(); }

fn ctx_for(c: &Cfg) -> (Deck, Ctx) {
    let d = tpa(c);
    let mut ctx = make_ctx(&d, c);
    for &k in &d.cards { ctx.lib[k as usize] += 1; }
    (d, ctx)
}

#[test]
fn split_kinds_map_back_by_default() {
    let d0 = tpa(&Cfg::default());
    assert!(!d0.cards.contains(&REDIRL) && !d0.cards.contains(&SYMM), "default: Redirect Lightning is a red blast, Scheming Symmetry Imperial Seal");
    let d1 = tpa(&cfg(&[("splitKinds", "true")]));
    assert!(d1.cards.contains(&REDIRL) && d1.cards.contains(&SYMM));
    // only those two cards change
    let diff = d0.cards.iter().zip(&d1.cards).filter(|(a, b)| a != b).count();
    assert_eq!(diff, 2);
    assert_eq!(IS_TUTOR[SYMM as usize], 1);
    assert_eq!(PB[REDIRL as usize] as Bk, P_BLAST);
}

#[test]
fn redirect_lightning_sets_its_own_bit_and_leaves_the_cell_alone() {
    let mut memo = PayMemo::default();
    let mut p = [0; 8]; p[4] = 1;
    let m = backup_mask(&mut memo, &[REDIRL], &[ROG as u16], -1, -1, &[p], true, false, 0);
    assert_eq!(m, P_BLAST | P_RL);
    assert_eq!(prot_cell(m), prot_cell(P_BLAST));
    let m = backup_mask(&mut memo, &[BLAST_R], &[ROG as u16], -1, -1, &[p], true, false, 0);
    assert_eq!(m, P_BLAST);
    // no red mana: neither
    assert_eq!(backup_mask(&mut memo, &[REDIRL], &[ROG as u16], -1, -1, &[[0; 8]], true, false, 0), 0);
    // Overmaster's bit stays off a non-spell attempt, Redirect Lightning keeps it
    let h = Hand::from_slice(&[REDIRL]);
    assert_eq!(spell_only(P_BLAST | P_RL, &h, NECRO), P_BLAST | P_RL);
    let h = Hand::from_slice(&[OVERMASTER]);
    assert_eq!(spell_only(P_BLAST, &h, NECRO), 0);
}

#[test]
fn a_spare_tutored_card_is_fetched_as_protection() {
    let c = cfg(&[("tutorProt", "true")]);
    let (_d, mut ctx) = ctx_for(&c);
    assert!(ctx.tutor_prot && ctx.prot_kinds.contains(&PACTNEG));
    let mut s = mk_state(&[POLY, W_ANY]);
    s.ph = 1; s.bf.push(ROG as u16);
    let pools = [[0; 8]];
    // Polymorph is the attempt; the tutored card is spare: Pact of Negation (free, any spell) is the first of the best
    let (bk, pv, pk) = tutor_prot_mask(&mut ctx, &s, &s.bf, POLY as i32, -1, &pools, true, false, 1, 2, 1, 0);
    assert_eq!((pv, pk), (W_ANY as i32, PACTNEG as i32));
    assert_eq!(bk, P_PACT);
    // the wildcard is the attempt itself: nothing spare
    let s2 = { let mut x = mk_state(&[W_ANY]); x.ph = 1; x.bf.push(ROG as u16); x };
    assert_eq!(tutor_prot_mask(&mut ctx, &s2, &s2.bf, W_ANY as i32, -1, &pools, true, false, 1, 2, 1, 0), (0, 0, 0));
    // Pact of Negation gone from the library: Deflecting Swat (a commander is out)
    ctx.lib[PACTNEG as usize] = 0;
    let (bk, _, pk) = tutor_prot_mask(&mut ctx, &s, &s.bf, POLY as i32, -1, &pools, true, false, 1, 2, 1, 0);
    assert_eq!((bk, pk), (P_SWAT, SWAT as i32));
    // off: the mask of before
    let (_d, mut ctx0) = ctx_for(&Cfg::default());
    assert_eq!(tutor_prot_mask(&mut ctx0, &s, &s.bf, POLY as i32, -1, &pools, true, false, 1, 2, 1, 0), (0, 0, 0));
}

#[test]
fn the_tutor_is_bound_to_the_protection() {
    let mut t = Act::new(AT::Tutor, Cls::Tut, DT as i32, mk_state(&[W_ANY]));
    t.mk = W_ANY as i32;
    let mut w = Act::win(POLY as i32, 0, P_PACT);
    w.pv = W_ANY as i32; w.pk = PACTNEG as i32;
    assert_eq!(resolve_binding(&[t, w], 0), PACTNEG as i32);
    w.pv = 0;
    assert_eq!(resolve_binding(&[t, w], 0), -1);
}

/// The planner's backup tie-break finds the line that casts Demonic Tutor for protection before a Polymorph it already holds.
#[test]
fn the_planner_spends_a_spare_tutor_on_protection() {
    big_stack(|| {
        for on in [false, true] {
            let c = cfg(&[("tutorProt", if on { "true" } else { "false" })]);
            let (_d, mut ctx) = ctx_for(&c);
            ctx.lib[POLY as usize] -= 1; ctx.lib[DT as usize] -= 1;
            ctx.want_backup = true; ctx.last_turn = 3;
            let mut s = mk_state(&[POLY, DT]);
            s.ph = 1; s.bf.push(ROG as u16); s.pool[7] = 6;
            let r = find_best(&s, &mut ctx, 3, 2).expect("a line");
            assert_eq!(r.turn, 1);
            let last = r.plan.last().unwrap();
            assert_eq!(last.k, POLY as i32);
            if on {
                assert_eq!(last.bk & P_PACT, P_PACT, "Demonic Tutor fetches Pact of Negation");
                assert!(r.plan.iter().any(|a| a.t == AT::Tutor && a.k == DT as i32));
                let i = r.plan.iter().position(|a| a.t == AT::Tutor).unwrap();
                assert_eq!(resolve_binding(&r.plan, i), PACTNEG as i32);
            } else {
                assert_eq!(last.bk, 0, "before: no protection");
            }
        }
    });
}

#[test]
fn new_settings_default_off() {
    let c = Cfg::default();
    assert!(!c.tutor_prot && !c.split_kinds && !c.word_extra);
    assert!(Cfg::KEYS.contains(&"tutorProt") && Cfg::KEYS.contains(&"splitKinds") && Cfg::KEYS.contains(&"wordExtra"));
}

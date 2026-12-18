//! research/17_audit_fixes: the engine fixes of the card audits of research/16_engine_additions, each with its switch.
//!   Serum Powder (--powderLondon), Divergent Transformations' second target (--divergentOdds), Peat Bog / Ebon Stronghold /
//!   Phyrexian Tower paying for Vampiric Tutor in the upkeep (--upkeepLands), the natural Breach's fuel (--breachFuel 3),
//!   Proteus Staff cast this turn or already in play (Rec::staff_new, for the opponents' model), --redirectStops.
use rogsim::pool::big_stack;
use rogsim::sim::*;
use rogsim::util::Rng;

fn a2() -> Vec<String> { load_deck(&repo_root().join("research/15_review/lists/A2_gamble.txt"), &load_cards()).unwrap().names }
fn b1() -> Vec<String> { load_deck(&repo_root().join("research/15_review/lists/B1.txt"), &load_cards()).unwrap().names }
fn deck(names: &[String], cfg: &Cfg) -> Deck { deck_from_names(names, &load_cards()).unwrap().for_cfg(cfg) }
fn cfg(kv: &[(&str, &str)]) -> Cfg { let mut c = Cfg::default(); for (k, v) in kv { assert!(c.set(k, v), "unknown setting {k}"); } c }
fn lib_size(ctx: &Ctx) -> i32 { ctx.lib.iter().map(|&x| x as i32).sum() }

/// CR 103.5: a mulligan draws seven and bottoms at once; 103.5b: Powder is used when declaring again. The default keeps
/// that order (the cards left in hand are exiled and as many drawn); --powderLondon true exiles all seven, draws seven and
/// bottoms from those. The library tells which: every exiled card is missing from it.
#[test]
fn serum_powder_both_ways() {
    big_stack(|| {
        let names = a2();
        for london in [false, true] {
            let c = cfg(&[("powderLondon", if london { "true" } else { "false" })]);
            let d = deck(&names, &c);
            let mut ctx = make_ctx(&d, &c);
            let (mut used, mut deep, mut same_round) = (0, 0, 0);
            for g in 0..3000u32 {
                let mut game = Game::new(&d, &c, &mut ctx, Rng::new(g.wrapping_mul(2654435761) ^ 77));
                let mut rec = Rec::default();
                let hand = game.mulligan(&mut rec);
                assert_eq!(hand.len() as i32, rec.kept);
                let lib = lib_size(game.ctx);
                assert!(rec.powder <= 1, "one Serum Powder in the list");
                if rec.powder == 0 { assert_eq!(lib, 98 - rec.kept); continue; }
                used += 1;
                if rec.kept < 7 { deep += 1; }
                if london {
                    // all seven exiled, the kept hand chosen from the next seven (its bottomed cards are in the library)
                    assert_eq!(lib, 98 - 7 - rec.kept, "game {g}: London Powder exiles seven");
                } else {
                    // the hand left after bottoming (`keep_n` cards) is exiled; when that hand is kept, keep_n = kept
                    assert!(lib >= 98 - 7 - rec.kept && lib <= 98 - rec.kept - 1, "game {g}: library {lib}, kept {}", rec.kept);
                    if lib == 98 - 2 * rec.kept { same_round += 1; }
                }
            }
            println!("powderLondon {london}: Powder used in {used} of 3000 hands, {deep} kept below seven, {same_round} kept the hand Powder drew");
            assert!(used > 100 && deep > 20);
            if !london { assert!(same_round > 100, "the hand Powder drew is often kept as it is"); }
        }
    });
}

/// An opposing creature for Divergent Transformations exists on our turn 1 / 2 / 3 with chance 30 / 70 / 90 %, never on turn
/// 1 as the starting player. Before it exists, Divergent needs two creatures of ours.
#[test]
fn divergent_second_target_odds() {
    big_stack(|| {
        let names = b1();
        let c = cfg(&[]);
        let d = deck(&names, &c);
        let mut ctx = make_ctx(&d, &c);
        let n = 40000u32;
        let (mut first, mut by) = (0u32, [0u32; 4]);
        let mut not_first = 0u32;
        for g in 0..n {
            let _game = Game::new(&d, &c, &mut ctx, Rng::new(g.wrapping_mul(2246822519) ^ 5));
            if !ctx.not_first { first += 1; assert!(ctx.opp_cre_turn >= 2, "no opposing creature on turn 1 as the starting player"); continue; }
            not_first += 1;
            for t in 1..=3 { if ctx.opp_cre_turn <= t { by[t as usize] += 1; } }
        }
        let p = |x: u32| x as f64 / not_first as f64;
        println!("starting player {first}; others: creature by T1 {:.3} T2 {:.3} T3 {:.3}", p(by[1]), p(by[2]), p(by[3]));
        assert!((p(by[1]) - 0.30).abs() < 0.015 && (p(by[2]) - 0.70).abs() < 0.015 && (p(by[3]) - 0.90).abs() < 0.01);
        // the rule itself
        let mut s = mk_state(&[]);
        ctx.not_first = true; ctx.opp_cre_turn = 3;
        s.t = 2; assert_eq!(ctx.cre_needed(DIVERGENT, &s), 2, "no opposing creature yet: two of ours");
        s.t = 3; assert_eq!(ctx.cre_needed(DIVERGENT, &s), 1);
        assert_eq!(ctx.cre_needed(POLY, &s), 1);
        // --divergentOdds false: as before, always an opposing creature except on turn 1 as the starting player
        let c0 = cfg(&[("divergentOdds", "false")]);
        let mut ctx0 = make_ctx(&d, &c0);
        for g in 0..200u32 {
            let _game = Game::new(&d, &c0, &mut ctx0, Rng::new(g));
            assert_eq!(ctx0.opp_cre_turn, if ctx0.not_first { 1 } else { 2 });
        }
    });
}

fn upkeep_case(perms: &[u16], kv: &[(&str, &str)]) -> (Ctx, St) {
    let names = a2();
    let c = cfg(kv);
    let d = deck(&names, &c);
    let mut ctx = make_ctx(&d, &c);
    for &k in &d.cards { ctx.lib[k as usize] += 1; }
    ctx.lib[VAMP as usize] -= 1;
    ctx.last_turn = 3;
    let mut s = mk_state(&[VAMP]);
    s.t = 2; s.ph = 0; s.land = 0;
    for &p in perms { s.bf.push(p); }
    (ctx, s)
}
fn vamp_acts(ctx: &mut Ctx, s: &St) -> Vec<Act> { expand(s, ctx, 3).into_iter().filter(|a| a.t == AT::Tutor && a.k == VAMP as i32 && a.up).collect() }

/// Peat Bog: one depletion counter for {B}{B} pays Vampiric Tutor's {B} in the upkeep; the second {B} is lost (CR 106.4:
/// the mana pool empties at the end of each step), so the main phase has no mana from the Bog that turn.
#[test]
fn peat_bog_pays_vampiric_in_the_upkeep() {
    big_stack(|| {
        let bog = DEPL_B as u16 | (2 << 10);
        let (mut ctx, s) = upkeep_case(&[bog], &[("upkeepLands", "false")]);
        assert!(vamp_acts(&mut ctx, &s).is_empty(), "before: Peat Bog cannot pay in the upkeep");
        let (mut ctx, s) = upkeep_case(&[bog], &[]);
        let acts = vamp_acts(&mut ctx, &s);
        assert_eq!(acts.len(), 1);
        let u = acts[0].s;
        assert_eq!(u.bf.len(), 1);
        assert_eq!(u.bf[0], DEPL_B as u16 | TAP | (1 << 10), "the Bog is tapped and has one counter left");
        assert_eq!(u.pool.iter().sum::<i32>(), 0, "nothing floats out of the upkeep");
        assert_eq!(u.top, W_ANY as i32);
        // the draw step, then the main phase: the Bog stays tapped and gives nothing
        let m = apply_draw(&u, &ctx, -1);
        assert_eq!(m.ph, 1);
        assert_eq!(m.pool.iter().sum::<i32>(), 0, "no mana from Peat Bog in the main phase");
        assert!(m.bf[0] & TAP != 0);
        let mana_from_bog = expand(&m, &mut ctx, 3).iter().any(|a| a.t == AT::Mana && a.k == DEPL_B as i32);
        assert!(!mana_from_bog, "Peat Bog has no mana ability left this turn");
        // a Bog with its last counter is sacrificed
        let (mut ctx, s) = upkeep_case(&[DEPL_B as u16 | (1 << 10)], &[]);
        let acts = vamp_acts(&mut ctx, &s);
        assert_eq!(acts.len(), 1);
        assert!(acts[0].s.bf.is_empty());
    });
}

#[test]
fn ebon_stronghold_and_tower_pay_vampiric_in_the_upkeep() {
    big_stack(|| {
        // Ebon Stronghold taps for {B}: nothing is lost, the land is tapped for the turn
        let (mut ctx, s) = upkeep_case(&[SACL_B as u16], &[("upkeepLands", "false")]);
        assert!(vamp_acts(&mut ctx, &s).is_empty());
        let (mut ctx, s) = upkeep_case(&[SACL_B as u16], &[]);
        let acts = vamp_acts(&mut ctx, &s);
        assert_eq!(acts.len(), 1);
        assert_eq!(acts[0].s.bf[0], SACL_B as u16 | TAP);
        assert_eq!(acts[0].s.pool.iter().sum::<i32>(), 0);
        // Phyrexian Tower sacrifices a creature for {B}{B}: Rograkh leaves, one {B} is lost
        let (mut ctx, s) = upkeep_case(&[TOWER as u16, ROG as u16 | TAP], &[("upkeepLands", "false")]);
        assert!(vamp_acts(&mut ctx, &s).is_empty());
        let (mut ctx, s) = upkeep_case(&[TOWER as u16, ROG as u16 | TAP], &[]);
        let acts = vamp_acts(&mut ctx, &s);
        assert_eq!(acts.len(), 1);
        let u = acts[0].s;
        assert_eq!(u.bf.len(), 1);
        assert_eq!(u.bf[0], TOWER as u16 | TAP);
        assert_eq!(u.pool.iter().sum::<i32>(), 0);
        // without a creature the Tower only makes {C}: it cannot pay
        let (mut ctx, s) = upkeep_case(&[TOWER as u16], &[]);
        assert!(vamp_acts(&mut ctx, &s).is_empty());
    });
}

/// Underworld Breach + Lion's Eye Diamond + Brain Freeze: three graveyard cards besides the two are enough (Breach is cast
/// first, so the first Brain Freeze mills us for six, more than the Diamond's escape exiles).
#[test]
fn breach_fuel_is_three() {
    assert_eq!(Cfg::default().breach_fuel, 3);
    let c = cfg(&[("breachFuel", "6")]);
    assert_eq!(c.breach_fuel, 6, "the old threshold is still a setting");
}

/// Rec::staff_new: the Staff was cast in the turn of the attempt (its spell can be countered) or was already in play (the
/// ability alone cannot be). Checked against the game logs of B1.
#[test]
fn proteus_staff_cast_this_turn_or_before() {
    big_stack(|| {
        let names = b1();
        let c = cfg(&[]);
        let d = deck(&names, &c);
        let mut ctx = make_ctx(&d, &c);
        let (mut fresh, mut old) = (0, 0);
        for g in 0..3000u32 {
            let mut game = Game::new(&d, &c, &mut ctx, Rng::new(g.wrapping_mul(2654435761) ^ 9));
            game.log = Some(Vec::new());
            game.namer = Namer::for_deck(&d);
            let r = game.run();
            if r.win != PSTAFF as i32 { assert!(!r.staff_new); continue; }
            let log = game.log.take().unwrap();
            let cast_now = log.iter().any(|l| l.contains(&format!("T{}: cast Proteus Staff", r.turn)));
            let cast_ever = log.iter().any(|l| l.contains(": cast Proteus Staff"));
            assert_eq!(r.staff_new, cast_now, "game {g}");
            if r.staff_new { fresh += 1; } else { old += 1; assert!(cast_ever || log.iter().any(|l| l.contains("Proteus Staff"))); }
        }
        println!("Proteus Staff attempts: {fresh} cast that turn, {old} already in play");
        assert!(fresh > 10 && old > 5);
    });
}

/// --redirectStops false: the four redirect spells are blanks of their colour (kept as a switch; the owner ruled that they
/// do answer a counterspell, so the default is true).
#[test]
fn redirect_switch() {
    let names = a2();
    let on = deck(&names, &cfg(&[]));
    let off = deck(&names, &cfg(&[("redirectStops", "false")]));
    for (i, n) in names.iter().enumerate() {
        if REDIRECTS.contains(&n.as_str()) {
            assert!(PB[on.cards[i] as usize] != 0, "{n} is protection by default");
            assert_eq!(off.cards[i], BLANK0 + KM[on.cards[i] as usize], "{n} is a blank of its colour");
        } else { assert_eq!(on.cards[i], off.cards[i]); }
    }
}

/// A list file can name a simulator kind as "#KIND" (as optimize's swaps do): research/17_audit_fixes replaces a card
/// by #BLANK_0, a card that does nothing, to measure what it is worth through run.exe's traces too.
#[test]
fn kind_names_in_list_files() {
    let f = std::env::temp_dir().join(format!("rogsim_kind_test_{}.txt", std::process::id()));
    std::fs::write(&f, "~~Commanders~~\n1 Rograkh, Son of Rohgahh\n~~Mainboard~~\n1 #BLANK_0\n1 Polymorph\n").unwrap();
    let d = load_deck(&f, &load_cards());
    std::fs::remove_file(&f).ok();
    let d = d.unwrap();
    assert_eq!(d.cards, vec![kid("BLANK_0").unwrap(), kid("POLY").unwrap()]);
    assert_eq!(d.names[0], "#BLANK_0");
    let f2 = std::env::temp_dir().join(format!("rogsim_kind_test2_{}.txt", std::process::id()));
    std::fs::write(&f2, "1 #NO_SUCH_KIND\n").unwrap();
    let e = load_deck(&f2, &load_cards());
    std::fs::remove_file(&f2).ok();
    assert!(e.is_err());
}

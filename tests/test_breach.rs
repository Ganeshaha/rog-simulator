//! The natural Underworld Breach win (--breachWin), Demonic Consultation held for lines that do not need Griselbrand
//! (--consultSafe), and Flare of Duplication on a ritual with Rograkh. The hands are checked by hand; the list is the
//! recommended list of research/15_review (which holds the Breach package: Underworld Breach, Lion's Eye Diamond, Brain
//! Freeze, Mnemonic Betrayal, Praetor's Grasp).
//! (`cargo test --release --test test_breach -- --nocapture` prints the lines the planner finds.)
use rogsim::pool::big_stack;
use rogsim::sim::*;

struct Case { deck: Deck, cfg: Cfg, ctx: Ctx, s0: St }

fn list(swap: &[(&str, &str)]) -> Vec<String> {
    let db = load_cards();
    let names = load_deck(&repo_root().join("research").join("15_review").join("recommended.txt"), &db).unwrap().names;
    names.iter().map(|n| swap.iter().find(|(a, _)| a == n).map_or(n.clone(), |(_, b)| b.to_string())).collect()
}
fn deck_a() -> Vec<String> { load_deck(&repo_root().join("decks").join("rogsi_classic.txt"), &load_cards()).unwrap().names }

fn setup(names: &[String], hand: &[&str], cfg_kv: &[(&str, &str)], not_first: bool) -> Case {
    let db = load_cards();
    let mut cfg = Cfg::default();
    for (k, v) in cfg_kv { assert!(cfg.set(k, v), "unknown setting {k}"); }
    let deck = deck_from_names(names, &db).unwrap().for_cfg(&cfg);
    let mut ctx = make_ctx(&deck, &cfg);
    for &k in &deck.cards { ctx.lib[k as usize] += 1; }
    let h: Vec<u8> = hand.iter().map(|n| {
        let i = deck.names.iter().position(|x| x == n).unwrap_or_else(|| panic!("{n} not in the list"));
        ctx.lib[deck.cards[i] as usize] -= 1;
        deck.cards[i]
    }).collect();
    ctx.not_first = not_first;
    ctx.gamble_min = cfg.gamble_min; ctx.last_turn = 99;
    Case { deck, cfg, ctx, s0: mk_state(&h) }
}
fn best(c: &mut Case) -> Option<Line> { find_best(&c.s0, &mut c.ctx, c.cfg.max_turn, c.cfg.keep_turn) }
fn show(label: &str, c: &Case, r: &Option<Line>) {
    println!("{label}: {}", match r { Some(r) => format!("T{} risk {}", r.turn, r.risk), None => "no line".into() });
    if let Some(r) = r {
        let nm = Namer::for_deck(&c.deck);
        let mut cur = c.s0;
        for a in &r.plan { println!("    {}   [graveyard {} hand {} unknown {}]", describe(a, &cur, &nm), a.s.gyn, a.s.hand.len(), a.s.unk); if a.t != AT::Win { cur = a.s; } }
    }
}
fn is_breach(r: &Line) -> bool { let a = r.last(); a.k == BREACH as i32 || (a.k == BESEECH as i32 && a.x == BREACH as i32) }
fn run(f: impl FnOnce() + Send + 'static) { big_stack(f); }

/// T1 (a multiplayer game: the first turn has a draw too): Lion's Eye Diamond, fetch land (1 in the graveyard), Lotus
/// Petal (2) for Mystical Tutor (3), Brain Freeze on top; T2 draw it, fetch land (4), cast Underworld Breach with the two
/// lands. Cracking the Diamond discards Force of Will and the card drawn on turn 1: 4 + 2 = 6 graveyard cards besides the
/// Diamond and Brain Freeze.
const T2_HAND: [&str; 7] = ["Mystical Tutor", "Underworld Breach", "Lion's Eye Diamond", "Scalding Tarn", "Bloodstained Mire", "Lotus Petal", "Force of Will"];
/// The same without Force of Will: five.
const T2_SHORT: [&str; 6] = ["Mystical Tutor", "Underworld Breach", "Lion's Eye Diamond", "Scalding Tarn", "Bloodstained Mire", "Lotus Petal"];

#[test]
fn natural_breach_t2_via_mystical() {
    run(|| {
        let mut c = setup(&list(&[]), &T2_HAND, &[], true);
        let r = best(&mut c);
        show("natural Breach on turn 2 via Mystical Tutor", &c, &r);
        let r = r.expect("a line");
        assert_eq!(r.turn, 2);
        assert!(is_breach(&r), "the attempt is the natural Breach win");
        assert!(!r.necro);
        let a = r.last();
        assert!(a.fuel >= c.cfg.breach_fuel && c.cfg.breach_fuel == 3, "fuel {}", a.fuel);
        assert_eq!(a.via2, W_IS as i32, "Brain Freeze is the card Mystical Tutor put on top");
        assert!(r.plan.iter().any(|x| x.t == AT::Tutor && x.k == MYSTICAL as i32));
        // the old threshold (--breachFuel 6) still finds it, with six cards of fuel
        let mut c = setup(&list(&[]), &T2_HAND, &[("breachFuel", "6")], true);
        let r = best(&mut c).expect("a line");
        assert!(r.turn == 2 && is_breach(&r) && r.last().fuel >= 6, "fuel {}", r.last().fuel);
    });
}

#[test]
fn natural_breach_short_of_fuel() {
    run(|| {
        // a card fewer in hand: five graveyard cards, one short of the old threshold (--breachFuel 6)
        let mut c = setup(&list(&[]), &T2_SHORT, &[("breachFuel", "6")], true);
        let r = best(&mut c);
        show("the same hand without Force of Will (five cards of fuel), --breachFuel 6", &c, &r);
        assert!(!r.as_ref().is_some_and(|r| r.turn <= 2 && is_breach(r)), "no natural Breach by turn 2 with five cards of fuel");
        // ...and with the threshold lowered to five it is one: the count is exactly the one above
        let mut c = setup(&list(&[]), &T2_SHORT, &[("breachFuel", "5")], true);
        let r = best(&mut c);
        show("that hand with --breachFuel 5", &c, &r);
        let r = r.expect("a line");
        assert!(r.turn == 2 && is_breach(&r));
        // no finisher left (both exiled, as Consultation or Pact would): no natural Breach
        let mut c = setup(&list(&[]), &T2_HAND, &[("breachFuel", "6")], true);
        c.ctx.lib[BETRAYAL as usize] = 0; c.ctx.lib[GRASP as usize] = 0;
        let r = best(&mut c);
        show("the full hand with Mnemonic Betrayal and Praetor's Grasp exiled", &c, &r);
        assert!(!r.as_ref().is_some_and(is_breach));
    });
}

#[test]
fn natural_breach_off_is_the_old_engine() {
    run(|| {
        let mut c = setup(&list(&[]), &T2_HAND, &[("breachWin", "false")], true);
        assert!(!c.deck.cards.iter().any(|&k| k == BREACH || k == BFREEZE || k == BETRAYAL || k == GRASP), "the four cards are blanks again");
        let r = best(&mut c);
        show("--breachWin false", &c, &r);
        assert!(!r.as_ref().is_some_and(is_breach));
    });
}

#[test]
fn consultation_not_cast_for_a_polymorph() {
    run(|| {
        // Demonic Consultation as a tutor for Polymorph on turn 2 (Mana Vault, two lands): the old behaviour
        let hand = ["Demonic Consultation", "Underground Sea", "Volcanic Island", "Mana Vault", "Lotus Petal"];
        let mut c = setup(&list(&[]), &hand, &[("consultSafe", "false")], false);
        let r = best(&mut c);
        show("--consultSafe false", &c, &r);
        let r = r.expect("a line");
        let i = r.plan.iter().position(|a| a.t == AT::Tutor && a.k == CONSULT as i32).expect("Consultation is the tutor");
        assert_eq!(c.ctx.need_cre[resolve_binding(&r.plan, i) as usize], 1, "it names a polymorph");
        // with the flag on, Consultation only names Necropotence or a piece of the Breach line
        let mut c = setup(&list(&[]), &hand, &[], false);
        let r = best(&mut c);
        show("--consultSafe true", &c, &r);
        if let Some(r) = &r {
            for (i, a) in r.plan.iter().enumerate() {
                if a.t == AT::Tutor && a.k == CONSULT as i32 {
                    let x = resolve_binding(&r.plan, i) as u8;
                    assert!(x == NECRO || breach_piece(x), "Consultation named kind {}", KN[x as usize]);
                }
            }
            assert!(c.ctx.need_cre[r.last().k as usize] == 0 || !r.plan.iter().any(|a| a.k == CONSULT as i32));
        }
        // Consultation for Necropotence is still cast
        let hand = ["Demonic Consultation", "Underground Sea", "Badlands", "Lotus Petal", "Mana Vault", "Dark Ritual"];
        let mut c = setup(&list(&[]), &hand, &[], false);
        let r = best(&mut c);
        show("--consultSafe true, a Necropotence hand", &c, &r);
        let r = r.expect("a line");
        assert!(r.necro && r.plan.iter().any(|a| a.t == AT::Tutor && a.k == CONSULT as i32), "Consultation names Necropotence");
    });
}

#[test]
fn flare_doubles_desperate_ritual() {
    run(|| {
        // Lotus Petal + Badlands cast Desperate Ritual (RRR); Flare of Duplication, free by sacrificing Rograkh, copies it
        // (RRR more); Rograkh is cast again for {2} (commander tax) and Divergent Transformations ({3}{R} with three
        // opponents) exiles him and an opponent's creature. Without Flare it is three mana short of that.
        let names = list(&[("Serum Powder", "Flare of Duplication")]);
        let hand = ["Badlands", "Lotus Petal", "Desperate Ritual", "Flare of Duplication", "Divergent Transformations"];
        let mut c = setup(&names, &hand, &[], true);
        let r = best(&mut c);
        show("Flare + Desperate Ritual, Rograkh again for {2}, Divergent Transformations", &c, &r);
        let r = r.expect("a line");
        assert_eq!(r.turn, 1);
        assert_eq!(r.last().k, DIVERGENT as i32);
        let fi = r.plan.iter().position(|a| a.flare && a.k == RIT3R as i32).expect("Flare copies Desperate Ritual");
        // the recast: Rograkh's second cast, paid with two of the floating mana
        let mut prev = c.s0;
        let mut recast = false;
        for (i, a) in r.plan.iter().enumerate() {
            if a.t == AT::Cast && a.k == ROG as i32 && prev.rog_n == 1 {
                assert!(i > fi);
                assert_eq!(prev.pool.iter().sum::<i32>() - a.s.pool.iter().sum::<i32>(), 2, "Rograkh costs {{2}} more");
                recast = true;
            }
            if a.t != AT::Win { prev = a.s; }
        }
        assert!(recast, "Rograkh is cast again before the polymorph");
        let mut c = setup(&list(&[("Serum Powder", "Flare of Duplication")]), &["Badlands", "Lotus Petal", "Desperate Ritual", "Force of Will", "Divergent Transformations"], &[], true);
        let r = best(&mut c);
        show("the same without Flare", &c, &r);
        assert!(r.map_or(true, |r| r.turn > 1));
    });
}

#[test]
fn flare_not_with_culling_the_weak() {
    run(|| {
        // Culling the Weak sacrifices Rograkh; Flare would need another red creature, so BBBB is all there is: no Ad Nauseam on turn 1
        let mut c = setup(&deck_a(), &["Underground Sea", "Culling the Weak", "Flare of Duplication", "Ad Nauseam"], &[], false);
        let r = best(&mut c);
        show("Culling the Weak and Flare need two creatures", &c, &r);
        assert!(r.map_or(true, |r| r.turn > 1));
        // Necropotence after Flare needs no Rograkh: Dark Ritual + copy, then Necropotence without recasting him
        let mut c = setup(&deck_a(), &["Underground Sea", "Dark Ritual", "Flare of Duplication", "Necropotence"], &[], false);
        let r = best(&mut c);
        show("Flare + Dark Ritual into Necropotence", &c, &r);
        assert_eq!(r.expect("a line").turn, 1);
    });
}

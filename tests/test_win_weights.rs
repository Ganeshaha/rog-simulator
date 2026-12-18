// research/25_win_weights: the value table V of an attempt and the mulligans that use it.
use rogsim::pool::big_stack;
use rogsim::sim::*;

const WW: &str = "research/25_win_weights/ww_3farm_removal.json";
fn ww() -> WinWeights { WinWeights::load(&repo_root().join(WW).to_string_lossy()).expect("the generated table loads") }

#[test]
fn table_loads_and_more_protection_is_never_worse() {
    let w = ww();
    assert!(w.late > 0.0 && w.late < 0.2);
    for t in 1..=3 { assert!(w.gris[t] > 0.8 && w.gris[t] < 0.95, "G_{t} {}", w.gris[t]); assert!(w.necro[t] > 0.3 && w.necro[t] < 0.6); }
    // every protection component, added alone, never lowers V (every class, turn, uncounterable or not)
    let adds: [(usize, usize); 6] = [(1, 3), (4, 8), (16, 16), (32, 32), (64, 64), (128, 128)]; // (step, mask): strong +1, cheap +1, Misstep, Daze, Bauble, Grid
    let mut checked = 0;
    for unc in [false, true] { for cls in 0..13u32 { for turn in 1..=3 { for c in 0..256usize {
        if c & 3 > 3 || (c >> 2) & 3 > 2 { continue; }
        for &(step, mask) in &adds {
            let c2 = if step == 1 { if c & 3 == 3 { continue } c + 1 } else if step == 4 { if (c >> 2) & 3 == 2 { continue } c + 4 } else { if c & mask != 0 { continue } c | mask };
            let (a, b) = (w.resolve(unc, cls, turn, c), w.resolve(unc, cls, turn, c2));
            assert!(b >= a - 1e-9, "unc {unc} class {cls} turn {turn}: cell {c} -> {c2} lowers P(resolve) {a} -> {b}");
            checked += 1;
        }
    } } } }
    assert!(checked > 10000);
}

#[test]
fn turn_and_protection_order() {
    let w = ww();
    for (cls, name) in [(2u32, "Polymorph"), (3, "Transmogrify"), (12, "Animate Dead"), (1, "Necropotence")] {
        let v = |t: i32, bk: Bk| w.value(cls, false, t, bk);
        // the tables say: earlier is better at equal protection ...
        assert!(v(1, 0) > v(2, 0) && v(2, 0) > v(3, 0), "{name}: earlier is better");
        // ... and turn 2 with a free counterspell (or two) beats turn 1 with nothing
        assert!(v(2, P_FOW | P_PACT) > v(1, 0), "{name}: turn 2 with two free counters > turn 1 unprotected");
        if cls != 1 { assert!(v(2, P_FOW) > v(1, 0), "{name}: turn 2 with Force of Will > turn 1 unprotected"); }
        // an uncounterable attempt (Boseiju, Mistrise Village) is never worse than the same attempt counterable; it is not always
        // better than Force of Will, which can also counter the removal on Rograkh
        assert!(v(2, P_UNC) >= v(2, 0) - 1e-9 && v(2, P_UNC | P_FOW) >= v(2, P_FOW) - 1e-9, "{name}: uncounterable");
    }
    // V = r x after + (1 - r) x late, with r from the table
    let r = w.resolve(false, 2, 2, prot_cell(P_FOW));
    assert!((w.value(2, false, 2, P_FOW) - (r * w.gris[2] + (1.0 - r) * w.late)).abs() < 1e-12);
    assert_eq!(prot_cell(P_FOW | P_PACT | P_FIERCE | P_SWAT), 3, "free counters cap at three");
    assert_eq!(prot_cell(P_CTRU | P_BLAST | P_MISSTEP | P_DAZE | P_GRID), 2 << 2 | 16 | 32 | 128);
    assert_eq!(attempt_class_of(NECRO as i32, true, false, false), 9);
    assert_eq!(attempt_class_of(PSTAFF as i32, false, true, false), 10);
}

fn nf() -> (Deck, Cfg) {
    let db = load_cards();
    let mut cfg = Cfg::default();
    assert!(cfg.set("powderLondon", "true"));
    assert!(cfg.set("winWeights", WW));
    let names = load_deck(&repo_root().join("research/21_exploration/lists/NF.txt"), &db).unwrap().names;
    (deck_from_names(&names, &db).unwrap().for_cfg(&cfg), cfg)
}
fn cards(deck: &Deck, names: &[&str]) -> Vec<u8> {
    names.iter().map(|n| deck.cards[deck.names.iter().position(|x| x == n).unwrap_or_else(|| panic!("{n} not in NF"))]).collect()
}
/// a game whose library is the deck less these cards
fn with_hand<R>(deck: &Deck, cfg: &Cfg, hand: &[u8], f: impl FnOnce(&mut Game) -> R) -> R {
    let mut ctx = make_ctx(deck, cfg);
    let mut g = Game::new(deck, cfg, &mut ctx, rogsim::util::Rng::new(7));
    for &k in hand { g.take(k); }
    f(&mut g)
}

#[test]
fn switch_off_is_the_old_rule() {
    let mut c = Cfg::default();
    assert!(c.win_weights.is_none(), "off by default");
    assert!(c.set("winWeights", WW) && c.win_weights.is_some());
    assert!(c.set("winWeights", "false") && c.win_weights.is_none());
}

#[test]
fn stopping_rule() {
    big_stack(|| {
        let (deck, cfg) = nf();
        // a turn-1 Necropotence with nothing behind it
        let hand = cards(&deck, &["Underground Sea", "Dark Ritual", "Necropotence", "Exotic Orchard", "Crystal Vein", "Thran Quarry", "Rain of Filth"]);
        let v = with_hand(&deck, &cfg, &hand, |g| g.keep_v(&hand, 7)).expect("a sure line").1;
        assert!(v > 0.2 && v < 0.5, "V {v}");
        let at = |mv: Vec<f64>, mulls: i32| { let mut c = cfg.clone(); c.mull_values = mv; with_hand(&deck, &c, &hand, |g| g.keep_decision(&hand, mulls)) };
        assert!(at(vec![0.6; 6], 0).is_none(), "mulliganing again is worth more: mulligan");
        assert!(at(vec![0.1; 6], 0).is_some(), "the hand is worth more than mulliganing: keep (stop early)");
        assert!(at(vec![1.0, 1.0, 1.0, 1.0, 1.0, 1.0], 5).is_some(), "at the floor the hand is kept whatever the thresholds");
        let mut kv = vec![0.0; 6]; kv[1] = v - 1e-9;
        assert!(at(kv, 0).is_some(), "keep when V >= the value of mulliganing (ties keep)");
        // the simulated thresholds: deterministic, and mulliganing deeper is never worth more
        let m = mull_values_for(&deck, &Cfg { mull_hands: 600, ..cfg.clone() });
        assert_eq!(m.len(), 6);
        for l in 0..5 { assert!(m[l] >= m[l + 1] - 1e-12, "M[{l}] {} < M[{}] {}", m[l], l + 1, m[l + 1]); }
        let m2 = mull_values_for(&deck, &Cfg { mull_hands: 600, mull_values: vec![], ..cfg.clone() });
        assert_eq!(m, m2);
    });
}

#[test]
fn griselbrand_rule_kept() {
    big_stack(|| {
        let (deck, mut cfg) = nf();
        cfg.mull_values = vec![0.0; 6];
        // Griselbrand with a polymorph but no Necropotence: no keep at seven (his polymorph would find nothing) ...
        let hand = cards(&deck, &["Volcanic Island", "Badlands", "Sol Ring", "Mana Vault", "Polymorph", "Griselbrand", "Pact of Negation"]);
        assert!(with_hand(&deck, &cfg, &hand, |g| g.keep_decision(&hand, 0)).is_none(), "Griselbrand in a seven without Necropotence: mulligan");
        // ... and at six (the second real mulligan on) he can go to the bottom
        let k = with_hand(&deck, &cfg, &hand, |g| g.keep_decision(&hand, 2)).expect("keep six without Griselbrand");
        assert!(!k.contains(&GRISEL) && k.len() == 6);
        // with Necropotence castable instead, the seven is a keep
        let hand = cards(&deck, &["Underground Sea", "Dark Ritual", "Necropotence", "Griselbrand", "Exotic Orchard", "Crystal Vein", "Thran Quarry"]);
        assert!(with_hand(&deck, &cfg, &hand, |g| g.keep_decision(&hand, 0)).is_some());
    });
}

#[test]
fn bottoming_keeps_protection() {
    big_stack(|| {
        let (deck, cfg) = nf();
        // five of seven: the turn-1 Necropotence line needs three cards; of the rest, V keeps Pact of Negation over a land
        let hand = cards(&deck, &["Underground Sea", "Dark Ritual", "Necropotence", "Pact of Negation", "Exotic Orchard", "Crystal Vein", "Thran Quarry"]);
        let (k, v) = with_hand(&deck, &cfg, &hand, |g| g.keep_v(&hand, 5)).expect("a keep");
        assert!(k.contains(&PACTNEG), "Pact kept: {:?}", k);
        let wo = cards(&deck, &["Underground Sea", "Dark Ritual", "Necropotence", "Exotic Orchard", "Crystal Vein"]);
        let v_wo = with_hand(&deck, &cfg, &hand, |g| g.keep_v(&wo, 5)).unwrap().1;
        assert!(v > v_wo + 0.05, "Pact is worth keeping: {v} vs {v_wo}");
    });
}

// research/26_verify_mull: the race discount in the value table, and the Divergent-blind mulligan (--mullDivBlind).
use rogsim::pool::big_stack;
use rogsim::sim::*;

const WW: &str = "research/25_win_weights/ww_3farm_removal.json";
const WW_RB: &str = "research/26_verify_mull/ww_rb_3farm_removal.json";

#[test]
fn race_discount_in_the_value_table() {
    let path = |p: &str| repo_root().join(p).to_string_lossy().to_string();
    let w0 = WinWeights::load(&path(WW)).unwrap();
    assert_eq!(w0.before, [0.0; 4], "a table without \"before\" is unchanged");
    // the same table with a race row: V on turn t is (1 - before[t]) of V without it; after turn 3 late is unchanged
    let mut v: serde_json::Value = serde_json::from_slice(&std::fs::read(path(WW)).unwrap()).unwrap();
    v["before"] = serde_json::json!([0.0, 0.0, 0.02, 0.10]);
    let tmp = std::env::temp_dir().join(format!("ww_rb_test_{}.json", std::process::id()));
    std::fs::write(&tmp, serde_json::to_string(&v).unwrap()).unwrap();
    let w1 = WinWeights::load(&tmp.to_string_lossy()).unwrap();
    let _ = std::fs::remove_file(&tmp);
    for cls in [1u32, 2, 3, 7, 12] { for bk in [0 as Bk, P_FOW, P_CTRU | P_DAZE] {
        assert!((w1.value(cls, false, 1, bk) - w0.value(cls, false, 1, bk)).abs() < 1e-12);
        assert!((w1.value(cls, false, 2, bk) - 0.98 * w0.value(cls, false, 2, bk)).abs() < 1e-12);
        assert!((w1.value(cls, false, 3, bk) - 0.90 * w0.value(cls, false, 3, bk)).abs() < 1e-12);
    } }
    assert_eq!(w1.value(2, false, 4, 0), w1.late);
    // the generated table (rogsim-after rate --race-before, central): before = 0 / race1 / 1 - (1 - race1)(1 - race2)
    let wr = WinWeights::load(&path(WW_RB)).unwrap();
    assert_eq!(wr.before[1], 0.0);
    assert!((wr.before[2] - 0.01431).abs() < 1e-6, "{}", wr.before[2]);
    assert!((wr.before[3] - (1.0 - (1.0 - 0.01431) * (1.0 - 0.05095))).abs() < 1e-6, "{}", wr.before[3]);
}

fn nf(blind: bool) -> (Deck, Cfg) {
    let db = load_cards();
    let mut cfg = Cfg::default();
    assert!(cfg.set("powderLondon", "true"));
    assert!(cfg.set("winWeights", WW));
    assert!(cfg.set("mullDivBlind", if blind { "true" } else { "false" }));
    let names = load_deck(&repo_root().join("research/21_exploration/lists/NF.txt"), &db).unwrap().names;
    (deck_from_names(&names, &db).unwrap().for_cfg(&cfg), cfg)
}
fn cards(deck: &Deck, names: &[&str]) -> Vec<u8> {
    names.iter().map(|n| deck.cards[deck.names.iter().position(|x| x == n).unwrap_or_else(|| panic!("{n} not in NF"))]).collect()
}

#[test]
fn divergent_blind_is_the_expectation() {
    big_stack(|| {
        let hand_names = ["Badlands", "Sol Ring", "Rite of Flame", "Divergent Transformations", "Pyretic Ritual", "Crystal Vein", "Defense Grid"];
        let (deck, cfg) = nf(false);
        let (_, cfg_b) = nf(true);
        let hand = cards(&deck, &hand_names);
        for seed in [7u32, 8] { // one game where we start, one where we do not (whichever the seeds give)
            // V of the seven with the planner told each turn of the first opposing creature
            let mut ctx = make_ctx(&deck, &cfg);
            let mut g = Game::new(&deck, &cfg, &mut ctx, rogsim::util::Rng::new(seed));
            for &k in &hand { g.take(k); }
            let nf_ = g.ctx.not_first;
            let late = cfg.win_weights.as_ref().unwrap().late;
            let mut by_t = Vec::new();
            for t in [1, 2, 3, 99] { g.ctx.opp_cre_turn = t; by_t.push(g.keep_v(&hand, 7).map_or(late, |x| x.1)); }
            let p = if nf_ { [0.3, 0.4, 0.2, 0.1] } else { [0.0, 0.7, 0.2, 0.1] };
            let want: f64 = p.iter().zip(&by_t).map(|(p, v)| p * v).sum();
            // blind: the same whatever the game drew, and the expectation
            let mut ctx2 = make_ctx(&deck, &cfg_b);
            let mut g2 = Game::new(&deck, &cfg_b, &mut ctx2, rogsim::util::Rng::new(seed));
            for &k in &hand { g2.take(k); }
            assert_eq!(g2.ctx.not_first, nf_);
            let mut seen = Vec::new();
            for t in [1, 2, 3, 99] { g2.ctx.opp_cre_turn = t; seen.push(g2.keep_v(&hand, 7).expect("a line in some case").1); assert_eq!(g2.ctx.opp_cre_turn, t, "restored"); }
            for v in &seen { assert!((v - want).abs() < 1e-9, "blind V {v} != expectation {want} (by turn {by_t:?})"); }
            // the hand really depends on it (else the test shows nothing): no opposing creature is worse than one on turn 1-2
            assert!(by_t[3] < by_t[1] - 1e-6, "Divergent's V should depend on the opposing creature: {by_t:?}");
        }
        // a hand without Divergent is untouched by the switch
        let hand = cards(&deck, &["Underground Sea", "Dark Ritual", "Necropotence", "Exotic Orchard", "Crystal Vein", "Thran Quarry", "Rain of Filth"]);
        let v = |c: &Cfg| { let mut ctx = make_ctx(&deck, c); let mut g = Game::new(&deck, c, &mut ctx, rogsim::util::Rng::new(7)); for &k in &hand { g.take(k); } g.keep_v(&hand, 7).unwrap().1 };
        assert_eq!(v(&cfg), v(&cfg_b));
    });
}

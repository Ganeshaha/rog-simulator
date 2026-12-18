// Springleaf Drum and Paradise Mantle both tap a creature, and Rograkh is usually the only one: one mana between them.
use rogsim::pool::big_stack;
use rogsim::sim::*;

fn ctx_b1() -> Ctx {
    let cards = load_cards();
    let c = Cfg::default();
    let names = load_deck(&repo_root().join("research/15_review/lists/B1.txt"), &cards).unwrap().names;
    let d = deck_from_names(&names, &cards).unwrap().for_cfg(&c);
    make_ctx(&d, &c)
}
fn mana_after_normalize(perms: &[u16]) -> (i32, St) {
    let ctx = ctx_b1();
    let mut s = mk_state(&[]);
    s.t = 2; s.ph = 1;
    for &p in perms { s.bf.push(p); }
    normalize(&mut s, &ctx);
    (s.pool.iter().sum(), s)
}
const MANTLED: u16 = 1 << 10;

#[test]
fn drum_and_mantle_share_rograkhs_tap() {
    big_stack(|| {
        // Rograkh wearing the Mantle, not summoning sick, with a Drum: one mana, not two
        let (n, s) = mana_after_normalize(&[ROG as u16 | MANTLED, MANTLE as u16 | MANTLED, DRUM as u16]);
        assert_eq!(n, 1, "Drum and Mantle cannot both tap Rograkh: {:?}", s.bf);
        assert!(s.bf[0] & TAP != 0);
        // summoning-sick Rograkh: the Mantle can't use him ({T} ability), the Drum can (its cost taps any creature)
        let (n, _) = mana_after_normalize(&[ROG as u16 | MANTLED | SICK, MANTLE as u16 | MANTLED, DRUM as u16]);
        assert_eq!(n, 1, "only the Drum, with a summoning-sick Rograkh");
        // only the Mantle
        let (n, _) = mana_after_normalize(&[ROG as u16 | MANTLED, MANTLE as u16 | MANTLED]);
        assert_eq!(n, 1);
        // Silas Renn in play as well: the Drum taps Silas, Rograkh taps for the Mantle
        let (n, _) = mana_after_normalize(&[ROG as u16 | MANTLED, MANTLE as u16 | MANTLED, DRUM as u16, SILAS as u16 | SICK]);
        assert_eq!(n, 2, "two creatures, two taps");
    });
}

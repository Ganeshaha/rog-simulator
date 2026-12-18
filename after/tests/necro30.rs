//! research/30_engine_fixes: --necro-gris, the Necropotence big turn may reach Griselbrand (a polymorph with Rograkh in
//! play, or Entomb plus a reanimation spell) and win with the cards he draws.

use rogsim_after::necro::*;
use rogsim_after::rules::*;

// No Borne Upon a Wind or Final Fortune: the seven kept hold Polymorph and Dark Ritual, the win pieces are deep in the
// library. Off, the main phase has nothing to win with; on, Polymorph on Rograkh finds Griselbrand, whose draws find
// Breach, Brain Freeze, Lion's Eye Diamond and Mnemonic Betrayal. Without Rograkh in play (and no Entomb) the route is closed.
#[test]
fn necro_gris_routes() {
    let lands: Vec<String> = ["Underground Sea", "Badlands"].iter().map(|s| s.to_string()).collect();
    let mk = |gris: bool| {
        let mut c = Config::review().for_necro(); c.necro_main = true; c.necro_gris = gris;
        Rules::new(c, &["Junk", "Griselbrand", "Polymorph", "Entomb", "Animate Dead"].iter().map(|s| s.to_string()).collect::<Vec<_>>(), &lands, &[])
    };
    let keep: Vec<String> = DEFAULT_KEEP.split(',').map(|s| s.to_string()).collect();
    let ids = |r: &Rules, n: &[&str]| -> Vec<Id> { n.iter().map(|x| r.id(x).unwrap()).collect() };
    let wins = |res: &[(&'static str, f64)]| res.iter().find(|x| x.0 == KEY_WINS).map_or(0.0, |x| x.1);
    let run = |gris: bool, rog: bool, hand: &[&str]| {
        let r = mk(gris);
        let junk = r.id("Junk").unwrap();
        let mut lib = vec![junk; 12];
        lib.extend(ids(&r, &["Underworld Breach", "Brain Freeze", "Lion's Eye Diamond", "Mnemonic Betrayal", "Dark Ritual", "Griselbrand"]));
        lib.extend(vec![junk; 40]);
        wins(&r.necro_core(&keep, rog, 3, &lib, &ids(&r, hand), &[r.id("Underground Sea").unwrap(); 9]))
    };
    let poly = ["Polymorph", "Dark Ritual"];
    assert_eq!(run(false, true, &poly), 0.0, "off: no route to Griselbrand");
    assert!(run(true, true, &poly) > 0.5, "on, Rograkh in play: Polymorph reaches Griselbrand");
    assert_eq!(run(true, false, &poly), 0.0, "on, no Rograkh: Polymorph has no target");
    let ent = ["Entomb", "Animate Dead", "Dark Ritual"];
    assert_eq!(run(false, false, &ent), 0.0);
    assert!(run(true, false, &ent) > 0.5, "on: Entomb + Animate Dead");
}

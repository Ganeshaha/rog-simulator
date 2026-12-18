//! research/20_adversarial: Otawara's channel cost on the attempt turn, and the class of the other reanimation spells.
use rogsim_after::pod::*;

// {3}{U} with no legendary creature (their first turn), {2}{U} from their second turn on (Tymna taken to be out); lands in
// play are at most one per turn they have had, mana artifacts add one each
#[test]
fn otawara_channel_cost() {
    assert!(!otawara_payable(5, 0, 0));
    assert!(!otawara_payable(5, 2, 1));       // one land and two rocks: three, the channel costs four
    assert!(otawara_payable(5, 3, 1));
    assert!(!otawara_payable(5, 0, 2));       // two lands: two, costs three
    assert!(otawara_payable(5, 1, 2));
    assert!(otawara_payable(3, 0, 3));
    assert!(!otawara_payable(2, 0, 3));       // only two other lands to have played
}

// Animate Dead, Necromancy, Goryo's Vengeance...: counterspells stop them, removal on Rograkh does not, Mental Misstep does
// not (mana value two or more); Reanimate is the same but for Misstep
#[test]
fn reanimate2_rule() {
    assert_eq!(CLASS_KEYS[12], "cls_reanimate2");
    let r = class_rule(12); let r7 = class_rule(7);
    assert!(r.counter && !r.removal && !r.misstep && !r.blast);
    assert!(r7.counter && !r7.removal && r7.misstep);
    assert_eq!(r.paid, r7.paid);
}

// --necro-main: with no Borne Upon a Wind or Final Fortune anywhere, the seven cards kept at the Necropotence turn's end step
// win in the big turn's main phase when they hold the pieces and the mana; off (the research/18 model) that game is lost
#[test]
fn necro_main_phase_win() {
    use rogsim_after::necro::*;
    use rogsim_after::rules::*;
    let lands: Vec<String> = ["Underground Sea", "Badlands"].iter().map(|s| s.to_string()).collect();
    let mk = |main: bool, early: usize| { let mut c = Config::review().for_necro(); c.necro_main = main; c.necro_early = early; Rules::new(c, &["Junk".to_string()], &lands, &[]) };
    let keep: Vec<String> = DEFAULT_KEEP.split(',').map(|s| s.to_string()).collect();
    let ids = |r: &Rules, n: &[&str]| -> Vec<Id> { n.iter().map(|x| r.id(x).unwrap()).collect() };
    let wins = |res: &[(&'static str, f64)]| res.iter().find(|x| x.0 == KEY_WINS).map_or(0.0, |x| x.1);
    let hand = ["Underworld Breach", "Brain Freeze", "Lion's Eye Diamond", "Mnemonic Betrayal", "Dark Ritual"];
    for (main, want) in [(false, 0.0), (true, 1.0)] {
        let r = mk(main, 8);
        let lib = vec![r.id("Junk").unwrap(); 60];
        let res = r.necro_core(&keep, false, 3, &lib, &ids(&r, &hand), &[r.id("Underground Sea").unwrap(); 5]);
        assert_eq!(wins(&res), want, "main {main}: {:?}", res);
    }
    // the default (8 cards, no main phase) is the research/18 model: same answer as before for a Borne line
    let r0 = mk(false, 8);
    let lib: Vec<Id> = { let mut v = vec![r0.id("Junk").unwrap(); 12]; v.extend(ids(&r0, &["Borne Upon a Wind"])); v };
    let a = r0.necro_core(&keep, false, 3, &lib, &ids(&r0, &hand), &[r0.id("Underground Sea").unwrap(); 9]);
    assert_eq!(wins(&a), 1.0, "{:?}", a);
}

// a reanimation line whose Griselbrand Lion's Eye Diamond discarded with the spell on the stack is read (the suffix of the
// WIN line is not part of the spell's name), with no hand left
#[test]
fn led_discard_line_is_read() {
    use rogsim_after::trace::*;
    use rogsim_after::rules::*;
    let text = "kind EXHUME = Exhume\nkind LED = Lion's Eye Diamond\nkind DARKRIT = Dark Ritual\nkind GRISEL = Griselbrand\nkind RAINBOW = City of Brass\n--- game 1: win attempt on turn 2\n  T2: WIN: Exhume (Lion's Eye Diamond in response discards Griselbrand)\n  state: land=1 mana=3 hand=DARKRIT | bf=RAINBOW | lib=GRISEL,DARKRIT\n";
    let w = World::new(Trace::parse_text(text), Config::review());
    let g = &w.trace.games[0];
    let p = position_res(&w, g).ok().expect("the game is read");
    assert!(p.hand.is_empty());
    assert!(!p.reanimate);
}

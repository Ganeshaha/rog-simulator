//! research/34_ad_nauseam follow-up: the Lion's Eye Diamond escape loop in the shared win check (`convert --led-loop`).
use rogsim_after::rules::*;

fn rules(led_loop: bool) -> Rules {
    let mut c = Config::review();
    c.led_loop = led_loop;
    Rules::new(c, &[], &["Underground Sea".to_string()], &[])
}
fn set(r: &Rules, v: &[&str]) -> Set { Set::from_ids(&v.iter().map(|n| r.id(n).unwrap()).collect::<Vec<_>>()) }
const FILL: [&str; 9] = ["Force of Will", "Pact of Negation", "Fierce Guardianship", "Deflecting Swat", "Misdirection", "Vampiric Tutor",
    "Imperial Seal", "Mystical Tutor", "Personal Tutor"];

/// Breach (2 mana, all we have), the Diamond, Demonic Tutor for Brain Freeze and `n` other cards (no mana among them)
fn win(r: &Rules, n: usize) -> f64 {
    let mut hand = vec!["Underworld Breach", "Lion's Eye Diamond", "Demonic Tutor"];
    hand.extend_from_slice(&FILL[..n]);
    let pool = set(r, &hand);
    let lib = set(r, &["Brain Freeze", "Mnemonic Betrayal"]);
    r.wins_x(&pool, &pool, &lib, false, 2, 0, true, 2, &Set::new(), 0, 1, false).0
}

// the owner's rule of thumb: Breach castable + Diamond + a tutor wins, given graveyard fuel; one crack (off) is not enough
#[test]
fn led_loop_pays_for_the_tutor() {
    assert_eq!(win(&rules(false), 9), 0.0, "off: Breach 2 + Demonic Tutor 2 + Brain Freeze 2 > 2 + 3");
    // fuel: Demonic Tutor + 9 = 10; 3 stay for the Brain Freeze loop, 3 escape the Tutor: 4 spare = one more crack
    assert_eq!(win(&rules(true), 9), 1.0);
    // 6 others: fuel 7, 1 spare: still one crack
    assert_eq!(win(&rules(true), 6), 0.0);
}

// the loop only adds wins: a hand that wins without it wins with it, and no Diamond means no change
#[test]
fn led_loop_is_a_superset() {
    let (off, on) = (rules(false), rules(true));
    let lib = set(&off, &["Brain Freeze", "Mnemonic Betrayal", "Demonic Tutor"]);
    for hand in [vec!["Underworld Breach", "Demonic Tutor", "Dark Ritual", "Force of Will"], vec!["Underworld Breach", "Lion's Eye Diamond", "Brain Freeze"],
                 vec!["Underworld Breach", "Lion's Eye Diamond", "Demonic Tutor", "Dark Ritual"]] {
        let (p0, p1) = (set(&off, &hand), set(&on, &hand));
        let a = off.wins_x(&p0, &p0, &lib, false, 2, 0, true, 2, &Set::new(), 0, 1, false).0;
        let b = on.wins_x(&p1, &p1, &lib, false, 2, 0, true, 2, &Set::new(), 0, 1, false).0;
        assert!(b >= a, "{:?}: {} -> {}", hand, a, b);
        if !hand.contains(&"Lion's Eye Diamond") { assert_eq!(a, b); }
    }
}

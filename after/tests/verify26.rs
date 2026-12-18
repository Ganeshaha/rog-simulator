//! research/26_verify_mull: the race discount of `rate --race-before` (rate::before_from_race, rate::worth_b).
use rogsim_after::rate::*;

#[test]
fn before_from_race_compounds_the_cycles() {
    let b = before_from_race(&[0.0, 0.014, 0.051, 0.099], 1.0);
    assert_eq!(b[1], 0.0, "nothing before our turn 1");
    assert!((b[2] - 0.014).abs() < 1e-12);
    assert!((b[3] - (1.0 - 0.986 * 0.949)).abs() < 1e-12, "{}", b[3]);
    let h = before_from_race(&[0.0, 0.014, 0.051, 0.099], 0.5);
    assert!((h[2] - 0.007).abs() < 1e-12);
    assert_eq!(before_from_race(&[0.0, 0.5, 0.5, 0.5], 0.0), [0.0; 4], "scale 0: no race");
}

#[test]
fn worth_b_discounts_attempt_games_only() {
    // words: turn | necro<<2 | stuck<<3 | breach<<16
    let words = [1u32, 2, 3, 0, 2 | 4, 3 | 8, 2 | (1 << 16)];
    let r = [0.5, 0.4, 0.3, 0.0, 0.6, 0.0, 0.7];
    let gt = [0.0, 0.85, 0.88, 0.89];
    let nv = [0.0, 0.40, 0.44, 0.38];
    let before = [0.0, 0.0, 0.0143, 0.0645];
    let w0 = worth(&words, &r, &gt, &nv);
    let w1 = worth_b(&words, &r, &gt, &nv, &before);
    assert_eq!(w0, worth_b(&words, &r, &gt, &nv, &[0.0; 4]), "no race: worth exactly");
    for i in 0..words.len() {
        let t = (words[i] & 3) as usize;
        let want = if t > 0 { (1.0 - before[t]) * w0[i] } else { w0[i] };
        assert!((w1[i] - want).abs() < 1e-12, "game {i}: {} vs {}", w1[i], want);
    }
    assert_eq!(w1[3], LATE, "no attempt by turn 3: late, undiscounted");
    assert!((w0[0] - (0.5 * 0.85 + 0.5 * LATE)).abs() < 1e-12);
}

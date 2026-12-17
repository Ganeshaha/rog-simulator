//! Hand-checked scenarios for the Dack deck: each hand has a known earliest turn on which {4}{W}{W} is certain.
//! (`cargo test --release --test test_dack -- --nocapture` prints the lines.)
use rogsim::dack::*;

struct T {
    deck: Deck,
    fails: u32,
    verbose: bool,
}
impl T {
    fn check(&mut self, label: &str, names: &[&str], expect_turn: i32, not_first: bool, show: bool) {
        let cfg = Cfg::default();
        let mut ctx = make_ctx(&self.deck, &cfg);
        for &k in &self.deck.cards { ctx.lib[k as usize] += 1; }
        let hand: Vec<u8> = names.iter().map(|n| {
            let i = self.deck.names.iter().position(|x| x == n).unwrap_or_else(|| panic!("{} not in deck", n));
            ctx.lib[self.deck.cards[i] as usize] -= 1;
            self.deck.cards[i]
        }).collect();
        ctx.not_first = not_first;
        let s0 = mk_state(&hand);
        let r = find_best(&s0, &mut ctx, 3);
        let got = r.as_ref().map_or(0, |r| r.turn);
        let ok = got == expect_turn;
        if !ok { self.fails += 1; }
        println!("{} {}: expected T{}, got T{}  ({} nodes)", if ok { "ok  " } else { "FAIL" }, label, expect_turn, got, ctx.nodes);
        if let Some(r) = r {
            if self.verbose || !ok || show {
                let mut cur = s0;
                for a in &r.plan { println!("    {}", describe(a, &cur)); cur = a.s; }
            }
        }
    }
    fn c(&mut self, label: &str, names: &[&str], expect_turn: i32) { self.check(label, names, expect_turn, false, false) }
}

const P: &str = "Snow-Covered Plains";
const W1: &str = "Swords to Plowshares";

/// The planner recurses: give it a big stack.
fn big_stack(f: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new().stack_size(64 << 20).spawn(f).unwrap().join().unwrap();
}

#[test]
fn scenarios() {
    big_stack(|| {
        let mut t = T { deck: load_default_deck(), fails: 0, verbose: std::env::var_os("VERBOSE").is_some() };
        println!("-- basics and colour");
        t.c("six lands worth of mana is not there by turn 3 with one-mana lands", &[P, P, P, P], 0);
        t.c("Tomb + Sol Ring + LED: LED makes the two white (turn 1)", &["Ancient Tomb", "Sol Ring", "Lion's Eye Diamond"], 1);
        t.c("six colourless is not enough: no white source", &["Ancient Tomb", "Sol Ring", "Mana Vault", "Grim Monolith"], 0);
        t.c("one white source is not enough either", &["Ancient Tomb", "Sol Ring", "Mana Vault", P], 0);
        t.c("...a Lotus Petal is the second white (turn 2)", &["Ancient Tomb", "Sol Ring", "Mana Vault", P, "Lotus Petal"], 2);
        t.c("Chrome Mox needs a white card to imprint", &["Ancient Tomb", "Sol Ring", "Mana Vault", P, "Chrome Mox", "Warping Wail"], 0);
        t.c("...with one it is the second white", &["Ancient Tomb", "Sol Ring", "Mana Vault", P, "Chrome Mox", W1], 2);
        t.c("Mox Diamond needs a land to discard: with one land it costs the land drop", &[P, "Sol Ring", "Mana Vault", "Grim Monolith", "Mox Diamond"], 0);
        t.c("...and works with a spare land", &["Ancient Tomb", "Sol Ring", "Mana Vault", P, "Mox Diamond", "Blast Zone"], 2);

        println!("\n-- Monoliths, Vault and the Keys");
        t.c("Grim Monolith on turn 1 pays back on turn 2", &["Ancient Tomb", "Grim Monolith", P, "Lotus Petal"], 2);
        t.c("...the same hand cannot do it on turn 1 (4 mana)", &["Ancient Tomb", "Grim Monolith", "Lotus Petal"], 0);
        t.c("Mana Vault does not untap: Tomb, Vault, Plains, Plains is turn 3 (2+1+1+3 with the Vault saved)", &["Ancient Tomb", "Mana Vault", P, P], 3);
        t.c("Manifold Key untaps Grim Monolith: Tomb, Grim, Key, two Plains", &["Ancient Tomb", "Grim Monolith", "Manifold Key", P, P], 3);
        t.c("...with LED the Key line is turn 1 (Tomb 2 -> Grim -> 3 -> Key, untap -> 3 more, LED WWW)", &["Ancient Tomb", "Grim Monolith", "Manifold Key", "Lion's Eye Diamond"], 1);
        t.c("Vault mana pays for the Key, the Key untaps the Vault, the Vault taps again (two Plains, Vault, Key: turn 2)", &[P, P, "Mana Vault", "Manifold Key"], 2);
        t.c("turn 1: Grim pays for the Key and the Key untaps it for next turn; turn 2: Grim again and the Key untaps something else", &["Ancient Tomb", "Grim Monolith", "Voltaic Key", P, "Ancient Den"], 2);
        t.c("...without the Key the two-Plains Vault hand is not there by turn 3 (1+1+3)", &[P, P, "Mana Vault"], 0);
        t.c("Voltaic Key on Sol Ring is worth one extra", &["Ancient Tomb", "Sol Ring", "Voltaic Key", P, "Lotus Petal"], 2);
        t.c("Basalt Monolith + Key", &["Mishra's Workshop", "Basalt Monolith", "Manifold Key", P, "Lotus Petal"], 2);
        t.c("Tezzeret untaps Mana Vault (turn 1)", &["Ancient Tomb", "Mana Vault", "Tezzeret, Cruel Captain", "Lotus Petal", "Chrome Mox", W1], 1);

        println!("\n-- restricted and special mana");
        t.c("Mishra's Workshop mana cannot pay for Dack", &["Mishra's Workshop", P, P], 0);
        t.c("...but it casts the rocks: Workshop -> Grim + Sol Ring, then Plains + Petal (turn 2)", &["Mishra's Workshop", "Grim Monolith", "Sol Ring", P, "Lotus Petal"], 2);
        t.c("Workshop, Grim, Vault, Petal, Chrome Mox: turn 1", &["Mishra's Workshop", "Grim Monolith", "Mana Vault", "Lotus Petal", "Chrome Mox", W1], 1);
        t.c("Great Hall of the Citadel: {1} for two white for a legendary spell", &["Great Hall of the Citadel", "Ancient Tomb", "Sol Ring", "Mana Vault"], 2);
        t.c("Cavern of Souls is one white for Dack, not two", &["Cavern of Souls", "Ancient Tomb", "Sol Ring", "Mana Vault"], 0);
        t.c("...Cavern + Petal", &["Cavern of Souls", "Ancient Tomb", "Sol Ring", "Mana Vault", "Lotus Petal"], 2);
        t.c("filter land ({1},T: any colour) + Petal", &["Abstergo Entertainment", "Ancient Tomb", "Sol Ring", "Mana Vault", "Lotus Petal"], 2);
        t.c("two filter lands cannot make two white fast enough? Tomb, Ring, Vault + two filters: T3 has 2+2+3+2-2 = 7", &["Abstergo Entertainment", "Talon Gates of Madara", "Ancient Tomb", "Sol Ring", "Mana Vault"], 3);
        t.c("Pearl Medallion: five mana is enough (turn 1 Plains, Sol Ring, Medallion; turn 2 WW + CC + Petal)", &[P, P, "Sol Ring", "Pearl Medallion", "Lotus Petal"], 2);
        t.c("...without it the same mana falls short", &[P, P, "Sol Ring", "Lotus Petal"], 0);
        t.c("Remote Farm enters tapped, then WW", &["Remote Farm", "Ancient Tomb", "Sol Ring"], 3);
        t.c("Ruins of Trokair sacrificed for WW", &["Ruins of Trokair", "Ancient Tomb", "Sol Ring", "Mana Vault"], 2);
        t.c("Tooth of Ramos turns Workshop mana into two white", &["Mishra's Workshop", "Tooth of Ramos", "Ancient Tomb", "Mana Vault", "Sol Ring"], 2);
        t.c("Coalition Relic charged on turn 2 is two mana on turn 3", &["Ancient Tomb", P, P, "Coalition Relic"], 3);
        t.c("City of Traitors is played last so it is never sacrificed", &["City of Traitors", P, P, "Sol Ring"], 3);
        t.check("Gemstone Caverns pregame is a white source", &["Gemstone Caverns", "Ancient Tomb", "Sol Ring", "Mana Vault", "Lotus Petal", W1], 1, true, false);
        t.check("...as starting player it is only a colourless land", &["Gemstone Caverns", "Sol Ring", "Mana Vault", "Lotus Petal", W1], 0, false, false);

        t.check("The Mycosynth Gardens becomes a second LED: Gardens + LED is six white on turn 1", &["The Mycosynth Gardens", "Lion's Eye Diamond"], 1, false, true);
        t.c("...Gardens alone is just a filter land", &["The Mycosynth Gardens", "Ancient Tomb", "Sol Ring", "Mana Vault", "Lotus Petal"], 2);
        println!("\n-- tutors and Urza's Saga");
        t.c("Urza's Saga on turn 1 fetches Mana Vault on turn 3", &["Urza's Saga", P, P], 3);
        t.c("Enlightened Tutor on turn 1 for LED", &[P, "Enlightened Tutor", "Ancient Tomb", "Sol Ring"], 2);
        t.c("Moonsilver Key finds LED", &["Blast Zone", "City of Traitors", "Moonsilver Key", "Sol Ring", "Manifold Key"], 2);
        t.c("Expedition Map is too slow to matter here", &["Expedition Map", P, "Sol Ring"], 0);
        t.c("Mox Opal needs three artifacts", &["Mox Opal", "Ancient Tomb", "Sol Ring", "Mana Vault", P], 2);
        t.c("Bucknard's Purse: only the one sure Treasure is counted", &["Bucknard's Everfull Purse", "Ancient Tomb", "Sol Ring", "Mana Vault", P], 2);

        // ---------------- brute-force check of the Dack payment test
        {
            let brute = |p: Pool, med: i32| -> bool { // explore every order of conversions, then count
                let need = 2.max(6 - med);
                let mut seen: Vec<Pool> = Vec::new();
                let mut st = vec![p];
                while let Some(q) = st.pop() {
                    if seen.contains(&q) { continue; }
                    seen.push(q);
                    let [c, w, _, d, v, f, h] = q;
                    if w + d + v >= 2 && c + w + d + v + f + h >= need { return true; }
                    let payers = [0usize, 1, 4, 5, 6];
                    for src in [5usize, 6] {
                        if q[src] == 0 { continue; }
                        for &py in &payers {
                            let mut n = q; n[src] -= 1;
                            if n[py] == 0 { continue; }
                            n[py] -= 1;
                            if src == 5 { n[1] += 1; } else { n[3] += 2; }
                            st.push(n);
                        }
                    }
                }
                false
            };
            let (mut bad, mut n) = (0, 0);
            let mut seed: f64 = 7.0;
            // the JS LCG in doubles: (seed * 1103515245 + 12345) & 0x7fffffff
            let mut rnd = |m: u32| -> i32 { seed = (rogsim::util::js_to_u32(seed * 1103515245.0 + 12345.0) & 0x7fffffff) as f64; (seed as u32 % m) as i32 };
            for _ in 0..20000 {
                let p: Pool = [rnd(5), rnd(3), rnd(4), 0, rnd(2), rnd(4), rnd(2)];
                let med = if rnd(3) == 0 { 1 } else { 0 };
                n += 1;
                let (b, f) = (brute(p, med), dack_castable(&p, med));
                if b != f { bad += 1; if bad < 5 { println!("mismatch {:?} {} {} {}", p, med, b, f); } }
            }
            if bad != 0 { t.fails += 1; }
            println!("\n{} \"can Dack be cast from this pool\" vs brute force on {} random pools ({} mismatches)", if bad != 0 { "FAIL" } else { "ok  " }, n, bad);
        }
        println!("{}", if t.fails != 0 { format!("\n{} FAILED", t.fails) } else { "\nall scenarios pass".to_string() });
        assert_eq!(t.fails, 0, "{} scenario(s) failed", t.fails);
    });
}

#[test]
fn tables_match_js_order() {
    assert_eq!(KN.len(), NK);
    assert_eq!(KN[W_A1 as usize], "W_A1");
    assert_eq!(KN[TEZ as usize], "TEZ");
    assert_eq!(kid("LED"), Some(LED));
}

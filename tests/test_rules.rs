//! Checks for the places where the simulator follows the card text closely:
//!   Tainted Pact and Demonic Consultation exile what they dig past and do not shuffle,
//!   in a list that only wins through Griselbrand, Tainted Pact exiling him leaves only Necropotence,
//!   Glimmervoid is sacrificed at end of turn without an artifact.
//! (`cargo test --release --test test_rules -- --nocapture` prints the lines.)
use rogsim::pool::big_stack;
use rogsim::sim::*;
use rogsim::util::Rng;

const NAMES: [&str; 23] = ["Underground Sea", "Badlands", "Command Tower", "Ancient Tomb", "Glimmervoid", "Sol Ring", "Mana Vault", "Lotus Petal", "Dark Ritual", "Cabal Ritual",
    "Necropotence", "Ad Nauseam", "Polymorph", "Transmogrify", "Griselbrand", "Tainted Pact", "Demonic Consultation", "Demonic Tutor", "Vampiric Tutor",
    "Thassa's Oracle", "Ragavan, Nimble Pilferer", "Rhystic Study", "Force of Will"];

const BL: u8 = BLANK_1;
const GRIS: u8 = GRISEL;

struct T { fails: Vec<String> }
impl T {
    fn ok(&mut self, label: &str, cond: bool, detail: &str) {
        if !cond { self.fails.push(label.to_string()); }
        println!("{} {}{}", if cond { "ok  " } else { "FAIL" }, label, if detail.is_empty() { String::new() } else { format!("  ({detail})") });
    }
    fn finish(self) {
        println!("{}", if self.fails.is_empty() { "\nall scenarios pass".to_string() } else { format!("\n{} FAILED", self.fails.len()) });
        assert!(self.fails.is_empty(), "{} FAILED:\n  {}", self.fails.len(), self.fails.join("\n  "));
    }
}

fn strings(a: &[&str]) -> Vec<String> { a.iter().map(|s| s.to_string()).collect() }
fn setup() -> (CardDb, Deck) {
    let db = load_cards();
    let missing: Vec<&str> = NAMES.iter().copied().filter(|n| !db.contains_key(*n)).collect();
    assert!(missing.is_empty(), "card data missing for: {}", missing.join(", "));
    let deck = deck_from_names(&strings(&NAMES), &db).unwrap();
    (db, deck)
}
fn kind_of(deck: &Deck, name: &str) -> u8 { deck.cards[deck.names.iter().position(|x| x == name).unwrap_or_else(|| panic!("{name} not in deck"))] }

/// A game whose library is exactly `top` (shuffled part) over `bottom` (cards put on the bottom in the mulligan).
fn game_with<'a>(deck: &'a Deck, cfg: &'a Cfg, ctx: &'a mut Ctx, top: &[u8], bottom: &[u8], seed: u32) -> Game<'a> {
    let mut g = Game::new(deck, cfg, ctx, Rng::new(if seed == 0 { 1 } else { seed }));
    g.lib = top.to_vec(); g.bottom = bottom.to_vec();
    g.ctx.lib = [0; NK];
    for &k in top { g.ctx.lib[k as usize] += 1; }
    for &k in bottom { g.ctx.lib[k as usize] += 1; }
    g
}
fn total(g: &Game) -> i32 { g.ctx.lib.iter().map(|&n| n as i32).sum() }

/// The JS test passes `(y) => y === CABAL` as Tainted Pact's "also" test: a PactAlso whose answers are all known in advance.
fn accept_only(k: u8) -> PactAlso {
    let mut memo = [-1i8; NK];
    memo[k as usize] = 1;
    PactAlso { memo, base: St::default(), next: 0, careful: false, r: None }
}

#[test]
fn tainted_pact_and_consultation_as_tutors() {
    big_stack(|| {
        let (_db, deck) = setup();
        let cfg = Cfg::default();
        let mut t = T { fails: Vec::new() };
        println!("-- Tainted Pact and Demonic Consultation as tutors");
        {
            let mut ctx = make_ctx(&deck, &cfg);
            let mut g = game_with(&deck, &cfg, &mut ctx, &[BL, BL, BL, BL, NECRO, BL, BL, GRIS], &[DARKRIT], 3);
            let d = g.dig(PACT, NECRO, None);
            t.ok("Tainted Pact takes the card and exiles what was above it", d.got == NECRO as i32 && g.lib.len() as i32 == 7 - d.n as i32 &&total(&g) == 8 - d.n as i32, &format!("{} exiled", d.n));
            t.ok("...the library is not shuffled: the bottomed card stays on the bottom", g.bottom.len() == 1 && g.bottom[0] == DARKRIT, "");
            t.ok("...and the counts the planner sees match the library", g.ctx.lib[NECRO as usize] == 0 && g.ctx.lib[DARKRIT as usize] == 1 && (g.lib.len() + g.bottom.len()) as i32 == total(&g), "");
        }
        {
            let mut ctx = make_ctx(&deck, &cfg);
            let mut g = game_with(&deck, &cfg, &mut ctx, &[BL, BL, BL, GRIS], &[NECRO, DARKRIT], 5);
            let d = g.dig(PACT, NECRO, None);
            t.ok("A card on the bottom is only reached after everything above it is exiled", d.got == NECRO as i32 && d.n == 4 && d.gris && g.lib.is_empty() && g.bottom.len() == 1 && g.ctx.lib[GRIS as usize] == 0, "");
        }
        {
            let mut early = 0;
            const N: u32 = 400;
            for i in 0..N {
                let mut ctx = make_ctx(&deck, &cfg);
                let mut g = game_with(&deck, &cfg, &mut ctx, &[NECRO, CABAL, BL, BL, BL, BL, BL, BL, BL, BL], &[], 100 + i);
                let mut also = accept_only(CABAL);
                let d = g.dig(PACT, NECRO, Some(&mut also));
                if d.got == CABAL as i32 { early += 1; }
            }
            t.ok("Tainted Pact stops at the first card that will do", (early as f64 / N as f64 - 0.5).abs() < 0.08, &format!("stopped at the other card in {early} of {N}"));
        }
        {
            let mut ctx = make_ctx(&deck, &cfg);
            let mut g = game_with(&deck, &cfg, &mut ctx, &[BL, BL, BL, BL, BL, BL], &[NECRO], 7);
            let d = g.dig(CONSULT, NECRO, None);
            t.ok("Demonic Consultation: six exiled first, then down to the named card", d.got == NECRO as i32 && d.n == 6 && g.lib.is_empty() && g.bottom.is_empty(), "");
            let mut ctx2 = make_ctx(&deck, &cfg);
            let mut g2 = game_with(&deck, &cfg, &mut ctx2, &[BL, BL, NECRO, BL, BL], &[], 7);
            t.ok("...and a named card in the top six takes the library with it", g2.dig(CONSULT, NECRO, None).got == -1, "");
            let mut miss = 0;
            const N: u32 = 4000;
            let mut top = vec![BL; 59];
            top.push(NECRO);
            for i in 0..N {
                let mut ctx = make_ctx(&deck, &cfg);
                if game_with(&deck, &cfg, &mut ctx, &top, &[], 1000 + i).dig(CONSULT, NECRO, None).got < 0 { miss += 1; }
            }
            t.ok("...which happens 6 times in 60 with a 60-card library", (miss as f64 / N as f64 - 0.1).abs() < 0.02, &format!("{:.1}%", 100.0 * miss as f64 / N as f64));
        }
        {
            // the planner must do its other searches before digging: nothing is certain to be left afterwards
            let hands: [&[&str]; 6] = [
                &["Tainted Pact", "Badlands", "Demonic Consultation", "Vampiric Tutor", "Lotus Petal"],
                &["Command Tower", "Tainted Pact", "Demonic Tutor", "Underground Sea", "Demonic Consultation"],
                &["Command Tower", "Demonic Tutor", "Demonic Consultation", "Mana Vault", "Ancient Tomb"],
                &["Demonic Consultation", "Lotus Petal", "Underground Sea", "Demonic Tutor"],
                &["Mana Vault", "Demonic Tutor", "Command Tower", "Tainted Pact", "Cabal Ritual"],
                &["Ancient Tomb", "Vampiric Tutor", "Underground Sea", "Mana Vault", "Tainted Pact"],
            ];
            let (mut bad, mut with_both) = (0, 0);
            for hand in hands {
                let mut ctx = make_ctx(&deck, &cfg);
                for &k in &deck.cards { ctx.lib[k as usize] += 1; }
                let kinds: Vec<u8> = hand.iter().map(|n| { let k = kind_of(&deck, n); ctx.lib[k as usize] -= 1; k }).collect();
                ctx.not_first = true; ctx.gamble_min = cfg.gamble_min; ctx.last_turn = 99;
                let Some(r) = find_best(&mk_state(&kinds), &mut ctx, cfg.max_turn, cfg.keep_turn) else { continue };
                let (mut dug, mut tutors) = (false, 0);
                for a in &r.plan {
                    if a.t == AT::Tutor {
                        tutors += 1;
                        if dug { bad += 1; }
                        if a.k == PACT as i32 || a.k == CONSULT as i32 { dug = true; }
                    }
                }
                if tutors > 1 { with_both += 1; }
            }
            t.ok("No line searches the library after Tainted Pact or Demonic Consultation", bad == 0 && with_both >= 4, &format!("{} of {} lines use two tutors", with_both, hands.len()));
        }
        t.finish();
    });
}

#[test]
fn tainted_pact_in_a_griselbrand_only_list() {
    big_stack(|| {
        let (db, _deck) = setup();
        let cfg = Cfg::default();
        let mut t = T { fails: Vec::new() };
        println!("\n-- Tainted Pact in a list that only wins through Griselbrand");
        let n2 = strings(&["Underground Sea", "Sol Ring", "Lotus Petal", "Dark Ritual", "Cabal Ritual", "Polymorph", "Transmogrify", "Necropotence", "Griselbrand", "Tainted Pact", "Rhystic Study", "Badlands"]);
        let d2 = deck_from_names(&n2, &db).unwrap();
        // Sea, Ritual, Sol Ring, Cabal Ritual and Petal make six mana on turn 1: Tainted Pact (2), then Polymorph or Necropotence
        let hand: Vec<u8> = ["Underground Sea", "Dark Ritual", "Sol Ring", "Cabal Ritual", "Lotus Petal", "Tainted Pact"].iter().map(|n| kind_of(&d2, n)).collect();
        let play_with = |bottom: &[u8]| -> Rec {
            let mut ctx = make_ctx(&d2, &cfg);
            let mut g = Game::new(&d2, &cfg, &mut ctx, Rng::new(9));
            g.lib = vec![BL]; g.bottom = bottom.to_vec(); // the blank is the turn-1 draw; the rest is the order Tainted Pact sees
            g.ctx.lib = [0; NK]; g.ctx.lib[BL as usize] += 1;
            for &k in bottom { g.ctx.lib[k as usize] += 1; }
            g.ctx.not_first = true;
            let mut rec = Rec::default();
            g.play(&hand, &mut rec);
            rec
        };
        let (poly, tm) = (POLY, TRANSMOG);
        let r = play_with(&[poly, GRIS, NECRO, tm]);
        t.ok("Polymorph on top: cast on turn 1, Griselbrand still in the library", r.turn == 1 && !r.necro && !r.gris_stuck && r.fail == Fail::None, "");
        let r = play_with(&[GRIS, poly, tm]);
        t.ok("Griselbrand exiled and no Necropotence below him: the game is lost", r.turn == 0 && r.fail == Fail::PactGris, "");
        let r = play_with(&[GRIS, poly, NECRO, tm]);
        t.ok("Griselbrand exiled, but a castable Necropotence is further down: Necropotence is cast", r.turn >= 1 && r.turn <= 2 && r.necro && r.fail == Fail::None, &format!("turn {}", r.turn));
        let r = play_with(&[NECRO, GRIS, poly, tm]);
        t.ok("Necropotence first: taken and cast instead of digging on past Griselbrand", r.turn >= 1 && r.turn <= 2 && r.necro && r.fail == Fail::None, &format!("turn {}", r.turn));
        t.finish();
    });
}

#[test]
fn glimmervoid() {
    big_stack(|| {
        let (_db, deck) = setup();
        let cfg = Cfg::default();
        let mut t = T { fails: Vec::new() };
        println!("\n-- Glimmervoid");
        let walk = |hand: &[&str], plays: &[&dyn Fn(&Act) -> bool]| -> St {
            let mut ctx = make_ctx(&deck, &cfg);
            for &k in &deck.cards { ctx.lib[k as usize] += 1; }
            ctx.not_first = true; ctx.last_turn = 99;
            let kinds: Vec<u8> = hand.iter().map(|n| kind_of(&deck, n)).collect();
            let mut s = mk_state(&kinds);
            for pred in plays {
                let a = expand(&s, &mut ctx, 99).into_iter().find(|a| pred(a)).expect("step not available");
                s = a.s;
            }
            s
        };
        let start = |a: &Act| a.t == AT::Start;
        let draw = |a: &Act| a.t == AT::Draw;
        let rog = |a: &Act| a.k == ROG as i32;
        let land = |a: &Act| a.t == AT::Land && a.k == GLIMMER as i32;
        let pass = |a: &Act| a.t == AT::Pass;
        let sol = |a: &Act| a.t == AT::Cast && a.k == SOLRING as i32;
        let has = |s: &St, k: u8| s.bf.iter().any(|&c| (c & 255) as u8 == k);
        t.ok("Glimmervoid with no artifact is sacrificed at end of turn", !has(&walk(&["Glimmervoid"], &[&start, &draw, &rog, &land, &pass]), GLIMMER), "");
        t.ok("...and stays with an artifact on the battlefield", has(&walk(&["Glimmervoid", "Sol Ring"], &[&start, &draw, &rog, &land, &sol, &pass]), GLIMMER), "");
        t.finish();
    });
}

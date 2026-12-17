//! Hand-checked scenarios for the cards added for the speed search: Seething Song, the untap spells, more tutors,
//! depletion and sacrifice lands, Shifting Shadow, Proteus Staff, and card draw (Brainstorm, Ponder, Preordain, Gitaxian Probe).
//! (`cargo test --release --test test_speed -- --nocapture` prints the lines; `SIM_VERBOSE=1` prints every line the
//! planner finds and the card-draw game logs.)
use rogsim::pool::big_stack;
use rogsim::sim::*;
use rogsim::util::Rng;

const NAMES: [&str; 38] = ["Underground Sea", "Badlands", "Volcanic Island", "Command Tower", "Ancient Tomb", "City of Traitors", "Peat Bog", "Saprazzan Skerry",
    "Svyelunite Temple", "Dwarven Ruins", "Sol Ring", "Mana Vault", "Grim Monolith", "Lotus Petal", "Lion's Eye Diamond", "Dark Ritual", "Seething Song",
    "Dramatic Reversal", "Hidden Strings", "Twiddle", "Snap", "Grim Tutor", "Infernal Tutor", "Personal Tutor", "Lim-Dûl's Vault", "Shifting Shadow", "Proteus Staff",
    "Polymorph", "Transmogrify", "Necropotence", "Griselbrand", "Brainstorm", "Ponder", "Preordain", "Gitaxian Probe", "Force of Will", "Rhystic Study", "Culling the Weak"];

fn verbose() -> bool { std::env::var("SIM_VERBOSE").map_or(false, |v| !v.is_empty() && v != "0") }
fn strings(a: &[&str]) -> Vec<String> { a.iter().map(|s| s.to_string()).collect() }
fn kind_of(deck: &Deck, name: &str) -> u8 { deck.cards[deck.names.iter().position(|x| x == name).unwrap_or_else(|| panic!("{name} not in the test deck"))] }

#[derive(Default)]
struct Opts { necro: Option<bool>, names: Option<Vec<String>>, cfg: Vec<(&'static str, &'static str)> }

struct T { db: CardDb, fails: Vec<String>, verbose: bool }
impl T {
    fn new() -> T {
        let db = load_cards();
        let missing: Vec<&str> = NAMES.iter().copied().filter(|n| !db.contains_key(*n)).collect();
        assert!(missing.is_empty(), "card data missing for: {}", missing.join(", "));
        T { db, fails: Vec::new(), verbose: verbose() }
    }
    fn deck(&self) -> Deck { deck_from_names(&strings(&NAMES), &self.db).unwrap() }
    fn ok(&mut self, label: &str, cond: bool, detail: &str) {
        if !cond { self.fails.push(label.to_string()); }
        println!("{} {}{}", if cond { "ok  " } else { "FAIL" }, label, if detail.is_empty() { String::new() } else { format!("  ({detail})") });
    }
    /// The best sure line of a hand, with every other card of `names` (default: all of NAMES) in the library.
    fn check(&mut self, label: &str, hand: &[&str], expect_turn: i32, opts: Opts) {
        let deck = deck_from_names(&opts.names.clone().unwrap_or_else(|| strings(&NAMES)), &self.db).unwrap();
        let mut cfg = Cfg::default();
        for (k, v) in &opts.cfg { assert!(cfg.set(k, v), "unknown setting {k}"); }
        let mut ctx = make_ctx(&deck, &cfg);
        for &k in &deck.cards { ctx.lib[k as usize] += 1; }
        let kinds: Vec<u8> = hand.iter().map(|n| { let k = kind_of(&deck, n); ctx.lib[k as usize] -= 1; k }).collect();
        ctx.not_first = true; ctx.gamble_min = cfg.gamble_min; ctx.last_turn = 99;
        let s0 = mk_state(&kinds);
        let r = find_best(&s0, &mut ctx, cfg.max_turn, cfg.keep_turn);
        let got = r.as_ref().map_or(0, |r| r.turn);
        let mut good = got == expect_turn;
        if good { if let (Some(n), Some(r)) = (opts.necro, &r) { good = r.necro == n; } }
        if !good { self.fails.push(label.to_string()); }
        let tail = match &r { Some(r) => if r.necro { " (Necro)" } else { " (win)" }, None => "" };
        println!("{} {}: expected T{}, got T{}{}", if good { "ok  " } else { "FAIL" }, label, expect_turn, got, tail);
        if let Some(r) = &r {
            if self.verbose || !good {
                let nm = Namer::raw();
                let mut cur = s0;
                for a in &r.plan { println!("    {}", describe(a, &cur, &nm)); if a.t != AT::Win { cur = a.s; } }
            }
        }
    }
    fn c(&mut self, label: &str, hand: &[&str], expect_turn: i32) { self.check(label, hand, expect_turn, Opts::default()) }
    fn n(&mut self, label: &str, hand: &[&str], expect_turn: i32, necro: bool) { self.check(label, hand, expect_turn, Opts { necro: Some(necro), ..Default::default() }) }
    fn finish(self) {
        println!("{}", if self.fails.is_empty() { "\nall scenarios pass".to_string() } else { format!("\n{} FAILED", self.fails.len()) });
        assert!(self.fails.is_empty(), "{} FAILED:\n  {}", self.fails.len(), self.fails.join("\n  "));
    }
}
fn run(f: impl FnOnce(&mut T) + Send + 'static) {
    big_stack(move || { let mut t = T::new(); f(&mut t); t.finish(); });
}

#[test]
fn rituals_and_untap_spells() {
    run(|t| {
        println!("-- rituals and untap spells");
        t.c("Seething Song: land + Sol Ring is three mana, the Song makes five red", &["Volcanic Island", "Sol Ring", "Seething Song", "Transmogrify"], 2);
        t.c("...without it there are only three", &["Volcanic Island", "Sol Ring", "Rhystic Study", "Transmogrify"], 0);
        t.c("Seething Song makes red only: no blue for Polymorph", &["Badlands", "Sol Ring", "Seething Song", "Polymorph"], 0);
        t.c("Hidden Strings untaps Ancient Tomb and the dual: four mana from two lands", &["Ancient Tomb", "Underground Sea", "Hidden Strings", "Polymorph"], 2);
        t.c("...without it two lands are three mana", &["Ancient Tomb", "Underground Sea", "Rhystic Study", "Polymorph"], 0);
        t.c("Snap does the same (Rograkh is the creature it returns)", &["Ancient Tomb", "Underground Sea", "Snap", "Polymorph"], 2);
        t.c("Twiddle untaps one permanent: Tomb again gives no blue, the dual again is only three", &["Ancient Tomb", "Underground Sea", "Twiddle", "Polymorph"], 0);
        t.c("Twiddle on the land: the land pays for Mana Vault, the Petal for Twiddle, the land untapped gives the red", &["Volcanic Island", "Lotus Petal", "Mana Vault", "Twiddle", "Transmogrify"], 1);
        t.c("Land, Petal, Vault, Monolith and Dramatic Reversal: turn 1", &["Volcanic Island", "Lotus Petal", "Mana Vault", "Grim Monolith", "Dramatic Reversal", "Transmogrify"], 1);
        {
            // mechanical check of the untap itself
            let deck = t.deck();
            let cfg = Cfg::default();
            let mut ctx = make_ctx(&deck, &cfg);
            for &k in &deck.cards { ctx.lib[k as usize] += 1; }
            ctx.not_first = true; ctx.last_turn = 99;
            let kinds: Vec<u8> = ["Underground Sea", "Lotus Petal", "Mana Vault", "Dramatic Reversal"].iter().map(|n| kind_of(&deck, n)).collect();
            let mut s = mk_state(&kinds);
            let step = |s: &mut St, ctx: &mut Ctx, pred: &dyn Fn(&Act) -> bool| {
                let a = expand(s, ctx, 99).into_iter().find(|a| pred(a)).expect("step not available");
                *s = a.s;
            };
            step(&mut s, &mut ctx, &|a| a.t == AT::Start); step(&mut s, &mut ctx, &|a| a.t == AT::Draw); step(&mut s, &mut ctx, &|a| a.k == ROG as i32);
            step(&mut s, &mut ctx, &|a| a.k == PETAL as i32 && a.t == AT::Cast); step(&mut s, &mut ctx, &|a| a.t == AT::Land);
            step(&mut s, &mut ctx, &|a| a.t == AT::Cast && a.k == VAULT as i32); step(&mut s, &mut ctx, &|a| a.t == AT::Mana && a.k == VAULT as i32);
            step(&mut s, &mut ctx, &|a| a.t == AT::Mana && a.k == PETAL as i32);
            let before: i32 = s.pool.iter().sum();
            step(&mut s, &mut ctx, &|a| a.t == AT::Cast && a.k == REVERSAL as i32);
            let vault = s.bf.iter().copied().find(|&c| (c & 255) as u8 == VAULT).unwrap_or(0); // JS: undefined & 256 is 0
            t.ok("Dramatic Reversal costs two and leaves Mana Vault untapped", before == 4 && s.pool.iter().sum::<i32>() == 2 && vault & TAP == 0, "");
        }
    });
}

#[test]
fn lands() {
    run(|t| {
        println!("\n-- lands");
        t.n("Peat Bog enters tapped, then BB: with a second black source Necropotence on turn 2", &["Peat Bog", "Underground Sea", "Necropotence"], 2, true);
        t.c("Saprazzan Skerry UU + Ancient Tomb", &["Saprazzan Skerry", "Ancient Tomb", "Polymorph"], 2);
        t.c("Svyelunite Temple sacrificed for UU + Ancient Tomb", &["Svyelunite Temple", "Ancient Tomb", "Polymorph"], 2);
        t.c("Dwarven Ruins makes red, not blue", &["Dwarven Ruins", "Ancient Tomb", "Polymorph"], 0);
        t.c("Dwarven Ruins sacrificed for RR + Ancient Tomb", &["Dwarven Ruins", "Ancient Tomb", "Transmogrify"], 2);
    });
}

#[test]
fn tutors() {
    run(|t| {
        println!("\n-- tutors");
        t.c("Grim Tutor (1BB) on turn 2, the polymorph on turn 3", &["Underground Sea", "Badlands", "Sol Ring", "Grim Tutor"], 3);
        let no_shadow: Vec<String> = NAMES.iter().filter(|&&n| n != "Shifting Shadow").map(|s| s.to_string()).collect();
        t.check("Infernal Tutor with Lion's Eye Diamond in response (hellbent)", &["Badlands", "Lotus Petal", "Lion's Eye Diamond", "Infernal Tutor"], 1, Opts { necro: Some(true), names: Some(no_shadow), ..Default::default() });
        t.n("...with Shifting Shadow in the list the real win a turn later is preferred to Necropotence", &["Badlands", "Lotus Petal", "Lion's Eye Diamond", "Infernal Tutor"], 2, false);
        t.c("Infernal Tutor with cards in hand finds nothing", &["Badlands", "Underground Sea", "Sol Ring", "Infernal Tutor", "Force of Will"], 0);
        t.n("Personal Tutor puts a sorcery on top: a polymorph, not Necropotence", &["Underground Sea", "Dark Ritual", "Lotus Petal", "Personal Tutor"], 2, false);
        t.c("Lim-Dûl's Vault (UB) on turn 2 sets up turn 3", &["Underground Sea", "Badlands", "Sol Ring", "Lim-Dûl's Vault"], 3);
    });
}

#[test]
fn slow_polymorphs() {
    run(|t| {
        println!("\n-- slow polymorphs");
        t.n("Shifting Shadow on turn 2: Griselbrand in the turn-3 upkeep", &["Volcanic Island", "Sol Ring", "Shifting Shadow"], 3, false);
        t.n("Shifting Shadow on turn 1: turn 2", &["Volcanic Island", "Lotus Petal", "Sol Ring", "Shifting Shadow"], 2, false);
        t.n("Proteus Staff: cast (3) on turn 1, activated ({2}{U}) on turn 2", &["Underground Sea", "Sol Ring", "Lotus Petal", "Proteus Staff"], 2, false);
        t.n("Proteus Staff cast on turn 2, activated on turn 3", &["Underground Sea", "Sol Ring", "Proteus Staff"], 3, false);
        t.c("Proteus Staff needs blue to activate", &["Badlands", "Sol Ring", "Proteus Staff"], 0);
    });
}

/// A game with the given hand whose library has `top` on top (first card first) over forty blanks.
fn card_draw_game(deck: &Deck, verbose: bool, hand: &[&str], top: &[u8], cfg_set: &[(&str, &str)]) -> (Rec, Vec<u8>) {
    let mut cfg = Cfg::default();
    for (k, v) in cfg_set { assert!(cfg.set(k, v), "unknown setting {k}"); }
    let mut ctx = make_ctx(deck, &cfg);
    let mut g = Game::new(deck, &cfg, &mut ctx, Rng::new(5));
    g.ctx.not_first = true;
    g.lib = vec![BLANK_2; 40]; g.bottom = Vec::new(); g.stack = top.iter().rev().copied().collect();
    g.ctx.lib = [0; NK];
    for i in 0..g.lib.len() { let k = g.lib[i]; g.ctx.lib[k as usize] += 1; }
    for i in 0..g.stack.len() { let k = g.stack[i]; g.ctx.lib[k as usize] += 1; }
    let mut rec = Rec::default();
    if verbose { g.log = Some(Vec::new()); }
    let kinds: Vec<u8> = hand.iter().map(|n| kind_of(deck, n)).collect();
    g.play(&kinds, &mut rec);
    if verbose { println!("    {}", g.log.as_ref().unwrap().join("\n    ")); }
    (rec, g.stack.clone())
}

#[test]
fn card_draw() {
    run(|t| {
        println!("\n-- card draw");
        let deck = t.deck();
        let v = t.verbose;
        let (bl, necro) = (BLANK_2, NECRO);
        let game = |hand: &[&str], top: &[u8], cfg: &[(&str, &str)]| card_draw_game(&deck, v, hand, top, cfg);
        let (r, _) = game(&["Underground Sea", "Brainstorm", "Dark Ritual"], &[bl, bl, bl, necro], &[]);
        t.ok("Brainstorm with the land's spare mana on turn 1 finds Necropotence three cards down: cast on turn 2", r.turn == 2 && r.necro, &format!("turn {}", r.turn));
        let (r, _) = game(&["Underground Sea", "Brainstorm", "Dark Ritual"], &[bl, bl, bl, necro], &[("cantrips", "false")]);
        t.ok("...with card draw switched off the hand never gets there", r.turn == 0, "");
        let (r, _) = game(&["Underground Sea", "Ponder", "Dark Ritual"], &[bl, bl, bl, necro], &[]);
        t.ok("Ponder sees three cards and takes the Necropotence", r.turn == 2 && r.necro, &format!("turn {}", r.turn));
        let (r, _) = game(&["Underground Sea", "Preordain", "Dark Ritual"], &[bl, bl, necro], &[]);
        t.ok("Preordain sees two cards and takes the Necropotence", r.turn == 2 && r.necro, &format!("turn {}", r.turn));
        let (r, _) = game(&["Badlands", "Gitaxian Probe", "Dark Ritual"], &[bl, necro], &[]);
        t.ok("Gitaxian Probe is free: Necropotence drawn and cast on turn 1 with the land still floating", r.turn == 1 && r.necro, &format!("turn {}", r.turn));
        let (r, stack) = game(&["Underground Sea", "Ponder", "Dark Ritual"], &[bl, bl, bl, bl, bl, bl], &[]);
        t.ok("Ponder with nothing useful on top shuffles: no known cards are left on top", stack.is_empty() && r.turn == 0, "");
        let (r, _) = game(&["Volcanic Island", "Underground Sea", "Dark Ritual", "Brainstorm", "Griselbrand", "Transmogrify"], &[bl, bl, bl, bl, bl], &[]);
        t.ok("Brainstorm puts a Griselbrand in hand back into the library: the turn-2 polymorph finds him", r.turn == 2 && !r.gris_stuck, &format!("turn {}{}", r.turn, if r.gris_stuck { ", not found" } else { "" }));
        let (r, _) = game(&["Volcanic Island", "Underground Sea", "Dark Ritual", "Brainstorm", "Griselbrand", "Transmogrify"], &[bl, bl, bl, bl, bl], &[("cantrips", "false")]);
        t.ok("...without Brainstorm he stays in hand, and the polymorph is not cast into an empty library", r.turn == 0 && !r.gris_stuck, &format!("turn {}", r.turn));
        let (r, _) = game(&["Underground Sea", "Brainstorm", "Force of Will", "Dark Ritual", "Lotus Petal", "Necropotence"], &[bl, bl, bl, bl, bl], &[]);
        t.ok("Brainstorm is held when it is the blue card Force of Will needs", r.turn == 1 || (r.bk & 1) == 1, &format!("turn {}, backup {}", r.turn, r.bk));
    });
}

#[test]
fn card_draw_from_the_bottomed_cards() {
    run(|t| {
        // Tainted Pact dug into the cards bottomed in the mulligan: the shuffled part is empty, draws come from what is left
        let deck = t.deck();
        let cfg = Cfg::default();
        let mut ctx = make_ctx(&deck, &cfg);
        let kinds: Vec<u8> = ["Badlands", "Gitaxian Probe", "Dark Ritual", "Brainstorm"].iter().map(|n| kind_of(&deck, n)).collect();
        // JS: try { g.play(...) } catch (e) { err = e }: a panic here is the crash the test looks for
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut g = Game::new(&deck, &cfg, &mut ctx, Rng::new(9));
            g.ctx.not_first = true; g.lib = Vec::new(); g.stack = Vec::new(); g.bottom = vec![BLANK_2, NECRO];
            g.ctx.lib = [0; NK];
            for i in 0..g.bottom.len() { let k = g.bottom[i]; g.ctx.lib[k as usize] += 1; }
            let mut rec = Rec::default();
            g.play(&kinds, &mut rec);
            rec
        }));
        let (ok, detail) = match &res {
            Ok(rec) => (rec.turn == 1 && rec.necro, format!("turn {}", rec.turn)),
            Err(e) => (false, e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_else(|| "panic".into())),
        };
        t.ok("card draw with only the bottomed cards left in the library draws them in order (Probe finds Necropotence on turn 1, no crash)", ok, &detail);
    });
}

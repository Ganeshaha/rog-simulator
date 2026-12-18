//! Hand-checked scenarios: each hand has a known fastest guaranteed win-attempt turn.
//! (`cargo test --release --test test_sim -- --nocapture` prints the lines; `SIM_VERBOSE=1` prints every line the
//! planner finds.)
use rogsim::pool::big_stack;
use rogsim::sim::*;
use rogsim::util::Rng;
use std::time::Instant;

fn verbose() -> bool { std::env::var("SIM_VERBOSE").map_or(false, |v| !v.is_empty() && v != "0") }

#[derive(Default, Clone)]
struct Opts {
    risk: Option<i32>,
    necro: Option<bool>,
    not_first: bool,
    show: bool,
    cfg: Vec<(&'static str, &'static str)>,
}
fn o() -> Opts { Opts::default() }
impl Opts {
    fn risk(mut self, r: i32) -> Self { self.risk = Some(r); self }
    fn necro(mut self, n: bool) -> Self { self.necro = Some(n); self }
    fn not_first(mut self, n: bool) -> Self { self.not_first = n; self }
    fn show(mut self) -> Self { self.show = true; self }
    fn cfg(mut self, k: &'static str, v: &'static str) -> Self { self.cfg.push((k, v)); self }
}

struct T {
    a: Deck,
    b: Deck,
    /// deck B with a reanimation package in place of eleven counterspells and answers
    r: Deck,
    /// the polymorph list the card audit was done on (tests/audit_list.txt, a snapshot: the working list may move on)
    l: Deck,
    /// the best list of 2026-12-17 with Deadly Rollick and Jeweled Amulet added (tests/offer_list.txt), for An Offer You Can't Refuse
    o: Deck,
    fails: Vec<String>,
    verbose: bool,
}
impl T {
    fn new() -> T {
        let db = load_cards();
        let root = repo_root();
        let a = load_deck(&root.join("decks").join("rogsi_classic.txt"), &db).unwrap();
        let b = load_deck(&root.join("decks").join("poly_rog.txt"), &db).unwrap();
        let rean = [("Mindbreak Trap", "Entomb"), ("Flusterstorm", "Reanimate"), ("Swan Song", "Animate Dead"), ("Pyroblast", "Shallow Grave"), ("Red Elemental Blast", "Exhume"), ("An Offer You Can't Refuse", "Goryo's Vengeance"), ("Commandeer", "Necromancy"), ("Force of Negation", "Buried Alive"), ("Disrupting Shoal", "Faithless Looting"), ("Chain of Vapor", "Careful Study"), ("Deadly Rollick", "Dance of the Dead"), ("Rhystic Study", "Phyrexian Tower")];
        let names: Vec<String> = b.names.iter().map(|n| rean.iter().find(|(x, _)| x == n).map_or(n.clone(), |(_, y)| y.to_string())).collect();
        let r = deck_from_names(&names, &db).unwrap();
        let l = load_deck(&root.join("tests").join("audit_list.txt"), &db).unwrap();
        let o = load_deck(&root.join("tests").join("offer_list.txt"), &db).unwrap();
        T { a, b, r, l, o, fails: Vec::new(), verbose: verbose() }
    }
    fn deck(&self, key: &str) -> &Deck { if key == "A" { &self.a } else if key == "R" { &self.r } else if key == "L" { &self.l } else if key == "O" { &self.o } else { &self.b } }
    fn setup(&self, deck_key: &str, names: &[&str], opts: &Opts) -> (Ctx, Vec<u8>, Cfg) {
        let mut cfg = Cfg::default();
        for (k, v) in &opts.cfg { assert!(cfg.set(k, v), "unknown setting {k}"); }
        let deck = &self.deck(deck_key).clone().for_cfg(&cfg); // as the game plays it (--breachWin off: the Breach cards are blanks)
        let mut ctx = make_ctx(deck, &cfg);
        for &k in &deck.cards { ctx.lib[k as usize] += 1; }
        let hand: Vec<u8> = names.iter().map(|n| {
            let i = deck.names.iter().position(|x| x == n).unwrap_or_else(|| panic!("{n} not in deck {deck_key}"));
            ctx.lib[deck.cards[i] as usize] -= 1;
            deck.cards[i]
        }).collect();
        ctx.not_first = opts.not_first;
        ctx.gamble_min = cfg.gamble_min; ctx.last_turn = 99; // evaluate hands the way the mulligan decision does
        (ctx, hand, cfg)
    }
    fn fail(&mut self, deck_key: &str, label: &str) { self.fails.push(format!("[{deck_key}] {label}")); }
    fn check(&mut self, label: &str, deck_key: &str, names: &[&str], expect_turn: i32, opts: Opts) {
        let (mut ctx, hand, cfg) = self.setup(deck_key, names, &opts);
        let s0 = mk_state(&hand);
        let t0 = Instant::now();
        let r = find_best(&s0, &mut ctx, cfg.max_turn, cfg.keep_turn);
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        let got = r.as_ref().map_or(0, |r| r.turn);
        let ok = got == expect_turn
            && opts.risk.map_or(true, |x| r.as_ref().is_some_and(|r| r.risk == x))
            && opts.necro.map_or(true, |x| r.as_ref().is_some_and(|r| r.necro == x));
        if !ok { self.fail(deck_key, label); }
        let tail = match &r { Some(r) => format!(" risk {}{}", r.risk, if r.necro { " (Necro)" } else { " (win)" }), None => String::new() };
        println!("{} [{}] {}: expected T{}, got T{}{}  ({:.1} ms, {} nodes)", if ok { "ok  " } else { "FAIL" }, deck_key, label, expect_turn, got, tail, ms, ctx.nodes);
        if let Some(r) = &r { if self.verbose || !ok || opts.show { println!("{}", trace(&r.plan, &s0)); } }
    }
    fn c(&mut self, label: &str, deck_key: &str, names: &[&str], expect_turn: i32) { self.check(label, deck_key, names, expect_turn, o()) }
    /// backup: protection still usable when the attempt is cast
    fn check_bk(&mut self, label: &str, deck_key: &str, names: &[&str], expect_turn: i32, expect_pieces: &str, opts: Opts) {
        let (mut ctx, hand, cfg) = self.setup(deck_key, names, &opts);
        ctx.want_backup = true;
        let s0 = mk_state(&hand);
        let r = find_best(&s0, &mut ctx, cfg.max_turn, cfg.keep_turn);
        let got = r.as_ref().map_or(0, |r| r.turn);
        let pieces = r.as_ref().map_or(String::new(), |r| prot_names(r.last().bk).join(" + "));
        let ok = got == expect_turn && pieces == expect_pieces;
        if !ok { self.fail(deck_key, label); }
        let nb = |p: &str| if p.is_empty() { "no backup".to_string() } else { p.to_string() };
        println!("{} [{}] {}: expected T{} with [{}], got T{} with [{}]", if ok { "ok  " } else { "FAIL" }, deck_key, label, expect_turn, nb(expect_pieces), got, nb(&pieces));
        if let Some(r) = &r { if self.verbose || !ok || opts.show { println!("{}", trace(&r.plan, &s0)); } }
    }
    fn bk(&mut self, label: &str, deck_key: &str, names: &[&str], expect_turn: i32, expect_pieces: &str) { self.check_bk(label, deck_key, names, expect_turn, expect_pieces, o()) }
    fn finish(self) {
        assert!(self.fails.is_empty(), "{} FAILED:\n  {}", self.fails.len(), self.fails.join("\n  "));
    }
}
fn trace(plan: &[Act], s0: &St) -> String {
    let nm = Namer::raw();
    let mut cur = *s0;
    let mut lines = Vec::new();
    for a in plan {
        lines.push(format!("    {}", describe(a, &cur, &nm)));
        if a.t != AT::Win { cur = a.s; }
    }
    lines.join("\n")
}
fn run(f: impl FnOnce(&mut T) + Send + 'static) {
    big_stack(move || { let mut t = T::new(); f(&mut t); t.finish(); });
}

// ---------------- deck A: Necropotence / Ad Nauseam
#[test]
fn deck_a_necropotence_ad_nauseam() {
    run(|t| {
        t.c("land + Dark Ritual + Necro", "A", &["Command Tower", "Dark Ritual", "Necropotence"], 1);
        t.c("two lands + Necro, nothing else (needs a third black source)", "A", &["Command Tower", "Underground Sea", "Necropotence"], 0);
        t.c("three lands + Necro", "A", &["Command Tower", "Underground Sea", "Badlands", "Necropotence"], 3);
        t.c("Volcanic Island cannot make black", "A", &["Volcanic Island", "Dark Ritual", "Necropotence"], 0);
        t.c("2 lands + Dark Ritual + Vampiric Tutor", "A", &["Command Tower", "Underground Sea", "Dark Ritual", "Vampiric Tutor"], 2);
        t.c("1 land + Dark Ritual + Vampiric Tutor (T1 tutor Necro, T2 land untaps for the ritual)", "A", &["Underground Sea", "Dark Ritual", "Vampiric Tutor"], 2);
        t.check("Mystical Tutor cannot find Necro directly: Mystical -> Consultation -> Necro", "A", &["Command Tower", "Underground Sea", "Dark Ritual", "Mystical Tutor"], 2, o().risk(1));
        t.c("land + Petal + LED + Demonic Tutor (LED in response)", "A", &["Badlands", "Lotus Petal", "Lion's Eye Diamond", "Demonic Tutor"], 1);
        t.c("land + Sol Ring + Ad Nauseam + land (T3: 2 lands + ring = 4... needs 5)", "A", &["Underground Sea", "Badlands", "Sol Ring", "Ad Nauseam"], 0);
        t.c("land, land, Mana Vault, Ad Nauseam", "A", &["Underground Sea", "Badlands", "Mana Vault", "Ad Nauseam"], 2);
        t.c("Ancient Tomb + Dark Ritual needs B for the ritual", "A", &["Ancient Tomb", "Dark Ritual", "Necropotence"], 0);
        t.c("Ancient Tomb + Lotus Petal + Dark Ritual + Necro", "A", &["Ancient Tomb", "Lotus Petal", "Dark Ritual", "Necropotence"], 1);
        t.c("Culling the Weak on Rograkh", "A", &["Underground Sea", "Culling the Weak", "Necropotence"], 1);
        t.c("Culling the Weak + Ad Nauseam with one land", "A", &["Underground Sea", "Culling the Weak", "Ad Nauseam", "Badlands"], 2);
        t.c("Mox Amber only makes red with Rograkh", "A", &["Mox Amber", "Underground Sea", "Dark Ritual", "Necropotence"], 1);
        t.c("Mox Amber + Rite of Flame cannot pay BBB", "A", &["Mox Amber", "Rite of Flame", "Necropotence", "Volcanic Island"], 0);
        t.c("Springleaf Drum taps Rograkh", "A", &["Underground Sea", "Springleaf Drum", "Badlands", "Necropotence"], 2);
        t.c("Chrome Mox imprinting a black card", "A", &["Chrome Mox", "Yawgmoth's Will", "Dark Ritual", "Necropotence"], 1);
        t.c("Chrome Mox imprinting a blue card cannot cast Dark Ritual", "A", &["Chrome Mox", "Force of Will", "Dark Ritual", "Necropotence"], 0);
        t.c("Mox Diamond needs a land to discard", "A", &["Mox Diamond", "Dark Ritual", "Necropotence"], 0);
        t.c("Mox Diamond discarding a land", "A", &["Mox Diamond", "Volcanic Island", "Dark Ritual", "Necropotence"], 1);
        t.c("Mox Opal metalcraft with Petal + LED", "A", &["Mox Opal", "Lotus Petal", "Lion's Eye Diamond", "Dark Ritual", "Necropotence"], 1);
        t.c("Mox Opal without metalcraft", "A", &["Mox Opal", "Lotus Petal", "Necropotence"], 0);
        t.c("Beseech bargained (sac Petal after using it? no - need spare fodder)", "A", &["Underground Sea", "Dark Ritual", "Beseech the Mirror", "Sol Ring", "Badlands"], 2);
        t.c("Wishclaw: cast T2, T3 ritual + activate + Necro", "A", &["Underground Sea", "Badlands", "Wishclaw Talisman", "Dark Ritual"], 3);
        t.check("Demonic Consultation counts as risk 1", "A", &["Underground Sea", "Dark Ritual", "Demonic Consultation", "Badlands"], 2, o().risk(1));
        t.check("Gamble from a 3-card keep: resolves into a 3-card hand (67%), still a keep", "A", &["Badlands", "Dark Ritual", "Gamble"], 2, o().risk(2));
        t.check("Gamble is cast before the Petal comes down (4 cards in hand = 75%, not 67%)", "A", &["Badlands", "Lotus Petal", "Dark Ritual", "Gamble"], 1, o().risk(2).not_first(true));
        t.check("Gamble below the odds threshold waits for a fuller hand (threshold set to 4 cards: Gamble on turn 2, cast on turn 3)", "A", &["Badlands", "Dark Ritual", "Gamble"], 3, o().risk(2).cfg("gambleMin", "4"));
        t.check("safe turn 2 (Vampiric) is preferred over a turn-1 Gamble", "A", &["Command Tower", "Gamble", "Dark Ritual", "Simian Spirit Guide", "Springleaf Drum", "Vampiric Tutor", "Daze", "Swan Song"], 2, o().risk(0));
        t.check("Gamble with a full hand (risk 2)", "A", &["Badlands", "Underground Sea", "Dark Ritual", "Gamble", "Force of Will", "Daze", "Swan Song"], 2, o().risk(2));
        t.check("Gemstone Caverns as starting player is just a colourless land", "A", &["Gemstone Caverns", "Dark Ritual", "Necropotence", "Daze"], 0, o().not_first(false));
        t.check("Gemstone Caverns on the draw: pregame land", "A", &["Gemstone Caverns", "Dark Ritual", "Necropotence", "Daze"], 1, o().not_first(true));
        t.check("Caverns + upkeep Vampiric for Dark Ritual -> T1 Necro", "A", &["Gemstone Caverns", "Vampiric Tutor", "Necropotence", "Daze", "Badlands"], 1, o().not_first(true));
        t.check("same hand as starting player: T2", "A", &["Gemstone Caverns", "Vampiric Tutor", "Necropotence", "Daze", "Badlands"], 2, o().not_first(false));
        t.c("City of Traitors + Petal + Necro", "A", &["City of Traitors", "Lotus Petal", "Necropotence"], 0);
        t.c("Rain of Filth: 2 lands -> BBB on T2", "A", &["Underground Sea", "Badlands", "Rain of Filth", "Necropotence"], 2);
        t.c("Simian Spirit Guide cannot help with BBB", "A", &["Underground Sea", "Badlands", "Simian Spirit Guide", "Necropotence"], 0);
        t.c("Simian Spirit Guide pays the generic part of Ad Nauseam", "A", &["Underground Sea", "Badlands", "Simian Spirit Guide", "Sol Ring", "Ad Nauseam"], 2);
        t.c("Jeska's Will: red mana only, one black source is not enough for 3BB", "A", &["Badlands", "Volcanic Island", "Sol Ring", "Jeska's Will", "Ad Nauseam"], 0);
        t.c("Jeska's Will into Ad Nauseam with two black sources", "A", &["Badlands", "Underground Sea", "Lotus Petal", "Sol Ring", "Jeska's Will", "Ad Nauseam"], 2);
        t.c("Flare of Duplication copies Dark Ritual", "A", &["Underground Sea", "Dark Ritual", "Flare of Duplication", "Ad Nauseam"], 1);
        t.c("Imperial Seal T1, Necro T3 off three lands", "A", &["Underground Sea", "Badlands", "Command Tower", "Imperial Seal"], 3);
        t.c("Phyrexian Tower sacrificing Rograkh", "A", &["Phyrexian Tower", "Lotus Petal", "Necropotence"], 1);
        t.c("Paradise Mantle: equip T1, tap Rograkh T2", "A", &["Underground Sea", "Paradise Mantle", "Badlands", "Necropotence"], 2);
        t.c("Geist of Saint Thalia discounts Ad Nauseam", "A", &["Underground Sea", "Lotus Petal", "Geist of Saint Thalia", "Badlands", "Command Tower", "Ad Nauseam"], 3);
        t.c("no win card and no tutor", "A", &["Underground Sea", "Badlands", "Dark Ritual", "Sol Ring", "Mana Vault", "Lotus Petal", "Force of Will"], 0);
    });
}

// ---------------- deck B: polymorph
#[test]
fn deck_b_polymorph() {
    run(|t| {
        t.c("2 lands + Sol Ring + Polymorph", "B", &["Volcanic Island", "Command Tower", "Sol Ring", "Polymorph"], 2);
        t.c("2 lands + Polymorph only", "B", &["Volcanic Island", "Command Tower", "Polymorph"], 0);
        t.c("Griselbrand in hand: a polymorph would find nothing, so the hand has no line", "B", &["Volcanic Island", "Badlands", "Sol Ring", "Polymorph", "Griselbrand"], 0);
        t.check("...unless it can cast Necropotence instead", "B", &["Underground Sea", "Volcanic Island", "Dark Ritual", "Sol Ring", "Necropotence", "Polymorph", "Griselbrand"], 1, o().necro(true));
        t.check("...the same hand without him takes the turn-2 polymorph over the turn-1 Necropotence", "B", &["Underground Sea", "Volcanic Island", "Dark Ritual", "Sol Ring", "Necropotence", "Polymorph", "Mindbreak Trap"], 2, o().necro(false));
        // ---------------- deck R: reanimation (Griselbrand in the graveyard)
        t.c("Entomb + Reanimate off a land and a Lotus Petal", "R", &["Underground Sea", "Lotus Petal", "Entomb", "Reanimate"], 1);
        t.c("Entomb + Reanimate off two lands", "R", &["Underground Sea", "Badlands", "Entomb", "Reanimate"], 2);
        t.c("Entomb with nothing to bring him back", "R", &["Underground Sea", "Badlands", "Entomb"], 0);
        t.c("Reanimate with Griselbrand still in the library", "R", &["Underground Sea", "Badlands", "Reanimate"], 0);
        t.c("Buried Alive + Exhume", "R", &["Underground Sea", "Badlands", "Sol Ring", "Lotus Petal", "Buried Alive", "Exhume"], 2);
        t.c("Vampiric Tutor finds the Reanimate for an Entomb", "R", &["Underground Sea", "Badlands", "Vampiric Tutor", "Entomb"], 2);
        t.c("Mystical Tutor finds the Entomb for a Reanimate", "R", &["Underground Sea", "Badlands", "Mystical Tutor", "Reanimate"], 2);
        t.c("Griselbrand in hand: Faithless Looting discards him, Animate Dead the turn after", "R", &["Badlands", "Volcanic Island", "Faithless Looting", "Animate Dead", "Griselbrand"], 2);
        t.c("...Careful Study does the same, and a Petal makes it turn 1", "R", &["Underground Sea", "Lotus Petal", "Careful Study", "Reanimate", "Griselbrand"], 1);
        t.c("...with no way to discard him the Reanimate is no line", "R", &["Badlands", "Underground Sea", "Reanimate", "Griselbrand"], 0);
        t.c("Griselbrand in hand: Shallow Grave takes no target, so Lion's Eye Diamond discards him in response", "R", &["Badlands", "Underground Sea", "Lion's Eye Diamond", "Shallow Grave", "Griselbrand"], 2);
        t.c("...Reanimate needs its target when it is cast: the Diamond is too late", "R", &["Badlands", "Underground Sea", "Lion's Eye Diamond", "Reanimate", "Griselbrand"], 0);
        t.c("Griselbrand in hand: Demonic Tutor with the Diamond in response discards him and finds Reanimate", "R", &["Badlands", "Underground Sea", "Lion's Eye Diamond", "Demonic Tutor", "Griselbrand"], 2);
        t.c("Dark Ritual + Beseech bargaining a Petal... Petal is needed for mana", "B", &["Underground Sea", "Dark Ritual", "Beseech the Mirror", "Lotus Petal"], 0);
        t.c("Beseech with nothing to bargain is only a tutor: the Polymorph comes to hand and there is no mana left for it", "B", &["Underground Sea", "Badlands", "Dark Ritual", "Beseech the Mirror"], 0);
        t.c("Beseech needs BBB: four mana with one black source is not enough, Sol Ring to bargain or not", "B", &["Volcanic Island", "Command Tower", "Sol Ring", "Beseech the Mirror"], 0);
        t.c("...two black lands and Sol Ring are BB + 2 on turn 2; the third black source on turn 3 makes 1BBB, and the tapped Sol Ring is bargained", "B", &["Underground Sea", "Badlands", "Command Tower", "Sol Ring", "Beseech the Mirror"], 3);
        t.c("Dark Ritual + land + Beseech + spare artifact", "B", &["Underground Sea", "Badlands", "Dark Ritual", "Beseech the Mirror", "Mox Opal"], 2);
        t.c("Guild Artisan T2 precombat, treasures pay back, Transmogrify T3", "B", &["Volcanic Island", "Badlands", "Guild Artisan", "Transmogrify"], 3);
        t.c("Guild Artisan on T1 (land + Petal), Transmogrify T2", "B", &["Volcanic Island", "Lotus Petal", "Guild Artisan", "Badlands", "Transmogrify"], 2);
        t.c("Curse of Opulence T1 -> gold T2 -> 2 lands + gold = 3, not enough", "B", &["Volcanic Island", "Badlands", "Curse of Opulence", "Transmogrify"], 3);
        t.c("Culling the Weak kills the polymorph target (recast Rograkh for 2)", "B", &["Underground Sea", "Culling the Weak", "Polymorph"], 0);
        t.c("Culling the Weak + land: BBBB -> Rograkh again (2) leaves 2", "B", &["Underground Sea", "Volcanic Island", "Culling the Weak", "Polymorph", "Lotus Petal"], 2);
        t.c("Phyrexian Tower sacrificing Rograkh is a loss for a polymorph: BB instead of 1, then 2 to cast him again", "R", &["Phyrexian Tower", "Volcanic Island", "Lotus Petal", "Polymorph"], 0);
        t.c("...the Tower just taps for 1 when that is enough", "R", &["Phyrexian Tower", "Volcanic Island", "Sol Ring", "Polymorph"], 2);
        t.c("...reanimation needs no Rograkh: the Tower's BB is Entomb + Reanimate on turn 1", "R", &["Phyrexian Tower", "Entomb", "Reanimate"], 1);
        t.c("Mystical Tutor finds a polymorph spell (3 mana on T2 is one short)", "B", &["Volcanic Island", "Command Tower", "Mystical Tutor", "Sol Ring"], 3);
        t.c("Mystical Tutor + Mana Vault", "B", &["Volcanic Island", "Command Tower", "Mystical Tutor", "Mana Vault", "Lotus Petal"], 2);
        t.c("Sandstone Needle enters tapped: RR + land is only 3 on T2", "B", &["Sandstone Needle", "Volcanic Island", "Reality Scramble"], 0);
        t.c("Sandstone Needle + Petal", "B", &["Sandstone Needle", "Volcanic Island", "Lotus Petal", "Reality Scramble"], 2);
        t.c("Jeweled Amulet stores a mana from T1", "B", &["Volcanic Island", "Jeweled Amulet", "Badlands", "Lotus Petal", "Transmogrify"], 2);
        t.c("Crystal Vein sacrifice", "B", &["Crystal Vein", "Volcanic Island", "Lotus Petal", "Transmogrify"], 2);
        t.c("Chaos Mutation needs 5 with U and R", "B", &["Volcanic Island", "Command Tower", "Sol Ring", "Chaos Mutation", "Lotus Petal"], 2);
        t.c("Necropotence still counts in deck B by default", "B", &["Underground Sea", "Dark Ritual", "Necropotence"], 1);
        t.check("...but not with bNecro off", "B", &["Underground Sea", "Dark Ritual", "Necropotence"], 0, o().cfg("necro", "false"));
    });
}

// ---------------- the current working list, card by card (each expected turn worked out by hand from the card's text)
/// An Offer You Can't Refuse countering one of our own free spells: U and two cards for two Treasures.
#[test]
fn offer_treasures() {
    let mut t = T::new();
    const OFFER: &str = "An Offer You Can't Refuse";
    let off = || o().cfg("offerTreasure", "false");
    // one land, Petal and Mox Amber are three mana; the Offer turns the land's blue into two Treasures: four, with blue, is Polymorph
    t.c("Offer on Pact of Negation, the Pact pointed at our own Lotus Petal", "O", &["Volcanic Island", "Lotus Petal", "Mox Amber", OFFER, "Pact of Negation", "Polymorph"], 1);
    t.check("...not with the setting off", "O", &["Volcanic Island", "Lotus Petal", "Mox Amber", OFFER, "Pact of Negation", "Polymorph"], 0, off());
    // nothing spare to counter: no turn 1. Countering the Petal still banks turn 1's land mana as Treasures: turn 2 has land + Mox + two
    t.c("Offer on our own Lotus Petal saves the first turn's mana for the second", "O", &["Volcanic Island", "Lotus Petal", "Mox Amber", OFFER, "Polymorph"], 2);
    t.check("...not with the setting off", "O", &["Volcanic Island", "Lotus Petal", "Mox Amber", OFFER, "Polymorph"], 0, off());
    t.c("Offer on our own Lion's Eye Diamond", "O", &["Volcanic Island", "Lotus Petal", "Mox Amber", OFFER, "Lion's Eye Diamond", "Polymorph"], 1);
    t.check("...not with the setting off", "O", &["Volcanic Island", "Lotus Petal", "Mox Amber", OFFER, "Lion's Eye Diamond", "Polymorph"], 0, off());
    t.c("Offer on our own Jeweled Amulet", "O", &["Volcanic Island", "Lotus Petal", "Mox Amber", OFFER, "Jeweled Amulet", "Polymorph"], 1);
    t.c("Offer on our own Paradise Mantle", "O", &["Volcanic Island", "Lotus Petal", "Mox Amber", OFFER, "Paradise Mantle", "Polymorph"], 1);
    t.c("Offer on our own Mox Diamond (no spare land to discard)", "O", &["Volcanic Island", "Lotus Petal", "Mox Amber", OFFER, "Mox Diamond", "Polymorph"], 1);
    t.c("Offer on Deadly Rollick, free with Rograkh in play and pointed at him", "O", &["Volcanic Island", "Lotus Petal", "Mox Amber", OFFER, "Deadly Rollick", "Polymorph"], 1);
    t.check("...not with the setting off", "O", &["Volcanic Island", "Lotus Petal", "Mox Amber", OFFER, "Deadly Rollick", "Polymorph"], 0, off());
    // the land pays for Sol Ring, the Petal's blue for the Offer: Sol Ring's two + two Treasures
    t.c("Offer on Mental Misstep, the Misstep pointed at our own Sol Ring (it costs one)", "O", &["Underground Sea", "Lotus Petal", "Sol Ring", OFFER, "Mental Misstep", "Polymorph"], 1);
    t.c("Offer on Fierce Guardianship, pointed at our own Sol Ring", "O", &["Underground Sea", "Lotus Petal", "Sol Ring", OFFER, "Fierce Guardianship", "Polymorph"], 1);
    t.check("...with the setting off it takes until turn 2", "O", &["Underground Sea", "Lotus Petal", "Sol Ring", OFFER, "Fierce Guardianship", "Polymorph"], 2, off());
    // Ancient Tomb pays for Grim Monolith (CCC), the Petal's blue for the Offer: three + two Treasures is Lukka (3RR)
    t.c("Offer on Pact of Negation, pointed at our own Grim Monolith", "O", &["Ancient Tomb", "Lotus Petal", "Grim Monolith", OFFER, "Pact of Negation", "Lukka, Coppercoat Outcast"], 1);
    t.c("...Mental Misstep cannot be pointed at a spell that costs two", "O", &["Ancient Tomb", "Lotus Petal", "Grim Monolith", OFFER, "Mental Misstep", "Lukka, Coppercoat Outcast"], 0);
    // a hand that wins anyway keeps its counterspells
    t.bk("The Offer and the Pact are not spent when the hand wins without them", "O", &["Ancient Tomb", "Mana Vault", "Lotus Petal", "Polymorph", "Pact of Negation", OFFER], 1, "Pact of Negation");
    t.finish();
}

/// Protection that has to be on the battlefield: Vexing Bauble (a mana spare to sacrifice it) and Conqueror's Flail (equipped).
#[test]
fn bauble_and_flail() {
    let mut t = T::new();
    const BAUBLE_UP: &str = "Vexing Bauble (in play, a mana spare)";
    const FLAIL_UP: &str = "Conqueror's Flail (equipped)";
    // turn 1: Tomb pays for Sol Ring and the Bauble. Turn 2: Island + Tomb + Sol Ring is five: Polymorph and one to sacrifice the Bauble
    t.bk("Vexing Bauble on turn 1, Polymorph on turn 2 with a mana spare", "O", &["Ancient Tomb", "Volcanic Island", "Sol Ring", "Vexing Bauble", "Polymorph"], 2, BAUBLE_UP);
    // two lands and Sol Ring are four on turn 2: with the Bauble out there would be nothing left to sacrifice it, so it stays in hand
    t.bk("...with only four mana on turn 2 the Bauble is not cast", "O", &["Underground Sea", "Volcanic Island", "Sol Ring", "Vexing Bauble", "Polymorph"], 2, "");
    t.bk("...a Lotus Petal cast before the Bauble is the fifth mana", "O", &["Underground Sea", "Volcanic Island", "Sol Ring", "Lotus Petal", "Vexing Bauble", "Polymorph"], 2, BAUBLE_UP);
    t.c("the Bauble never slows the hand down", "O", &["Underground Sea", "Volcanic Island", "Sol Ring", "Vexing Bauble", "Polymorph"], 2);
    { // with the Bauble in play nothing is cast for free
        let (mut ctx, hand, _) = t.setup("O", &["Lotus Petal", "Mox Diamond", "Badlands", "Chrome Mox", "Dark Ritual"], &o());
        let mut s = mk_state(&hand);
        s.ph = 1; s.rog_n = 1; s.bf.push(ROG as u16);
        let free = |acts: &[Act]| acts.iter().filter(|a| a.t == AT::Cast && [PETAL as i32, DIAMOND as i32, CHROME as i32].contains(&a.k)).count();
        let n0 = free(&expand(&s, &mut ctx, 3));
        s.bf.push(BAUBLE as u16);
        let n1 = free(&expand(&s, &mut ctx, 3));
        let ok = n0 > 0 && n1 == 0;
        let label = "Vexing Bauble in play: Lotus Petal, Mox Diamond and Chrome Mox cannot be cast";
        if !ok { t.fail("O", label); }
        println!("{} [O] {}: {} free casts without it, {} with it", if ok { "ok  " } else { "FAIL" }, label, n0, n1);
    }
    // turn 1: land, Sol Ring, the Flail. Turn 2: two lands + Sol Ring pay for Mana Vault, which makes it six: equip and Polymorph
    t.bk("Conqueror's Flail cast on turn 1, equipped on turn 2 before Polymorph", "O", &["Underground Sea", "Volcanic Island", "Sol Ring", "Mana Vault", "Conqueror's Flail", "Polymorph"], 2, FLAIL_UP);
    t.bk("...without the mana to equip it, it protects nothing", "O", &["Underground Sea", "Volcanic Island", "Sol Ring", "Conqueror's Flail", "Polymorph"], 2, "");
    { // the Flail falls off when its creature leaves
        let mut s = mk_state(&[]);
        s.bf.push(ROG as u16 | (2 << 10)); s.bf.push(FLAIL as u16 | (1 << 10));
        remove_perm(&mut s, 0);
        let ok = s.bf.len() == 1 && s.bf[0] == FLAIL as u16;
        let label = "Conqueror's Flail is unattached once its creature is sacrificed";
        if !ok { t.fail("O", label); }
        println!("{} [O] {}", if ok { "ok  " } else { "FAIL" }, label);
    }
    t.finish();
}

#[test]
fn current_list_cards() {
    run(|t| {
        println!("\n-- current list, card by card");
        const POLY3: [&str; 4] = ["Volcanic Island", "Badlands", "Underground Sea", "Polymorph"];
        let with = |c: &'static str| -> Vec<&'static str> { let mut v = POLY3.to_vec(); v.push(c); v };
        t.c("three lands are three mana on turn 3: no Polymorph", "L", &POLY3, 0);
        // ---- Jeweled Amulet: {1},{T} stores one mana and remembers its type; a later turn {T} gives that type back
        t.c("Jeweled Amulet: a mana stored on turn 1 or 2 is the fourth mana on turn 3", "L", &with("Jeweled Amulet"), 3);
        t.c("Jeweled Amulet only moves mana between turns: with two lands it never makes four", "L", &["Volcanic Island", "Badlands", "Jeweled Amulet", "Polymorph"], 0);
        t.c("Jeweled Amulet gives back the type that was put in: black-red lands never make blue", "L", &["Badlands", "Sulfurous Springs", "Blackcleave Cliffs", "Jeweled Amulet", "Polymorph"], 0);
        t.c("...the same hand casts Transmogrify", "L", &["Badlands", "Sulfurous Springs", "Blackcleave Cliffs", "Jeweled Amulet", "Transmogrify"], 3);
        // ---- mana artifacts
        t.c("Springleaf Drum taps Rograkh (summoning sick or not)", "L", &with("Springleaf Drum"), 3);
        t.c("Paradise Mantle: equip {1} on turn 1, Rograkh taps for mana from turn 2", "L", &with("Paradise Mantle"), 3);
        t.c("Mana Vault cast on turn 1 and left untapped: land + 3 on turn 2", "L", &["Mana Vault", "Volcanic Island", "Polymorph"], 2);
        t.c("Grim Monolith costs 2: cast on turn 2, its three mana come on turn 3", "L", &["Grim Monolith", "Volcanic Island", "Badlands", "Polymorph"], 3);
        t.c("Mox Amber with Rograkh in play is red only", "L", &["Mox Amber", "Dark Ritual", "Necropotence"], 0);
        t.c("...red for Rite of Flame", "L", &["Mox Amber", "Rite of Flame", "Volcanic Island", "Lotus Petal", "Transmogrify"], 1);
        t.c("Mox Diamond discards a land", "L", &["Mox Diamond", "Volcanic Island", "Badlands", "Mana Vault", "Polymorph"], 1);
        t.c("...with only one land it is the land or the Diamond", "L", &["Mox Diamond", "Volcanic Island", "Mana Vault", "Polymorph"], 2);
        t.c("Chrome Mox imprinting a blue card is blue", "L", &["Chrome Mox", "Badlands", "Mana Vault", "Polymorph", "Brain Freeze"], 1);
        t.c("...imprinting a red card it is red: no blue for Polymorph", "L", &["Chrome Mox", "Badlands", "Mana Vault", "Polymorph", "Final Fortune"], 0);
        t.c("Wishclaw Talisman: 1B to cast, {1} to use, then the Polymorph", "L", &["Wishclaw Talisman", "Underground Sea", "Volcanic Island", "Sol Ring", "Mana Vault"], 2);
        t.c("Proteus Staff: 3 to cast, {2}{U} to use at sorcery speed", "L", &["Proteus Staff", "Volcanic Island", "Sol Ring", "Mana Vault"], 2);
        // ---- rituals
        t.c("Dark Ritual", "L", &["Dark Ritual", "Underground Sea", "Volcanic Island", "Polymorph"], 2);
        t.c("Cabal Ritual: 1B for BBB (no threshold this early)", "L", &with("Cabal Ritual"), 3);
        t.c("Rite of Flame: R for RR", "L", &with("Rite of Flame"), 3);
        t.c("Desperate Ritual: 1R for RRR", "L", &with("Desperate Ritual"), 3);
        t.c("Pyretic Ritual: 1R for RRR", "L", &with("Pyretic Ritual"), 3);
        t.c("Seething Song: 2R for RRRRR, red only, so no blue is left for Polymorph", "L", &with("Seething Song"), 0);
        t.c("...Transmogrify is fine", "L", &["Volcanic Island", "Badlands", "Underground Sea", "Transmogrify", "Seething Song"], 3);
        t.c("Jeska's Will: 2R for six red (an opponent with six cards)", "L", &["Volcanic Island", "Badlands", "Underground Sea", "Transmogrify", "Jeska's Will"], 3);
        t.c("Strike It Rich: a Treasure on turn 1", "L", &with("Strike It Rich"), 3);
        t.c("Rain of Filth: every land can be sacrificed for B on top of its own mana", "L", &with("Rain of Filth"), 3);
        // ---- tutors
        for tutor in ["Imperial Seal", "Scheming Symmetry", "Personal Tutor"] {
            t.c(&format!("{tutor} on turn 1 puts a polymorph on top; Mana Vault + two lands cast it on turn 2"), "L", &[tutor, "Underground Sea", "Volcanic Island", "Mana Vault", "Lotus Petal"], 2);
        }
        t.c("Demonic Tutor", "L", &["Demonic Tutor", "Underground Sea", "Volcanic Island", "Mana Vault", "Lotus Petal"], 2);
        t.c("Entomb + Reanimate", "L", &["Underground Sea", "Lotus Petal", "Entomb", "Reanimate"], 1);
        // ---- win cards
        t.c("Lukka costs 3RR", "L", &["Lukka, Coppercoat Outcast", "Badlands", "Sulfurous Springs", "Sol Ring"], 0);
        t.c("...Rite of Flame makes the fifth mana", "L", &["Lukka, Coppercoat Outcast", "Badlands", "Sulfurous Springs", "Sol Ring", "Rite of Flame"], 2);
        t.c("Divergent Transformations costs 3R with three opponents", "L", &["Divergent Transformations", "Volcanic Island", "Badlands", "Sol Ring"], 2);
        t.check("...with --divergentStrict it needs a second creature of ours: Silas on turn 2, the spell on turn 3", "L", &["Divergent Transformations", "Volcanic Island", "Badlands", "Sol Ring"], 3, o().cfg("divergentStrict", "true"));
        // ---- lands
        for land in ["Starting Town", "Gemstone Mine", "Tarnished Citadel", "City of Brass", "Mana Confluence", "Command Tower", "Forbidden Orchard", "Thran Quarry", "Glimmervoid",
                     "Darkslick Shores", "Morphic Pool", "Luxury Suite", "Blackcleave Cliffs", "Sulfurous Springs", "Underground River"] {
            t.c(&format!("{land} makes black untapped on turn 1"), "L", &[land, "Dark Ritual", "Necropotence"], 1);
        }
        t.check("Exotic Orchard makes black untapped on turn 1 when an opponent has gone before us", "L", &["Exotic Orchard", "Dark Ritual", "Necropotence"], 1, o().not_first(true));
        t.check("Exotic Orchard makes nothing on turn 1 as the starting player: no opponent has a land yet", "L", &["Exotic Orchard", "Dark Ritual", "Necropotence"], 2, o().not_first(false));
        t.check("Divergent Transformations has no second target on turn 1 as the starting player", "L", &["Divergent Transformations", "Ancient Tomb", "Mana Vault", "Lotus Petal"], 2, o().not_first(false));
        t.check("...and has one (an opponent's creature) when an opponent has gone before us", "L", &["Divergent Transformations", "Ancient Tomb", "Mana Vault", "Lotus Petal"], 1, o().not_first(true));
        t.c("Otawara is blue only", "L", &["Otawara, Soaring City", "Dark Ritual", "Necropotence"], 0);
        t.c("Spire of Industry makes colourless only while we control no artifact", "L", &["Spire of Industry", "Dark Ritual", "Necropotence"], 0);
        t.c("...any colour with one (Mox Amber itself is red only here)", "L", &["Spire of Industry", "Mox Amber", "Dark Ritual", "Necropotence"], 1);
        t.c("...and its colourless mana still counts", "L", &["Spire of Industry", "Volcanic Island", "Ancient Tomb", "Polymorph"], 3);
        t.c("Glimmervoid is sacrificed at end of turn without an artifact: it is the last land played", "L", &["Glimmervoid", "Volcanic Island", "Ancient Tomb", "Polymorph"], 3);
        t.c("...Sol Ring keeps it", "L", &["Glimmervoid", "Volcanic Island", "Sol Ring", "Polymorph"], 2);
        t.c("City of Traitors is sacrificed when another land is played", "L", &["City of Traitors", "Volcanic Island", "Polymorph"], 0);
        t.c("...played second it stays", "L", &["City of Traitors", "Volcanic Island", "Lotus Petal", "Polymorph"], 2);
        t.c("Ancient Tomb", "L", &["Ancient Tomb", "Volcanic Island", "Lotus Petal", "Polymorph"], 2);
        t.check("Gemstone Caverns in the opening hand when not on the play: any colour", "L", &["Gemstone Caverns", "Dark Ritual", "Necropotence", "Brain Freeze"], 1, o().not_first(true));
        t.c("...on the play it is a colourless land", "L", &["Gemstone Caverns", "Dark Ritual", "Necropotence", "Brain Freeze"], 0);
        { // Basalt Monolith is not in the list but is a candidate for it: 3 to cast, taps for CCC, stays tapped
            let db = load_cards();
            let names: Vec<String> = t.l.names.iter().map(|n| if n == "Serum Powder" { "Basalt Monolith".to_string() } else { n.clone() }).collect();
            let deck = deck_from_names(&names, &db).unwrap();
            let cfg = Cfg::default();
            let mut ctx = make_ctx(&deck, &cfg);
            for &k in &deck.cards { ctx.lib[k as usize] += 1; }
            let hand: Vec<u8> = ["Basalt Monolith", "Badlands", "Sulfurous Springs", "Blackcleave Cliffs", "Lotus Petal", "Lukka, Coppercoat Outcast"].iter().map(|n| {
                let k = deck.cards[deck.names.iter().position(|x| x == n).unwrap()];
                ctx.lib[k as usize] -= 1;
                k
            }).collect();
            ctx.not_first = false; ctx.gamble_min = cfg.gamble_min; ctx.last_turn = 99;
            let got = find_best(&mk_state(&hand), &mut ctx, cfg.max_turn, cfg.keep_turn).map_or(0, |r| r.turn);
            let label = "Basalt Monolith cast on turn 2 (two lands + Petal) gives CCC on turn 3: three lands + 3 is Lukka";
            if got != 3 { t.fail("L", label); }
            println!("{} [L] {}: expected T3, got T{}", if got == 3 { "ok  " } else { "FAIL" }, label, got);
        }
        { // Thran Quarry: "At the beginning of your end step, if you control no creatures, sacrifice Thran Quarry."
            let mut s = mk_state(&[]);
            s.ph = 1; s.bf.push(QUARRY as u16);
            let gone = find_perm(&end_turn(&s), QUARRY) < 0;
            s.bf.push(ROG as u16);
            let kept = find_perm(&end_turn(&s), QUARRY) >= 0;
            let ok = gone && kept;
            let label = "Thran Quarry is sacrificed at end of turn with no creature, and stays with Rograkh in play";
            if !ok { t.fail("L", label); }
            println!("{} [L] {}", if ok { "ok  " } else { "FAIL" }, label);
        }
    });
}

// ---------------- colour-requirement audit
#[test]
fn colour_requirements() {
    run(|t| {
        println!("\n-- colour requirements");
        t.check("USER LINE: T1 land + Mystical for Polymorph, T2 land + Mana Vault = 3 colourless + U", "B", &["Volcanic Island", "Command Tower", "Mystical Tutor", "Mana Vault"], 2, o().show());
        t.check("same line, second land is Badlands (blue must come from Volcanic)", "B", &["Volcanic Island", "Badlands", "Mystical Tutor", "Mana Vault"], 2, o().show());
        t.c("same line with Otawara + Ancient Tomb", "B", &["Otawara, Soaring City", "Ancient Tomb", "Mystical Tutor", "Mana Vault"], 2);
        t.c("no blue source: Mystical Tutor is uncastable", "B", &["Badlands", "Blood Crypt", "Mystical Tutor", "Mana Vault"], 0);
        t.c("Polymorph (3U) with four mana but no blue", "B", &["Badlands", "Blood Crypt", "Sol Ring", "Polymorph"], 0);
        t.c("Transmogrify (3R) with the same mana works", "B", &["Badlands", "Blood Crypt", "Sol Ring", "Transmogrify"], 2);
        t.c("Transmogrify with four mana but no red", "B", &["Underground Sea", "Otawara, Soaring City", "Sol Ring", "Transmogrify"], 0);
        t.c("Reality Scramble (2RR) with only one red source", "B", &["Underground Sea", "Volcanic Island", "Sol Ring", "Reality Scramble"], 0);
        t.c("Reality Scramble with two red sources", "B", &["Badlands", "Volcanic Island", "Sol Ring", "Reality Scramble"], 2);
        t.c("Chaos Mutation (3UR): one U/R dual cannot be both colours", "B", &["Volcanic Island", "Ancient Tomb", "Mana Vault", "Chaos Mutation"], 0);
        t.c("Chaos Mutation: Volcanic + Badlands gives U and R", "B", &["Volcanic Island", "Badlands", "Mana Vault", "Chaos Mutation"], 2);
        t.c("Lukka (3RR): Mox Amber (R via Rograkh) + Badlands + Vault is 4 on T1, 5 on T2", "B", &["Mox Amber", "Badlands", "Mana Vault", "Lukka, Coppercoat Outcast"], 2);
        t.c("Lukka: Mox Amber + Underground Sea has only one red", "B", &["Mox Amber", "Underground Sea", "Mana Vault", "Lukka, Coppercoat Outcast"], 0);
        t.c("Dark Ritual mana is black: cannot pay the U in Polymorph", "B", &["Underground Sea", "Dark Ritual", "Polymorph"], 0);
        t.c("Dark Ritual + a second land for the blue", "B", &["Underground Sea", "Volcanic Island", "Dark Ritual", "Polymorph"], 2);
        t.c("Rite of Flame mana is red: cannot pay Polymorph U from a B/R land", "B", &["Badlands", "Blood Crypt", "Rite of Flame", "Lotus Petal", "Polymorph"], 2 /* Petal makes the U */);
        t.c("...and without the Petal it fails", "B", &["Badlands", "Blood Crypt", "Rite of Flame", "Pyretic Ritual", "Polymorph"], 0);
        t.c("Necro (BBB): Underground Sea + Ancient Tomb + Sol Ring is only one black", "A", &["Underground Sea", "Ancient Tomb", "Sol Ring", "Necropotence"], 0);
        t.c("Necro: Jeska's Will red mana does not help", "A", &["Badlands", "Blood Crypt", "Sol Ring", "Jeska's Will", "Necropotence"], 0);
        t.c("Ad Nauseam (3BB): Mana Vault + only one black source", "A", &["Volcanic Island", "Underground Sea", "Mana Vault", "Ad Nauseam"], 0);
        t.c("Ad Nauseam: Mana Vault + two black sources", "A", &["Badlands", "Underground Sea", "Mana Vault", "Ad Nauseam"], 2);
        t.c("Volcanic Island + Petal: one black total cannot pay Vampiric AND Dark Ritual", "A", &["Volcanic Island", "Vampiric Tutor", "Dark Ritual", "Lotus Petal"], 0);
        t.c("LED makes three of ONE colour: fine for Necro", "A", &["Volcanic Island", "Lion's Eye Diamond", "Gamble", "Daze", "Swan Song", "Pyroblast", "Flusterstorm"], 0 /* Gamble + LED = hand is discarded, tutored card is the only card -> always discarded */);
        t.c("Lion's Eye Diamond + Demonic Tutor needs 1B first", "A", &["Volcanic Island", "Lion's Eye Diamond", "Demonic Tutor", "Sol Ring"], 0);
        t.c("Chrome Mox imprinting red pays Transmogrify R (3 mana T1, 4 on T2)", "B", &["Chrome Mox", "Pyroblast", "Underground Sea", "Sol Ring", "Transmogrify"], 2);
        t.c("Chrome Mox imprinting blue cannot pay Transmogrify R", "B", &["Chrome Mox", "Force of Will", "Underground Sea", "Sol Ring", "Transmogrify"], 0);
        t.c("Sorcery-speed top tutor on T1 only: Imperial Seal with one land then needs T2 mana", "B", &["Volcanic Island", "Command Tower", "Imperial Seal", "Mana Vault"], 2);
        t.c("one land + Sol Ring is 3 on T2; the Petal makes it 4 on T3", "B", &["Volcanic Island", "Mystical Tutor", "Sol Ring", "Lotus Petal"], 3);
        t.c("USER LINE as starting hand of four with T1 Mystical forced (no Vault until T2 draw order irrelevant)", "B", &["Steam Vents", "Underground Sea", "Mystical Tutor", "Mana Vault"], 2);
    });
}

// ---------------- Thassa's Oracle combo and win-vs-Necro preference
#[test]
fn oracle_combo_and_necro_vs_win() {
    run(|t| {
        println!("\n-- Oracle combo / Necro vs win");
        t.check("Oracle + Consultation needs UU + B: three lands on T3", "A", &["Underground Sea", "Volcanic Island", "Command Tower", "Thassa's Oracle", "Demonic Consultation"], 3, o().risk(0).necro(false).show());
        t.check("Oracle + Consultation with a Petal: T2", "A", &["Underground Sea", "Volcanic Island", "Lotus Petal", "Thassa's Oracle", "Demonic Consultation"], 2, o().risk(0));
        t.c("Oracle + Tainted Pact costs one more (UU + 1B)", "A", &["Underground Sea", "Volcanic Island", "Lotus Petal", "Thassa's Oracle", "Tainted Pact"], 3);
        t.check("Dark Ritual cannot pay for Oracle (UU); Consultation tutors Necro instead", "A", &["Underground Sea", "Dark Ritual", "Thassa's Oracle", "Demonic Consultation"], 2, o().risk(1).necro(true));
        t.check("...and with Necro not counted there is nothing", "A", &["Underground Sea", "Dark Ritual", "Thassa's Oracle", "Demonic Consultation"], 0, o().cfg("necro", "false"));
        t.check("two B/R lands cannot cast Oracle", "A", &["Badlands", "Blood Crypt", "Lotus Petal", "Thassa's Oracle", "Demonic Consultation"], 0, o().cfg("necro", "false"));
        t.check("Vampiric Tutor for Oracle with Consultation in hand", "A", &["Underground Sea", "Volcanic Island", "Lotus Petal", "Vampiric Tutor", "Demonic Consultation"], 2, o().risk(0).necro(false).show());
        t.check("Mystical Tutor for Consultation with Oracle in hand", "A", &["Underground Sea", "Volcanic Island", "Lotus Petal", "Mystical Tutor", "Thassa's Oracle"], 2, o().risk(0).necro(false));
        t.c("Oracle with no Consultation / Pact / tutor does nothing", "A", &["Underground Sea", "Volcanic Island", "Lotus Petal", "Thassa's Oracle", "Brain Freeze"], 0);
        t.check("Oracle combo switched off", "A", &["Underground Sea", "Volcanic Island", "Lotus Petal", "Thassa's Oracle", "Tainted Pact"], 0, o().cfg("oracle", "false").cfg("necro", "false"));
        t.check("hand can Necro T1 or Ad Nauseam T2: takes the real win", "A", &["Underground Sea", "Badlands", "Dark Ritual", "Necropotence", "Ad Nauseam", "Lotus Petal"], 2, o().necro(false));
        t.check("only Necro makes turn 2: Necro it is", "A", &["Underground Sea", "Dark Ritual", "Necropotence", "Ad Nauseam"], 1, o().necro(true));
        t.check("deck B: Polymorph T2 preferred over Necro T1", "B", &["Underground Sea", "Volcanic Island", "Dark Ritual", "Necropotence", "Polymorph"], 2, o().necro(false));
        t.check("deck B: tutor fetches a polymorph when it makes T2, not Necro", "B", &["Volcanic Island", "Command Tower", "Vampiric Tutor", "Mana Vault"], 2, o().necro(false));
        t.check("deck B: tutor fetches Necro when only Necro makes T2", "B", &["Underground Sea", "Dark Ritual", "Vampiric Tutor"], 2, o().necro(true));
    });
}

// ---------------- findings from the rulings audit
#[test]
fn rulings_audit() {
    run(|t| {
        println!("\n-- rulings audit");
        t.check("Exotic Orchard is treated as a rainbow land once an opponent has had a turn", "A", &["Exotic Orchard", "Dark Ritual", "Necropotence"], 1, o().not_first(true));
        t.check("Fellwar Stone is treated as any colour once an opponent has had a turn", "A", &["Ancient Tomb", "Fellwar Stone", "Dark Ritual", "Necropotence"], 1, o().not_first(true));
        t.check("...and makes nothing on turn 1 as the starting player", "A", &["Ancient Tomb", "Fellwar Stone", "Dark Ritual", "Necropotence"], 2, o().not_first(false));
        t.check("USER LINE: Sandstone Needle T1 (tapped), T2 RR + land + Rite of Flame = Transmogrify", "B", &["Sandstone Needle", "Volcanic Island", "Rite of Flame", "Transmogrify"], 2, o().show());
        t.check("Needle T1, T2 Steam Vents + Sol Ring: RR + CC... blue from Vents for Polymorph", "B", &["Sandstone Needle", "Steam Vents", "Sol Ring", "Polymorph"], 2, o().show());
        t.c("Needle played on T2 instead would be a turn slower: only Needle + one land, 3 mana", "B", &["Sandstone Needle", "Steam Vents", "Polymorph"], 0);
        t.c("Needle + Needle-less comparison: two untapped lands + Rite of Flame is only 3", "B", &["Badlands", "Volcanic Island", "Rite of Flame", "Transmogrify"], 0);
        { // with no guaranteed line, the pilot must still lead with the tapped land
            let deck = &t.b;
            let cfg = Cfg::default();
            let mut ctx = make_ctx(deck, &cfg);
            let mut good = 0;
            const N: u32 = 40;
            let kind = |n: &str| deck.cards[deck.names.iter().position(|x| x == n).unwrap()];
            for i in 0..N {
                let mut g = Game::new(deck, &cfg, &mut ctx, Rng::new(1000 + i));
                g.log = Some(Vec::new());
                let hand: Vec<u8> = ["Sandstone Needle", "Volcanic Island", "Transmogrify", "Force of Will", "Daze", "Swan Song", "Pyroblast"].iter().map(|n| kind(n)).collect();
                for &k in &hand { g.take(k); }
                let mut rec = Rec::default();
                g.play(&hand, &mut rec);
                if g.log.as_ref().unwrap().iter().any(|l| l.starts_with("T1: land NEEDLE")) { good += 1; }
            }
            let label = format!("no guaranteed line: Sandstone Needle is still the turn-1 land drop in {good}/{N} playouts");
            if good != N { t.fail("B", &label); }
            println!("{} [B] {}", if good == N { "ok  " } else { "FAIL" }, label);
        }
    });
}

// ---------------- backup: protection still usable when the attempt is cast
#[test]
fn backup_protection() {
    run(|t| {
        println!("\n-- backup (protection in hand when the attempt is cast)");
        t.bk("Force of Will with a blue card to pitch", "A", &["Command Tower", "Dark Ritual", "Necropotence", "Force of Will", "Swan Song"], 1, "Force of Will");
        t.bk("Force of Will with nothing blue to pitch is not backup", "A", &["Command Tower", "Dark Ritual", "Necropotence", "Force of Will"], 1, "");
        t.bk("Daze needs an Island in play: Command Tower does not count", "A", &["Command Tower", "Dark Ritual", "Necropotence", "Daze"], 1, "");
        t.bk("Daze with Underground Sea in play", "A", &["Underground Sea", "Dark Ritual", "Necropotence", "Daze"], 1, "Daze");
        t.bk("Pact of Negation is always free", "A", &["Command Tower", "Dark Ritual", "Necropotence", "Pact of Negation"], 1, "Pact of Negation");
        t.bk("Fierce Guardianship + Deflecting Swat with Rograkh in play", "B", &["Volcanic Island", "Badlands", "Mana Vault", "Polymorph", "Fierce Guardianship", "Deflecting Swat"], 2, "Fierce Guardianship + Deflecting Swat");
        t.bk("Swat is not free after Rograkh was sacrificed to Culling the Weak", "A", &["Underground Sea", "Culling the Weak", "Necropotence", "Deflecting Swat"], 1, "");
        t.bk("LED in response to the tutor discards the protection too", "A", &["Badlands", "Lotus Petal", "Lion's Eye Diamond", "Demonic Tutor", "Force of Will", "Daze"], 1, "");
        t.bk("one-mana counter only counts when the mana is left: none spare on turn 1 (speed comes first)", "A", &["Underground Sea", "Badlands", "Dark Ritual", "Necropotence", "Flusterstorm"], 1, "");
        t.bk("...a spare Lotus Petal pays for Swan Song", "A", &["Underground Sea", "Lotus Petal", "Dark Ritual", "Necropotence", "Swan Song"], 1, "1-mana blue counter");
        t.bk("Pyroblast: no red mana left after a turn-2 Polymorph off two lands + Sol Ring", "B", &["Volcanic Island", "Badlands", "Sol Ring", "Polymorph", "Pyroblast"], 2, "");
        t.bk("...a spare Lotus Petal pays for it", "B", &["Volcanic Island", "Badlands", "Sol Ring", "Lotus Petal", "Polymorph", "Pyroblast", "Mindbreak Trap"], 2, "Pyroblast/REB");
        t.bk("Chrome Mox: the only blue card has to be imprinted", "B", &["Chrome Mox", "Ancient Tomb", "Badlands", "Polymorph", "Pact of Negation", "Pyroblast"], 2, "");
        t.bk("Chrome Mox imprints Force of Will and keeps Daze (Island in play), not the other way round", "B", &["Chrome Mox", "Ancient Tomb", "Volcanic Island", "Transmogrify", "Daze", "Force of Will"], 2, "Daze");
        t.bk("Chrome Mox imprints the spare card and keeps Pact", "A", &["Chrome Mox", "Ancient Tomb", "Dark Ritual", "Necropotence", "Pact of Negation", "Rain of Filth"], 1, "Pact of Negation");
        t.bk("Defense Grid counts once it is on the battlefield: cast it (2), then Polymorph (4), seven mana on turn 2", "B", &["Volcanic Island", "Command Tower", "Sol Ring", "Mana Vault", "Polymorph", "Defense Grid"], 2, "Defense Grid (in play)");
        t.bk("Defense Grid in hand protects nothing: the four mana on turn 2 are the Polymorph, and turn 1 had only one", "B", &["Volcanic Island", "Command Tower", "Dark Ritual", "Polymorph", "Defense Grid"], 2, "");
        t.bk("Defense Grid is cast on turn 1 with spare mana (Sol Ring), Polymorph on turn 2", "B", &["Volcanic Island", "Command Tower", "Sol Ring", "Polymorph", "Defense Grid"], 2, "Defense Grid (in play)");
        t.bk("Defense Grid is not cast when it would delay the attempt: five mana on turn 1 is the Polymorph now", "B", &["Volcanic Island", "Lotus Petal", "Sol Ring", "Mana Vault", "Polymorph", "Defense Grid"], 1, "");
        t.bk("Mental Misstep is free (Phyrexian mana)", "A", &["Command Tower", "Dark Ritual", "Necropotence", "Mental Misstep"], 1, "Mental Misstep");
        t.bk("Commandeer needs two other blue cards", "A", &["Command Tower", "Dark Ritual", "Necropotence", "Commandeer", "Mystic Remora", "Rhystic Study"], 1, "Commandeer");
        t.check_bk("Gemstone Caverns exiles the blank, not the Force of Will pair", "A", &["Gemstone Caverns", "Dark Ritual", "Necropotence", "Force of Will", "Mystic Remora", "Final Fortune"], 1, "Force of Will", o().not_first(true));
        // waitBackup: an attempt without protection gives way to a protected one on a later turn, up to the turn given
        t.check_bk("waitBackup 2: the turn-1 Necropotence waits a turn so Flusterstorm can be cast", "A", &["Underground Sea", "Badlands", "Dark Ritual", "Necropotence", "Flusterstorm"], 2, "1-mana blue counter", o().cfg("waitBackup", "2"));
        t.check_bk("waitBackup 2 does not wait past turn 2: Polymorph still goes on turn 2 with no red left", "B", &["Volcanic Island", "Badlands", "Command Tower", "Sol Ring", "Polymorph", "Pyroblast"], 2, "", o().cfg("waitBackup", "2"));
        t.check_bk("waitBackup 3: it waits for the third land and keeps red up for Pyroblast", "B", &["Volcanic Island", "Badlands", "Command Tower", "Sol Ring", "Polymorph", "Pyroblast"], 3, "Pyroblast/REB", o().cfg("waitBackup", "3"));
        t.check_bk("waitBackup: nothing to wait for with no protection in hand", "A", &["Underground Sea", "Badlands", "Dark Ritual", "Necropotence"], 1, "", o().cfg("waitBackup", "3"));
        t.check_bk("waitBackup: a line that already has protection is not delayed", "A", &["Command Tower", "Dark Ritual", "Necropotence", "Pact of Negation"], 1, "Pact of Negation", o().cfg("waitBackup", "3"));

        { // Misstep counts in the free tier
            let mut memo = PayMemo::default();
            let ok = bk_level(backup_mask(&mut memo, &[MISSTEP], &[], -1, -1, &[[0, 0, 0, 0, 0, 0, 0, 0]], false, false, 1)) == 2;
            let label = "Mental Misstep alone, no mana, no commander: free backup";
            if !ok { t.fails.push(label.to_string()); }
            println!("{} {}", if ok { "ok  " } else { "FAIL" }, label);
        }
    });
}

// ---------------- brute-force check of the payment routine
/// need = [g,u,b,r]; exhaustive assignment
fn feasible(pool: &Pool, need: &[i32; 4]) -> bool {
    let mut units: Vec<i32> = Vec::new();
    for m in 0..8 { for _ in 0..pool[m] { units.push(m as i32); } }
    let mut pips: Vec<i32> = Vec::new();
    for _ in 0..need[1] { pips.push(1); }
    for _ in 0..need[2] { pips.push(2); }
    for _ in 0..need[3] { pips.push(4); }
    if (units.len() as i32) < pips.len() as i32 + need[0] { return false; }
    let mut used = vec![false; units.len()];
    fn rec(i: usize, units: &[i32], pips: &[i32], used: &mut [bool]) -> bool {
        if i == pips.len() { return true; }
        for j in 0..units.len() {
            if !used[j] && (units[j] & pips[i]) != 0 {
                used[j] = true;
                if rec(i + 1, units, pips, used) { return true; }
                used[j] = false;
            }
        }
        false
    }
    rec(0, &units, &pips, &mut used)
}

#[test]
fn payment_routine_vs_brute_force() {
    big_stack(|| {
        let mut rnd = Rng::new(42);
        let mut memo = PayMemo::default();
        let (mut bad, mut n) = (0, 0);
        for _ in 0..40000 {
            let mut pool: Pool = [0; 8];
            let k = 1 + rnd.below(6);
            for _ in 0..k { pool[rnd.below(8)] += 1; }
            let need = [rnd.below(4) as i32, rnd.below(2) as i32, rnd.below(4) as i32, rnd.below(3) as i32];
            let got = memo.pay(&pool, need[0], need[1], need[2], need[3]);
            let exp = feasible(&pool, &need);
            n += 1;
            if (!got.is_empty()) != exp {
                bad += 1;
                if bad < 5 { println!("PAY MISMATCH {} {} {} {}", pool.iter().map(|v| v.to_string()).collect::<String>(), need.map(|v| v.to_string()).join(","), got.len(), exp); }
            }
            for q in got.iter() {
                let (mut a, mut b) = (0, 0);
                for m in 0..8 { a += pool[m]; b += q[m]; if q[m] < 0 || q[m] > pool[m] { bad += 1; } }
                if a - b != need[0] + need[1] + need[2] + need[3] { bad += 1; }
            }
            // every single follow-up colour that some legal payment leaves available must be available in one of ours
            if exp {
                for c in [1i32, 2, 4] {
                    let mut n2 = need;
                    n2[if c == 1 { 1 } else if c == 2 { 2 } else { 3 }] += 1;
                    let can_after = feasible(&pool, &n2);
                    let ours = got.iter().any(|q| q.iter().enumerate().any(|(m, &v)| v > 0 && (m as i32 & c) != 0));
                    if can_after != ours {
                        bad += 1;
                        if bad < 5 { println!("RESIDUAL MISMATCH {} {} colour {} {} {}", pool.iter().map(|v| v.to_string()).collect::<String>(), need.map(|v| v.to_string()).join(","), c, can_after, ours); }
                    }
                }
            }
        }
        println!("{} payment routine vs brute force on {} random pools/costs ({} mismatches)", if bad != 0 { "FAIL" } else { "ok  " }, n, bad);
        assert_eq!(bad, 0, "payment routine vs brute force on {n} random pools/costs: {bad} mismatches");
    });
}

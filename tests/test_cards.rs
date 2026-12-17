//! Hand-checked scenarios for the cards added for imported tournament lists.
//! (`cargo test --release --test test_cards -- --nocapture` prints the lines; `SIM_VERBOSE=1` prints every line the
//! planner finds.)
use rogsim::pool::big_stack;
use rogsim::sim::*;
use serde_json::json;

const NAMES: [&str; 36] = ["Command Tower", "Underground Sea", "Badlands", "Volcanic Island", "Ancient Tomb", "Mishra's Workshop", "Undercity Sewers", "Talon Gates of Madara",
    "Darkwater Catacombs", "Urza's Saga", "Talisman of Dominance", "Talisman of Indulgence", "Dimir Signet", "Relic of Legends", "Chromatic Star", "Manifold Key",
    "Mana Vault", "Grim Monolith", "Sol Ring", "Lotus Petal", "Lion's Eye Diamond", "Dark Ritual", "Necropotence", "Necrodominance", "Ad Nauseam", "Diabolic Intent",
    "Demonic Tutor", "Tainted Pact", "Wheel of Fortune", "Windfall", "Borne Upon a Wind", "Brain Freeze", "Mystic Remora", "Rhystic Study", "Force of Will", "Dispel"];

fn verbose() -> bool { std::env::var("SIM_VERBOSE").map_or(false, |v| !v.is_empty() && v != "0") }

struct T { db: CardDb, deck: Deck, fails: Vec<String>, verbose: bool }
impl T {
    fn new() -> T {
        let db = load_cards();
        let missing: Vec<&str> = NAMES.iter().copied().filter(|n| !db.contains_key(*n)).collect();
        assert!(missing.is_empty(), "card data missing for: {}\nrun the importer first", missing.join(", "));
        let names: Vec<String> = NAMES.iter().map(|s| s.to_string()).collect();
        let deck = deck_from_names(&names, &db).unwrap();
        T { db, deck, fails: Vec::new(), verbose: verbose() }
    }
    fn check(&mut self, label: &str, hand: &[&str], expect_turn: i32, cfg_set: &[(&str, &str)]) {
        let mut cfg = Cfg::default();
        for (k, v) in cfg_set { assert!(cfg.set(k, v), "unknown setting {k}"); }
        let deck = &self.deck;
        let mut ctx = make_ctx(deck, &cfg);
        for &k in &deck.cards { ctx.lib[k as usize] += 1; }
        let kinds: Vec<u8> = hand.iter().map(|n| {
            let i = deck.names.iter().position(|x| x == n).unwrap_or_else(|| panic!("{n} not in the test deck"));
            ctx.lib[deck.cards[i] as usize] -= 1;
            deck.cards[i]
        }).collect();
        ctx.not_first = true; ctx.gamble_min = cfg.gamble_min; ctx.last_turn = 99;
        let s0 = mk_state(&kinds);
        let r = find_best(&s0, &mut ctx, cfg.max_turn, cfg.keep_turn);
        let got = r.as_ref().map_or(0, |r| r.turn);
        let ok = got == expect_turn;
        if !ok { self.fails.push(label.to_string()); }
        println!("{} {}: expected T{}, got T{}", if ok { "ok  " } else { "FAIL" }, label, expect_turn, got);
        if let Some(r) = &r {
            if self.verbose || !ok {
                let nm = Namer::raw();
                let mut cur = s0;
                for a in &r.plan { println!("    {}", describe(a, &cur, &nm)); if a.t != AT::Win { cur = a.s; } }
            }
        }
    }
    fn c(&mut self, label: &str, hand: &[&str], expect_turn: i32) { self.check(label, hand, expect_turn, &[]) }
    /// classification of cards the simulator has never been told about
    fn cls(&mut self, name: &str, card: &serde_json::Value, want: &str) {
        let c = classify(name, card);
        let ok = c.key == want;
        if !ok { self.fails.push(format!("classify {name}: got {}, want {want}", c.key)); }
        println!("{} classify {}: {} ({}{})", if ok { "ok  " } else { "FAIL" }, name, c.key, c.how, if c.note.is_empty() { String::new() } else { format!(": {}", c.note) });
    }
    fn finish(self) {
        println!("{}", if self.fails.is_empty() { "\nall scenarios pass".to_string() } else { format!("\n{} FAILED", self.fails.len()) });
        assert!(self.fails.is_empty(), "{} FAILED:\n  {}", self.fails.len(), self.fails.join("\n  "));
    }
}

#[test]
fn cards_for_imported_lists() {
    big_stack(|| {
        let mut t = T::new();
        t.c("Necrodominance counts as Necropotence", &["Command Tower", "Dark Ritual", "Necrodominance"], 1);
        t.c("Workshop mana cannot pay for Dark Ritual", &["Mishra's Workshop", "Dark Ritual", "Necropotence"], 0);
        t.c("Workshop pays for Vault and Monolith (3), Petal + Ritual for the black", &["Mishra's Workshop", "Mana Vault", "Grim Monolith", "Lotus Petal", "Dark Ritual", "Ad Nauseam"], 1);
        t.c("Workshop gives three, not four: Sol Ring + Vault + Monolith need one more", &["Mishra's Workshop", "Sol Ring", "Mana Vault", "Grim Monolith", "Lotus Petal", "Dark Ritual", "Ad Nauseam"], 1);
        t.c("Talisman of Dominance is a black source on turn 3", &["Underground Sea", "Badlands", "Talisman of Dominance", "Necropotence"], 3);
        t.c("Dimir Signet needs {1}: two lands + Signet is only BB", &["Underground Sea", "Badlands", "Dimir Signet", "Necropotence"], 0);
        t.c("Undercity Sewers enters tapped", &["Undercity Sewers", "Dark Ritual", "Necropotence"], 2);
        t.c("Talon Gates turns Ancient Tomb mana into black", &["Talon Gates of Madara", "Ancient Tomb", "Dark Ritual", "Necropotence"], 2);
        t.c("Urza's Saga is colourless only", &["Urza's Saga", "Ancient Tomb", "Dark Ritual", "Necropotence"], 0);
        t.c("Chromatic Star filters Tomb mana", &["Ancient Tomb", "Chromatic Star", "Dark Ritual", "Necropotence"], 1);
        t.c("Relic of Legends taps Rograkh for mana", &["Command Tower", "Sol Ring", "Relic of Legends", "Necropotence"], 3);
        t.c("Darkwater Catacombs: {1},T for UB", &["Darkwater Catacombs", "Ancient Tomb", "Dark Ritual", "Necropotence"], 2);
        t.c("Key untaps Mana Vault a turn later", &["Underground Sea", "Mana Vault", "Manifold Key", "Lotus Petal", "Ad Nauseam"], 2);
        t.c("LED in response to Demonic Tutor", &["Badlands", "Lotus Petal", "Lion's Eye Diamond", "Demonic Tutor"], 1);
        t.c("LED in response to Tainted Pact", &["Badlands", "Lotus Petal", "Lion's Eye Diamond", "Tainted Pact"], 1);
        t.c("LED in response to Diabolic Intent (rules allow it)", &["Badlands", "Lotus Petal", "Lion's Eye Diamond", "Diabolic Intent"], 1);
        t.check("...and with that switched off", &["Badlands", "Lotus Petal", "Lion's Eye Diamond", "Diabolic Intent"], 0, &[("intentLED", "false")]);

        t.cls("Darkslick Shores", &json!({ "type_line": "Land", "oracle_text": "This land enters tapped unless you control two or fewer other lands.\n{T}: Add {U} or {B}." }), "LANDG_UB");
        t.cls("Dimir Guildgate", &json!({ "type_line": "Land — Gate", "oracle_text": "This land enters tapped.\n{T}: Add {U} or {B}." }), "LANDT_3");
        t.cls("Swamp", &json!({ "type_line": "Basic Land — Swamp", "oracle_text": "({T}: Add {B}.)" }), "LAND_B");
        t.cls("Thought Vessel", &json!({ "type_line": "Artifact", "mana_cost": "{2}", "oracle_text": "You have no maximum hand size.\n{T}: Add {C}." }), "ROCK_2_0");
        t.cls("Commander's Sphere", &json!({ "type_line": "Artifact", "mana_cost": "{3}", "oracle_text": "{T}: Add one mana of any color in your commander's color identity.\nSacrifice this artifact: Draw a card." }), "ROCK_3_7");
        t.cls("Talisman of Progress", &json!({ "type_line": "Artifact", "mana_cost": "{2}", "oracle_text": "{T}: Add {C}.\n{T}: Add {W} or {U}. This artifact deals 1 damage to you." }), "ROCK_2_1");
        t.cls("Bazaar of Baghdad", &json!({ "type_line": "Land", "oracle_text": "{T}: Draw two cards, then discard three cards." }), "LAND_NIL");
        let rhystic = t.db.get("Rhystic Study").cloned().unwrap();
        t.cls("Rhystic Study", &rhystic, "RHYSTIC"); // a blank unless the what-if setting rhysticDraws is used
        t.finish();
    });
}

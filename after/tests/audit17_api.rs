//! Tests of the after-attempt fixes of research/17_audit_fixes that need functions added by the fixes (so they did not
//! compile against the code of before).
use rogsim_after::necro::*;
use rogsim_after::pod::*;
use rogsim_after::rng::Rng;
use rogsim_after::rules::*;
use rogsim_after::trace::*;
use serde_json::Value;

fn s(v: &[&str]) -> Vec<String> { v.iter().map(|x| x.to_string()).collect() }
fn ids(r: &Rules, names: &[&str]) -> Vec<Id> { names.iter().map(|n| r.id(n).unwrap_or_else(|| panic!("{}", n))).collect() }
fn keep() -> Vec<String> { DEFAULT_KEEP.split(',').map(|s| s.to_string()).collect() }
fn get(res: &[(&'static str, f64)], k: &str) -> f64 { res.iter().find(|x| x.0 == k).map_or(0.0, |x| x.1) }
fn cards() -> Value { serde_json::from_slice(&std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/cards.json")).unwrap()).unwrap() }

// 15. Imperial Seal costs 2 life, Scheming Symmetry none; the engine logs both as "Imperial Seal" (kind SEAL)
#[test]
fn scheming_symmetry_costs_no_life() {
    let c = cards();
    assert!(c["Imperial Seal"]["oracle_text"].as_str().unwrap().contains("You lose 2 life"));
    assert!(!c["Scheming Symmetry"]["oracle_text"].as_str().unwrap().contains("lose"));
    let w = World::new(Trace::parse_text("kind SEAL = Imperial Seal\nkind SEAL = Scheming Symmetry\n"), Config::review());
    let (seal, scheming) = (w.rules.k.seal, w.rules.k.scheming);
    let mut rng = Rng::new(5, 0, 0);
    // Imperial Seal drawn (still in the library, hand or play): the Seal cast was Scheming Symmetry
    assert_eq!(imperial_seals(&w, 1, &[seal], &mut rng), 0);
    assert_eq!(imperial_seals(&w, 1, &[scheming], &mut rng), 1);
    assert_eq!(imperial_seals(&w, 2, &[], &mut rng), 1);
    // neither drawn: one of the two at random
    let n: i32 = (0..4000).map(|_| imperial_seals(&w, 1, &[], &mut rng)).sum();
    assert!((n as f64 / 4000.0 - 0.5).abs() < 0.03, "{}", n);
    // a list with Imperial Seal only
    let w1 = World::new(Trace::parse_text("kind SEAL = Imperial Seal\n"), Config::review());
    assert_eq!(imperial_seals(&w1, 1, &[], &mut rng), 1);
}

// 12c. A Pact of Negation cast for the Necropotence attempt asks {3}{U}{U} at the beginning of the next upkeep: the big
// turn's (research/18_overnight corrected this from the extra turn's upkeep), so it costs both lines five of that turn's mana
#[test]
fn final_fortune_pact_upkeep() {
    let r = Rules::new(Config::review().for_necro(), &[], &s(&["Underground Sea"]), &[]);
    let hand = ids(&r, &["Final Fortune", "Lion's Eye Diamond", "Underworld Breach", "Brain Freeze", "Mnemonic Betrayal"]);
    let lands = |n: usize| vec![r.id("Underground Sea").unwrap(); n];
    // 9 lands: the upkeep pays 5, Final Fortune is paid from the other 4, and the extra turn untaps all 9 (7 for the line)
    assert_eq!(get(&r.necro_core_x(&keep(), false, 3, &[], &hand, &lands(9), false), KEY_WINS), 1.0);
    assert_eq!(get(&r.necro_core_x(&keep(), false, 3, &[], &hand, &lands(9), true), KEY_WINS), 1.0);
    // 6 lands and Dark Ritual: without the Pact, Final Fortune is paid from the lands and Dark Ritual is cast in the extra
    // turn (6 + 2 for the line's 7). With it, the upkeep's 5 leave 1, so Dark Ritual must pay for Final Fortune and the extra
    // turn has only 6: lost when the Pact was cast (PACT_CAST)
    let hand_dr = ids(&r, &["Final Fortune", "Dark Ritual", "Lion's Eye Diamond", "Underworld Breach", "Brain Freeze", "Mnemonic Betrayal"]);
    assert_eq!(get(&r.necro_core_x(&keep(), false, 3, &[], &hand_dr, &lands(6), false), KEY_WINS), 1.0);
    assert_eq!(get(&r.necro_core_x(&keep(), false, 3, &[], &hand_dr, &lands(6), true), KEY_WINS), 1.0 - PACT_CAST);
    // 6 lands without the ritual: 1 left after the upkeep, not 2 for Final Fortune
    let res = r.necro_core_x(&keep(), false, 3, &[], &hand, &lands(6), true);
    assert_eq!(get(&res, KEY_NOMANA), PACT_CAST, "{:?}", res);
    // 4 lands: the upkeep cannot be paid at all: the game is lost when the Pact was cast
    let lots = ids(&r, &["Final Fortune", "Lion's Eye Diamond", "Underworld Breach", "Brain Freeze", "Mnemonic Betrayal"]);
    let res = r.necro_core_x(&keep(), false, 3, &[], &lots, &lands(4), true);
    assert_eq!(get(&res, KEY_WINS), 0.0, "{:?}", res);
    // Borne Upon a Wind wins in the big turn itself, so the upkeep debt hits it too: 12 lands, 2 for Borne and 7 for the
    // line under Necropotence (the Diamond's discard is exiled) leave 3, less than 5
    let hand = ids(&r, &["Borne Upon a Wind", "Lion's Eye Diamond", "Underworld Breach", "Brain Freeze", "Mnemonic Betrayal"]);
    assert_eq!(get(&r.necro_core_x(&keep(), false, 3, &[], &hand, &lands(12), false), KEY_WINS), 1.0);
    assert_eq!(get(&r.necro_core_x(&keep(), false, 3, &[], &hand, &lands(12), true), KEY_WINS), 1.0 - PACT_CAST);
    assert_eq!(get(&r.necro_core_x(&keep(), false, 3, &[], &hand, &lands(14), true), KEY_WINS), 1.0);
}

// 13 (Necropotence model). The creature to sacrifice is Rograkh: without him Diabolic Intent is no tutor for the enabler
#[test]
fn necro_intent_needs_rograkh() {
    let r = Rules::new(Config::review().for_necro(), &s(&["Junk"]), &s(&["Underground Sea"]), &[]);
    let hand = ids(&r, &["Diabolic Intent", "Lion's Eye Diamond", "Underworld Breach", "Brain Freeze", "Mnemonic Betrayal"]);
    let mut lib = vec![r.id("Junk").unwrap(); 36]; lib.push(r.id("Borne Upon a Wind").unwrap());
    let lands = vec![r.id("Underground Sea").unwrap(); 12];
    assert_eq!(r.necro_core(&keep(), false, 3, &lib, &hand, &lands)[0].0, KEY_NOENABLER);
    assert_eq!(get(&r.necro_core(&keep(), true, 3, &lib, &hand, &lands), KEY_WINS), 1.0);
}

// 3 (pod tables). The attempt classes: which one-mana counterspells can target each, from the card types
#[test]
fn class_rules_match_the_cards() {
    let c = cards();
    let type_of = |n: &str| -> String {
        let x = &c[n];
        x["type_line"].as_str().map(|s| s.to_string()).unwrap_or_else(|| x["card_faces"][0]["type_line"].as_str().unwrap().to_string())
    };
    // what each counter can target, read from its text
    let hits = |counter: &str, t: &str| -> bool {
        let o = c[counter]["oracle_text"].as_str().unwrap();
        if o.contains("target noncreature spell") { !t.contains("Creature") }
        else if o.contains("target enchantment, instant, or sorcery spell") { t.contains("Enchantment") || t.contains("Instant") || t.contains("Sorcery") }
        else if o.contains("target instant or sorcery spell") { t.contains("Instant") || t.contains("Sorcery") }
        else { panic!("{}", counter) }
    };
    let counters = [("Swan Song", F_SWAN), ("An Offer You Can't Refuse", F_OFFER), ("Spell Pierce", F_PIERCE), ("Flusterstorm", F_FLUSTER), ("Miscast", F_MISCAST)];
    let spells = [(1, "Necropotence"), (2, "Polymorph"), (2, "Chaos Mutation"), (3, "Transmogrify"), (4, "Divergent Transformations"),
        (5, "Reality Scramble"), (6, "Lukka, Coppercoat Outcast"), (7, "Reanimate"), (8, "Beseech the Mirror"), (9, "Beseech the Mirror"), (10, "Proteus Staff"),
        (13, "Ad Nauseam")];
    for (cls, spell) in spells {
        let t = type_of(spell);
        let rule = class_rule(cls);
        assert!(rule.counter, "{}", spell);
        for (ctr, f) in counters { assert_eq!(rule.paid & f != 0, hits(ctr, &t), "{} ({}) vs {}", spell, t, ctr); }
    }
    // Proteus Staff already in play: only its ability, which no counterspell can target
    let bf = class_rule(11);
    assert!(!bf.counter && bf.paid == 0 && bf.com == 0 && bf.mis == 0 && bf.removal);
    // Reanimate targets the card in the graveyard, not Rograkh; Mental Misstep counters it (mana value 1)
    assert_eq!(c["Reanimate"]["cmc"].as_f64().unwrap(), 1.0);
    assert!(class_rule(7).misstep && !class_rule(7).removal);
    // Beseech the Mirror casting Necropotence: a sorcery spell, no creature involved
    assert!(!class_rule(9).removal && class_rule(9).paid & (F_FLUSTER | F_MISCAST) == (F_FLUSTER | F_MISCAST));
    // research/30_engine_fixes: the typed tables add class 13, Ad Nauseam (an instant: Commandeer, no Misdirection, no blast)
    assert_eq!(CLASS_KEYS.len(), NCLS_T);
    assert_eq!(NCLS + 1, NCLS_T);
    let adn = class_rule(13);
    assert!(adn.counter && !adn.removal && !adn.blast && adn.com == 2 && adn.mis == 0 && !adn.misstep);
}

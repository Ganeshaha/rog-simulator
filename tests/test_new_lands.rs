// research/21_exploration: Blazemire Verge, Blightstep Pathway and Raucous Theater (Scryfall data in data/cards.json) and how
// the simulator takes them (tools/kinds.js): Verge and Pathway untapped B/R lands, Theater a tapped B/R land.
use rogsim::sim::*;

#[test]
fn new_lands_are_classified() {
    let cards = load_cards();
    for (name, key) in [("Blazemire Verge", "LANDG_BR"), ("Blightstep Pathway", "LANDG_BR"), ("Raucous Theater", "LANDT_6")] {
        let info = cards.get(name).unwrap_or_else(|| panic!("{name} not in data/cards.json"));
        let made: Vec<&str> = info["produced_mana"].as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect();
        assert_eq!(made, vec!["B", "R"], "{name}");
        assert!(info["type_line"].as_str().unwrap().starts_with("Land"), "{name}");
        let c = classify(name, info);
        assert_eq!((c.key.as_str(), c.how), (key, "named"), "{name}");
    }
    // the auto rule agrees for the two whose text it can read: Verge's two tap lines, Theater's types and "enters tapped"
    let auto = |name: &str| { let mut i = cards.get(name).unwrap().clone(); i["name"] = "X".into(); classify("Not A Named Card", &i).key };
    assert_eq!(auto("Blazemire Verge"), "LANDG_BR");
    assert_eq!(auto("Raucous Theater"), "LANDT_6");
}

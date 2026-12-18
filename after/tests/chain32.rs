//! research/32_chain_of_vapor: Chain of Vapor after Griselbrand, on the rocks left tapped on the battlefield.
use rogsim_after::rules::*;

fn rules(with_chain: bool) -> Rules {
    let lands: Vec<String> = ["Underground Sea", "Badlands"].iter().map(|s| s.to_string()).collect();
    let names: Vec<String> = if with_chain { vec!["Chain of Vapor".to_string(), "Junk".to_string()] } else { vec!["Junk".to_string()] };
    Rules::new(Config::review(), &names, &lands, &[])
}

#[test]
fn chain_on_rocks_picks_what_nets_mana() {
    assert_eq!(chain_on_rocks(&["VAULT"], 0), (2, 3), "U + 1 for the Vault, 3 back");
    assert_eq!(chain_on_rocks(&["SOLRING"], 3), (0, 0), "a Sol Ring alone only pays Chain back");
    assert_eq!(chain_on_rocks(&["MONOLITH"], 3), (0, 0));
    assert_eq!(chain_on_rocks(&["VAULT", "SOLRING"], 1), (3, 5), "a copy for a land");
    assert_eq!(chain_on_rocks(&["SOLRING", "VAULT"], 0), (2, 3), "no land: the Vault only");
    assert_eq!(chain_on_rocks(&["LED", "RAINBOW"], 2), (0, 0));
    assert_eq!(chain_on_rocks(&[], 2), (0, 0));
}

#[test]
fn chain_is_a_ritual_only_when_drawn_and_listed() {
    let r = rules(true);
    let c = r.chain.unwrap();
    let junk = r.id("Junk").unwrap();
    let pool = Set::from_ids(&[c, junk]);
    // 2 floating: Chain on the Vault makes it 3; without a target, or without the card, nothing changes
    assert_eq!(r.mana_c(&pool, false, 0, false, 2, 0, BODIES_ANY, (2, 3)).0, 3);
    assert_eq!(r.mana_c(&pool, false, 0, false, 1, 0, BODIES_ANY, (2, 3)).0, 1, "cannot pay for it");
    assert_eq!(r.mana_c(&pool, false, 0, false, 2, 0, BODIES_ANY, (0, 0)).0, 2);
    assert_eq!(r.mana_c(&Set::from_ids(&[junk]), false, 0, false, 2, 0, BODIES_ANY, (2, 3)).0, 2);
    assert_eq!(r.mana_b(&pool, false, 0, false, 2, 0, BODIES_ANY).0, 2, "mana_b is the model of before");
    // a trace without the card: no id, never counted
    assert!(rules(false).chain.is_none());
}

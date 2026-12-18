//! research/28_field: the field mode of the pod model (observed TopDeck tables) and the field columns of `rate`.
use rogsim_after::pod::*;
use serde_json::{json, Value};

fn db() -> Value {
    json!({
        "Island": {"type_line": "Basic Land — Island", "oracle_text": "({T}: Add {U}.)", "cmc": 0.0, "colors": []},
        "Swords to Plowshares": {"type_line": "Instant", "oracle_text": "Exile target creature.", "cmc": 1.0, "colors": ["W"]},
        "Force of Will": {"type_line": "Instant", "oracle_text": "Counter target spell.", "cmc": 5.0, "colors": ["U"]},
        "Brainstorm": {"type_line": "Instant", "oracle_text": "Draw three cards.", "cmc": 1.0, "colors": ["U"]}
    })
}
/// names 0 Island, 1 a card without data, 2 Swords, 3 Force of Will, 4 Brainstorm
fn field(tables: Value, swords: u64) -> Value {
    json!({
        "names": ["Island", "Card Without Data", "Swords to Plowshares", "Force of Will", "Brainstorm"],
        "decks": [
            {"cmd": "Somebody", "cards": [[0, 40], [1, 59]]},                       // 99, passive
            {"cmd": "Somebody Else", "cards": [[0, 40], [2, swords], [1, 58 - swords]]},  // 98, removal
            {"cmd": "Kraum, Ludevic's Opus / Tymna the Weaver", "cards": [[0, 40], [3, 4], [4, 54]]}  // 98, free counterspells
        ],
        "tables": tables
    })
}
fn rows(v: &Value, cls: &str, t: &str) -> Vec<(i64, i64, i64, f64)> {
    v["pods"][cls][t].as_array().unwrap().iter().map(|e| (e[0].as_i64().unwrap(), e[1].as_i64().unwrap(), e[2].as_i64().unwrap(), e[3].as_f64().unwrap())).collect()
}

#[test]
fn field_decks_of_98_or_99_cards_and_blank_cards() {
    assert!(Pod::new_field(&db(), &field(json!([[0, 1, 2]]), 10), false).is_ok());
    let mut bad = field(json!([[0, 1, 2]]), 10);
    bad["decks"][0]["cards"] = json!([[0, 40], [1, 57]]);
    let e = Pod::new_field(&db(), &bad, false).err().unwrap();
    assert!(e.contains("97 cards"), "{e}");
    assert!(Pod::new_field(&db(), &field(json!([[0, 1, 5]]), 10), false).is_err(), "a table naming a missing deck");
    let p = Pod::new_field(&db(), &field(json!([[0, 1, 2]]), 10), false).unwrap();
    assert_eq!(p.tables, vec![[0, 1, 2]]);
    assert_eq!(p.decks[0].len(), 99);
    assert_eq!(p.decks[1].len(), 98);
}

#[test]
fn a_passive_table_stops_nothing_and_removal_only_hits_rograkh() {
    let p = Pod::new_field(&db(), &field(json!([[0, 0, 0]]), 10), false).unwrap();
    let out = scenarios(&p, 3000, 7);
    let names: Vec<&str> = out.iter().map(|x| x.0.as_str()).collect();
    assert_eq!(names, vec!["scn_field_removal.json", "scn_field_removal_qlow.json", "scn_field_removal_qhigh.json"]);
    for cls in &CLASS_KEYS[..NCLS] { for t in ["1", "2", "3"] { assert_eq!(rows(&out[0].1, cls, t), vec![(0, 0, 0, 1.0)], "{cls} {t}"); } }

    // three removal decks: Swords stops a polymorph (aimed at Rograkh) but not Animate Dead and the like, nor Necropotence
    let p = Pod::new_field(&db(), &field(json!([[1, 1, 1]]), 30), false).unwrap();
    let v = &scenarios(&p, 3000, 7)[0].1;
    let paid = |cls: &str, t: &str| rows(v, cls, t).iter().map(|r| r.1 as f64 * r.3).sum::<f64>();
    assert!(paid("cls_poly_blue", "2") > 0.5, "{}", paid("cls_poly_blue", "2"));
    assert_eq!(paid("cls_reanimate2", "2"), 0.0);
    assert_eq!(paid("necro", "2"), 0.0);
    assert_eq!(rows(v, "cls_poly_blue", "1").iter().map(|r| r.0).sum::<i64>(), 0, "no free counterspells in these decks");

    // the Blue Farm list's Force of Will counts as before
    let p = Pod::new_field(&db(), &field(json!([[2, 0, 0]]), 10), false).unwrap();
    let v = &scenarios(&p, 3000, 7)[0].1;
    let free: f64 = rows(v, "cls_poly_blue", "1").iter().map(|r| r.0 as f64 * r.3).sum();
    assert!(free > 0.05, "{free}");
}

#[test]
fn field_cycle_and_extra_variant_names() {
    let p = Pod::new_field(&db(), &field(json!([[0, 1, 2], [0, 0, 1]]), 10), true).unwrap();
    assert!(p.extra);
    assert_eq!(scenarios(&p, 1000, 3)[0].0, "scn_field_removal_x.json");
    let c = necro_cycle(&p, 3, 1000, 3);
    assert_eq!(c.trials, 1000);
    // no Oracle in these decks: no race
    assert_eq!(c.race[1][2], 0.0);
}

#[test]
fn flare_counts_as_strong_on_the_big_turn() {
    assert!(rogsim_after::necro::PROT_STRONG.contains(&"Flare of Duplication"));
}

#[test]
fn rate_shows_field_columns_only_when_every_list_has_them() {
    assert_eq!(rogsim_after::rate::shown_pods(&[]), rogsim_after::rate::PODS.to_vec());
    assert_eq!(rogsim_after::rate::OPT_PODS, ["field_removal", "field_removal_x"]);
}


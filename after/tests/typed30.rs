//! research/30_engine_fixes: the typed pod tables (its own test binary: it sets the TYPED switch, which other tests read).
use rogsim_after::pod::*;
use serde_json::{json, Value};

fn db() -> Value {
    json!({
        "Island": {"type_line": "Basic Land — Island", "oracle_text": "({T}: Add {U}.)", "cmc": 0.0, "colors": []}
    })
}

/// research/30_engine_fixes: `scenarios --typed` adds the typed counts to the rows, the Ad Nauseam table and Lavinia's chance;
/// Orcish Bowmasters stays in `paid` for an attempt it stops, and is "held" (h) against Reanimate.
#[test]
fn typed_tables() {
    let mut d = db();
    d["Orcish Bowmasters"] = json!({"type_line": "Creature — Orc Archer", "oracle_text": "Flash", "cmc": 2.0, "colors": ["B"]});
    let f = json!({
        "names": ["Island", "Card Without Data", "Orcish Bowmasters"],
        "decks": [{"cmd": "Somebody", "cards": [[0, 40], [2, 30], [1, 28]]}],
        "tables": [[0, 0, 0]]
    });
    let p = Pod::new_field(&d, &f, false).unwrap();
    TYPED.store(true, std::sync::atomic::Ordering::Relaxed);
    let v = scenarios(&p, 2000, 5)[0].1.clone();
    TYPED.store(false, std::sync::atomic::Ordering::Relaxed);
    assert_eq!(v["typed"], json!(true));
    assert!(v["lavinia"]["3"].as_f64().is_some());
    assert!(v["pods"].get("cls_adn").is_some());
    let e = |cls: &str, i: usize| -> f64 { v["pods"][cls]["3"].as_array().unwrap().iter().map(|r| r[i].as_f64().unwrap() * r[3].as_f64().unwrap()).sum() };
    assert!(e("cls_poly_blue", 5) > 0.5, "Bowmasters among the paid stops of a polymorph");
    assert!(e("cls_poly_blue", 1) >= e("cls_poly_blue", 5));
    assert_eq!(e("cls_reanimate", 5), 0.0);
    assert!(e("cls_reanimate", 6) > 0.5, "held against Reanimate");
    assert_eq!(e("necro", 6) + e("cls_adn", 6), 0.0, "Necropotence and Ad Nauseam draw no cards to Bowmasters");
}

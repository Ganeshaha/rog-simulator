//! Builds results/chart.csv (the data file behind the comparison chart) from the raw counts that
//!   run --games 10005 --seed 777 --chunk 667 --json results/headline.json
//! writes. Dack's figures are the ones printed in results/dack.txt (default rule: keep a guaranteed turn 2; at 4 cards
//! or fewer a guaranteed turn 3 is also a keep).
//! Usage: chart_csv [headline.json]
use rogsim::sim::repo_root;
use rogsim::util::to_fixed;
use serde_json::Value;

fn main() {
    let root = repo_root();
    let src = std::env::args().nth(1).map(std::path::PathBuf::from).unwrap_or_else(|| root.join("results").join("headline.json"));
    let txt = std::fs::read_to_string(&src).unwrap_or_else(|e| { eprintln!("{}: {e}", src.display()); std::process::exit(1) });
    let raw: Value = serde_json::from_str(&txt).expect("headline json");
    let decks = [("A", "classic", "Rogsi Classic"), ("B", "poly", "Poly Rog")];
    let turn_label = |t: usize| match t { 1 => "Turn 1", 2 => "By turn 2", _ => "By turn 3" };
    let cols = ["deck_id", "deck", "by_turn", "turn_label", "attempt_pct", "real_win_pct", "necro_pct", "bk_pct", "bk_win_pct", "bk_necro_pct",
        "bk_free_pct", "bk_paid_pct", "nobk_pct", "games"];
    let mut rows: Vec<String> = vec![cols.join(",")];
    for (key, id, name) in decks {
        let st = &raw[key];
        let n = st["games"].as_f64().expect("games");
        let p = |x: f64| to_fixed(100.0 * x / n, 1);
        let cum = |k: &str, t: usize| -> f64 { (1..=t).map(|i| st[k][i].as_f64().unwrap_or(0.0)).sum() };
        for t in 1..=3 {
            let (att, nec, bk, bk_win, bk_free) = (cum("turn", t), cum("necroT", t), cum("bkAny", t), cum("bkAnyWin", t), cum("bkFree", t));
            rows.push([id.to_string(), name.to_string(), t.to_string(), turn_label(t).to_string(), p(att), p(att - nec), p(nec), p(bk), p(bk_win),
                p(bk - bk_win), p(bk_free), p(bk - bk_free), p(att - bk), n.to_string()].join(","));
        }
    }
    // Dack: six mana with two white available. Backup = Cavern of Souls mana (free) or Silence / Orim's Chant cast first (paid).
    let dack = [[7.5, 0.1, 0.1], [43.1, 3.3, 2.9], [68.6, 6.1, 5.3]];
    for t in 1..=3 {
        let [att, bk, cav] = dack[t - 1];
        let f = |x: f64| to_fixed(x, 1);
        rows.push(["dack".into(), "Dack".into(), t.to_string(), turn_label(t).to_string(), f(att), f(att), String::new(), f(bk), f(bk), String::new(),
            f(cav), f(bk - cav), f(att - bk), "10005".into()].join(","));
    }
    let out = rows.join("\n") + "\n";
    std::fs::write(root.join("results").join("chart.csv"), &out).expect("write chart.csv");
    print!("{out}");
}

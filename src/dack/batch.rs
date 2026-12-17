//! Running many games and printing the report (the shared part of `cli/run_dack.js`).
use super::*;
use crate::util::{locale_int, pad_start, to_fixed, Rng};
use std::collections::BTreeMap;

/// Totals over a batch of games (the JS `st`).
#[derive(Clone, Debug, Default)]
pub struct Stats {
    pub games: u64,
    pub turn: Vec<u64>,
    pub kept: BTreeMap<String, u64>,
    pub kept_plan: u64,
    pub cavern: Vec<u64>,
    pub silence: Vec<u64>,
    pub prot: Vec<u64>,
    pub budget: u64,
    pub fallbacks: u64,
    pub cards: u64,
    pub hoped: u64,
    pub purse: u64,
}
impl Stats {
    pub fn new(cfg: &Cfg) -> Self {
        let n = 6.max(cfg.max_turn as usize + 1);
        Stats { turn: vec![0; n], cavern: vec![0; n], silence: vec![0; n], prot: vec![0; n], ..Default::default() }
    }
    pub fn merge(&mut self, b: &Stats) {
        self.games += b.games;
        for (x, y) in self.turn.iter_mut().zip(&b.turn) { *x += y; }
        for (k, v) in &b.kept { *self.kept.entry(k.clone()).or_insert(0) += v; }
        self.kept_plan += b.kept_plan;
        for (x, y) in self.cavern.iter_mut().zip(&b.cavern) { *x += y; }
        for (x, y) in self.silence.iter_mut().zip(&b.silence) { *x += y; }
        for (x, y) in self.prot.iter_mut().zip(&b.prot) { *x += y; }
        self.budget += b.budget; self.fallbacks += b.fallbacks; self.cards += b.cards; self.hoped += b.hoped; self.purse += b.purse;
    }
}

/// Play `games` games from one random stream seeded with `seed`. The first `trace_n` games are printed in full
/// (through `out`, one call per game).
pub fn run_batch(deck: &Deck, cfg: &Cfg, games: u64, seed: f64, trace_n: u64, mut out: impl FnMut(String)) -> Stats {
    let mut ctx = make_ctx(deck, cfg);
    let mut rng = Rng::from_f64(seed);
    let mut st = Stats::new(cfg);
    for g in 0..games {
        let mut game = Game::new(deck, cfg, &mut ctx, &mut rng);
        if trace_n > 0 && g < trace_n { game.log = Some(Vec::new()); }
        game.ctx.budget_hit = false;
        let r = game.run();
        if let Some(log) = game.log.take() {
            let head = if r.turn != 0 { format!("Dack castable on turn {}", r.turn) } else { format!("not by turn {}", cfg.max_turn) };
            out(format!("--- game {}: {}\n  {}", g + 1, head, log.join("\n  ")));
        }
        st.games += 1; st.turn[r.turn as usize] += 1;
        let kk = if r.mulls == 0 { "7 (first)".to_string() } else if r.mulls == 1 { "7 (free)".to_string() } else { r.kept.to_string() };
        *st.kept.entry(kk).or_insert(0) += 1; st.cards += r.kept as u64;
        if r.kept_plan != 0 { st.kept_plan += 1; }
        if r.turn != 0 {
            let t = r.turn as usize;
            if r.cavern { st.cavern[t] += 1; }
            if r.silence { st.silence[t] += 1; }
            if r.cavern || r.silence { st.prot[t] += 1; }
            if r.hoped { st.hoped += 1; }
        }
        if r.purse != 0 { st.purse += 1; }
        if ctx.budget_hit { st.budget += 1; }
        st.fallbacks += r.fallbacks as u64;
    }
    st
}

fn pct(x: u64, n: u64) -> String { format!("{}%", pad_start(&to_fixed(100.0 * x as f64 / n as f64, 1), 5)) }

/// The report text, line for line what `cli/run_dack.js` prints (without the timing line).
pub fn report(st: &Stats, cfg: &Cfg) -> String {
    let n = st.games;
    let cum = |a: &[u64], t: usize| -> u64 { (1..=t).map(|i| a[i]).sum() };
    let se = |p: f64| to_fixed(100.0 * (p * (1.0 - p) / n as f64).sqrt(), 2);
    let mut o = String::new();
    o += &format!("\n=== Deck C  Dack Fayden, Helping Hand   ({} games)\n", locale_int(n as i64));
    o += "                      Dack castable    |  ...with Cavern of Souls (uncounterable)   ...with Silence / Orim's Chant first   either\n";
    for (lab, t) in [("on turn 1", 1), ("by turn 2", 2), ("by turn 3", 3)] {
        let c = cum(&st.turn, t);
        o += &format!("  {}             {}      |                 {}                                 {}                     {}   (+/- {})\n",
            lab, pct(c, n), pct(cum(&st.cavern, t), n), pct(cum(&st.silence, t), n), pct(cum(&st.prot, t), n), se(c as f64 / n as f64));
    }
    if !cfg.no_mull {
        let order = ["7 (first)", "7 (free)", "6", "5", "4", "3", "2", "1"];
        let parts: Vec<String> = order.iter().filter(|k| st.kept.get(**k).copied().unwrap_or(0) != 0)
            .map(|k| format!("{}: {}", k, pct(st.kept[*k], n).trim())).collect();
        o += &format!("  kept hand:                    {}\n", parts.join("   "));
        o += &format!("  average cards kept:           {}     hands that had a guaranteed line when kept: {}\n", to_fixed(st.cards as f64 / n as f64, 2), pct(st.kept_plan, n).trim());
    } else {
        o += &format!("  opening seven already holds a guaranteed line by turn {}: {}\n", cfg.max_turn, pct(st.kept_plan, n).trim());
    }
    let mut extra: Vec<String> = Vec::new();
    if st.purse != 0 { extra.push(format!("Bucknard's Purse rolled: {} of games", pct(st.purse, n).trim())); }
    if st.hoped != 0 { extra.push(format!("got there on a last-turn Purse roll: {}", pct(st.hoped, n).trim())); }
    if st.budget != 0 { extra.push(format!("search budget hit: {}", st.budget)); }
    if !extra.is_empty() { o += &format!("  notes:                        {}\n", extra.join("; ")); }
    o
}

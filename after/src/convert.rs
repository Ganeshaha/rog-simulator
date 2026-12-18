//! What a resolved Griselbrand does: the sampling loop of convert_review.py / conv.py, run on all cores.
use crate::rng::Rng;
use crate::rules::*;
use crate::trace::*;
use rayon::prelude::*;
use serde_json::{json, Map, Value};

/// the outcome of one position over its samples
#[derive(Clone, Default)]
pub struct PosRes { pub n: u64, pub wins: f64, pub stuck: f64, pub acts: [u64; 6] }

/// one draw: library, hand, battlefield cards from the kinds, as the random part of `sample()` does
pub fn draw_position(w: &World, p: &Position, rng: &mut Rng) -> (Vec<Id>, Vec<Id>, Vec<Option<Id>>) {
    let mut d = Draw::new(w, rng);
    let mut lib = d.take(&p.lib);
    let hand = d.take(&p.hand);
    let out: Vec<Option<Id>> = p.bf.iter().map(|k| k.and_then(|k| d.pop(k))).collect();
    drop(d);
    rng.shuffle(&mut lib);
    (lib, hand, out)
}

pub fn positions(w: &World) -> Vec<Position> { w.trace.games.iter().filter_map(|g| position(w, g)).collect() }

pub fn run_positions(w: &World, pos: &[Position], samples: usize, cap: i32, oracle: bool, seed: u64) -> Vec<PosRes> {
    pos.par_iter().enumerate().map(|(i, p)| {
        let mut r = PosRes::default();
        for s in 0..samples {
            let mut rng = Rng::new(seed, i as u64, s as u64);
            let (lib, hand, out) = draw_position(w, p, &mut rng);
            // research/17_audit_fixes: only Imperial Seal costs life, not Scheming Symmetry (logged under one kind)
            let mut core = p.core.clone();
            if core.seal > 0 {
                let drawn: Vec<Id> = lib.iter().chain(hand.iter()).copied().chain(out.iter().flatten().copied()).collect();
                core.seal = imperial_seals(w, core.seal, &drawn, &mut rng);
            }
            let (win, pc, acts) = w.rules.sample_core(&core, &lib, &hand, &out, cap, oracle);
            r.n += 1; r.wins += win; r.stuck += (1.0 - win) * (pc as i32 as f64); r.acts[acts as usize] += 1;
        }
        r
    }).collect()
}

#[derive(Clone, Default)]
pub struct Tally { pub n: u64, pub wins: f64, pub stuck: f64, pub pos: Vec<(f64, f64)> }   // pos: per-position mean wins / stuck, for the standard error
impl Tally {
    fn add(&mut self, r: &PosRes) {
        self.n += r.n; self.wins += r.wins; self.stuck += r.stuck;
        self.pos.push((r.wins / r.n.max(1) as f64, r.stuck / r.n.max(1) as f64));
    }
    pub fn se(&self) -> (f64, f64) {
        let f = |g: &dyn Fn(&(f64, f64)) -> f64| -> f64 {
            let k = self.pos.len() as f64; if k < 2.0 { return 0.0; }
            let m = self.pos.iter().map(g).sum::<f64>() / k;
            let v = self.pos.iter().map(|x| (g(x) - m).powi(2)).sum::<f64>() / (k - 1.0);
            (v / k).sqrt()
        };
        (f(&|x| x.0), f(&|x| x.1))
    }
}

pub struct ConvertResult {
    pub trace_games: usize, pub samples: usize, pub positions: usize,
    pub attempt_turns: Vec<(i32, u64)>,
    pub gris: Vec<(String, Tally)>,
    pub reanimate: (u64, f64),
}

pub fn convert(w: &World, samples: usize, seed: u64) -> ConvertResult {
    let pos = positions(w);
    let res = run_positions(w, &pos, samples, 5, true, seed);
    let mut gris: Vec<(String, Tally)> = vec![];
    let mut reanimate = (0u64, 0.0f64);
    for (p, r) in pos.iter().zip(&res) {
        // research/21_exploration: Goryo's Vengeance exiles Griselbrand at the end step: no stuck value (--goryo-exile)
        let r0;
        // and Ad Nauseam leaves no Griselbrand in play either (--adn-fix)
        let r = if (w.rules.cfg.goryo_exile && p.goryo) || (w.rules.cfg.adn_fix && p.adn) { r0 = PosRes { stuck: 0.0, ..*r }; &r0 } else { r };
        for key in [format!("T{}", p.turn), "all".to_string()] {
            let i = match gris.iter().position(|x| x.0 == key) { Some(i) => i, None => { gris.push((key, Tally::default())); gris.len() - 1 } };
            gris[i].1.add(r);
        }
        if p.reanimate { reanimate.0 += r.n; reanimate.1 += r.wins; }
    }
    let mut attempt_turns: Vec<(i32, u64)> = vec![];
    for g in &w.trace.games {
        match attempt_turns.iter_mut().find(|x| x.0 == g.turn) { Some(x) => x.1 += 1, None => attempt_turns.push((g.turn, 1)) }
    }
    ConvertResult { trace_games: w.trace.games.len(), samples, positions: pos.len(), attempt_turns, gris, reanimate }
}

impl ConvertResult {
    /// the JSON of conv.py (without the "necro" key), plus "se": the standard error of each mean over positions
    pub fn to_json(&self) -> Value {
        let mut o = Map::new();
        o.insert("trace_games".into(), json!(self.trace_games));
        o.insert("samples".into(), json!(self.samples));
        let mut at = Map::new(); for (t, c) in &self.attempt_turns { at.insert(t.to_string(), json!(c)); }
        o.insert("attempt_turns".into(), Value::Object(at));
        o.insert("positions".into(), json!(self.positions));
        let mut g = Map::new(); let mut se = Map::new();
        for (k, t) in &self.gris {
            g.insert(k.clone(), json!({"n": t.n, "wins": t.wins, "stuck": t.stuck}));
            let (a, b) = t.se(); se.insert(k.clone(), json!({"wins": a, "stuck": b}));
        }
        o.insert("gris".into(), Value::Object(g));
        o.insert("reanimate".into(), json!({"n": self.reanimate.0, "wins": self.reanimate.1}));
        o.insert("se".into(), Value::Object(se));
        Value::Object(o)
    }
}

fn round4(x: f64) -> f64 { format!("{:.4}", x).parse().unwrap() }

/// The output file of convert_review.py itself ({"positions", "samples", "outcomes": {label: {key: {wins, stuck, short}}}}).
/// `all_variants` = the nine-argument form of the Python (five labels); otherwise only "full".
pub fn convert_review_json(w: &World, samples: usize, seed: u64, all_variants: bool) -> (Value, Vec<String>) {
    let pos = positions(w);
    let variants: [(&str, i32, bool); 5] = [("full", 5, true), ("no_oracle_line", 5, false), ("four_activations", 4, true), ("three_activations", 3, true), ("two_activations", 2, true)];
    let mut outcomes = Map::new(); let mut lines = vec![];
    for (label, cap, oracle) in variants.iter().take(if all_variants { 5 } else { 1 }) {
        let res = run_positions(w, &pos, samples, *cap, *oracle, seed);
        let mut tot: Vec<(String, [f64; 2], u64)> = vec![]; let mut acts = [0u64; 6];
        for (p, r) in pos.iter().zip(&res) {
            for key in ["all".to_string(), format!("T{}", p.turn), if p.reanimate { "reanimate".into() } else { "polymorph".into() }] {
                let i = match tot.iter().position(|x| x.0 == key) { Some(i) => i, None => { tot.push((key, [0.0, 0.0], 0)); tot.len() - 1 } };
                tot[i].1[0] += r.wins; tot[i].1[1] += r.stuck; tot[i].2 += r.n;
            }
            for a in 0..6 { acts[a] += r.acts[a]; }
        }
        tot.sort_by(|a, b| a.0.cmp(&b.0));
        let mut m = Map::new();
        let mut line = format!("{:<18}", label);
        for (k, v, n) in &tot {
            let (wn, st, sh) = (v[0] / *n as f64, v[1] / *n as f64, 1.0 - (v[0] + v[1]) / *n as f64);
            m.insert(k.clone(), json!({"wins": round4(wn), "stuck": round4(st), "short": round4(sh)}));
            line += &format!("  {} {:.1}/{:.1}/{:.1}", k, 100.0 * round4(wn), 100.0 * round4(st), 100.0 * round4(sh));
        }
        let total: u64 = acts.iter().sum();
        let mut am = Map::new();
        for (a, c) in acts.iter().enumerate() { if *c > 0 { am.insert(a.to_string(), json!(round4(*c as f64 / total as f64))); } }
        m.insert("activations".into(), Value::Object(am));
        lines.push(line);
        outcomes.insert(label.to_string(), Value::Object(m));
    }
    lines.push("(wins this turn / stuck for mana / short of pieces, %)".into());
    (json!({"positions": pos.len(), "samples": samples, "outcomes": Value::Object(outcomes)}), lines)
}

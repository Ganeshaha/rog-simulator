//! research/25_win_weights: what an attempt is worth to the win rate, for the mulligan.
//!
//!   V(attempt) = P(resolve | class, turn, protection) x P(win | resolved, class, turn) + (1 - P(resolve)) x late
//!
//! the same per-game worth `rogsim-after rate` gives a game (after/src/rate.rs `worth`). The table is generated, not written by
//! hand: `optimize weights --resist <pod table> --after <rogsim-after rate --values file> --out <file>` (P(resolve) from the
//! opponents' pod table exactly as `optimize stats` scores an attempt; P(win | resolved) from the list's conversions: Griselbrand
//! G_t, Necropotence by the turn-cycle model, the natural Breach `after`). The engine loads it with `--winWeights <file>`
//! (`--winWeights false`: off, the mulligans of before).
use super::*;
use serde_json::Value;

/// The table the binaries (run, optimize, lab) use when `--winWeights` is not given (research/25: the new mulligans are the
/// default there). `Cfg::default()` itself stays without weights, so library callers and tests keep the rule of before.
pub const DEFAULT_WW: &str = "research/25_win_weights/ww_3farm_removal.json";
/// Sets the default table on `cfg` when the option was not given and the file exists.
pub fn default_win_weights(cfg: &mut Cfg, given: bool) {
    if given { return; }
    let p = repo_root().join(DEFAULT_WW);
    if p.exists() { cfg.set("winWeights", &p.to_string_lossy()); }
}

/// The kinds of attempt the opponents' model tells apart (see src/bin/optimize.rs CLASS_KEYS).
pub const NCLS: usize = 13;

/// The attempt class of an attempt (optimize's `attempt_class`): which table of the opponents' model applies.
pub fn attempt_class_of(win: i32, beseech: bool, staff_new: bool, breach: bool) -> u32 {
    if breach { return 1; }
    let w = win;
    if w == NECRO as i32 { return if beseech { 9 } else { 1 }; }
    if beseech { return 8; }
    if w == PSTAFF as i32 { return if staff_new { 10 } else { 11 }; }
    if w == LUKKA as i32 { 6 } else if w == REANIMATE as i32 { 7 }
    else if w == ANIMATE as i32 || w == GORYO as i32 || w == NECROMANCY as i32 || w == EXHUME as i32 || w == SHALLOW as i32 { 12 }
    else if w == DIVERGENT as i32 { 4 } else if w == SCRAMBLE as i32 { 5 }
    else if w == POLY as i32 || w == CHAOS as i32 { 2 } else if w == TRANSMOG as i32 { 3 } else { 0 }
}

/// Our protection at the attempt as the opponents' model reads it (optimize's result word, bits 8..15): counterspells that cost
/// two or more or nothing (0..3) | one-mana counterspells and red blasts (0..2) << 2 | Mental Misstep << 4 | Daze << 5 |
/// Vexing Bauble << 6 | Defense Grid or Conqueror's Flail << 7.
/// research/28_field: Flare of Duplication (free or hard cast) is one more of the first kind, as Force of Negation hard cast is.
pub fn prot_cell(bk: Bk) -> usize {
    let strong = (bk & (P_FOW | P_PACT | P_FIERCE | P_SWAT | P_MISDIR | P_CMDR | P_FON | P_SHOAL | P_FLARE | P_FLARE_HARD)).count_ones().min(3) as usize;
    let cheap = (bk & (P_CTRU | P_BLAST)).count_ones() as usize;
    strong | (cheap << 2) | if bk & P_MISSTEP != 0 { 16 } else { 0 } | if bk & P_DAZE != 0 { 32 } else { 0 }
        | if bk & P_BAUBLE != 0 { 64 } else { 0 } | if bk & (P_GRID | P_FLAIL) != 0 { 128 } else { 0 }
}

/// The generated table: P(resolve) by [uncounterable][class][turn][protection cell], and the values after resolving.
#[derive(Clone)]
pub struct WinWeights {
    pub file: String,
    pub r: Vec<f64>,
    pub gris: [f64; 4],
    pub necro: [f64; 4],
    pub breach: f64,
    pub late: f64,
    /// research/26_verify_mull: the chance an opponent has already won before our turn t (index 1..3), from the turn-cycle
    /// model's race chances (`rogsim-after rate --race-before`, written into the table as "before"). An attempt on turn t is
    /// worth (1 - before[t]) of its value. Zeros (a table without "before", as every table before research/26): unchanged.
    pub before: [f64; 4],
}
impl std::fmt::Debug for WinWeights {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "WinWeights({})", self.file) }
}
#[inline]
fn ix(unc: usize, cls: usize, turn: usize, cell: usize) -> usize { ((unc * NCLS + cls) * 4 + turn) * 256 + cell }
impl WinWeights {
    pub fn load(path: &str) -> Result<WinWeights, String> {
        let v: Value = serde_json::from_slice(&std::fs::read(path).map_err(|e| format!("--winWeights {path}: {e}"))?).map_err(|e| format!("--winWeights {path}: {e}"))?;
        let mut w = WinWeights { file: path.to_string(), r: vec![1.0; 2 * NCLS * 4 * 256], gris: [0.0; 4], necro: [0.0; 4], breach: 0.0, late: 0.0, before: [0.0; 4] };
        let num = |x: &Value, what: &str| x.as_f64().ok_or(format!("--winWeights {path}: {what}"));
        for t in 1..=3 { w.gris[t] = num(&v["gris"][t], "gris")?; w.necro[t] = num(&v["necro"][t], "necro")?; }
        w.breach = num(&v["breach"], "breach")?;
        w.late = num(&v["late"], "late")?;
        if let Some(b) = v.get("before").filter(|b| !b.is_null()) {
            for t in 1..=3 { w.before[t] = num(&b[t], "before")?; }
        }
        let r = v["resolve"].as_array().ok_or(format!("--winWeights {path}: no resolve"))?;
        if r.len() != 2 { return Err(format!("--winWeights {path}: resolve needs [normal, uncounterable]")); }
        for unc in 0..2 {
            let rc = r[unc].as_array().filter(|a| a.len() == NCLS).ok_or(format!("--winWeights {path}: resolve[{unc}] needs {NCLS} classes"))?;
            for cls in 0..NCLS { for turn in 1..=3usize {
                let row = rc[cls][turn - 1].as_array().filter(|a| a.len() == 256).ok_or(format!("--winWeights {path}: resolve row {unc}/{cls}/{turn}"))?;
                for c in 0..256 { w.r[ix(unc, cls, turn, c)] = num(&row[c], "resolve")?; }
            } }
        }
        Ok(w)
    }
    /// The chance the attempt resolves.
    pub fn resolve(&self, unc: bool, cls: u32, turn: i32, cell: usize) -> f64 {
        let turn = turn.clamp(1, 3) as usize;
        self.r[ix(unc as usize, (cls as usize).min(NCLS - 1), turn, cell & 255)]
    }
    /// What it is worth once it has resolved.
    pub fn after(&self, cls: u32, breach: bool, turn: i32) -> f64 {
        let t = turn.clamp(1, 3) as usize;
        if breach { self.breach } else if cls == 1 || cls == 9 { self.necro[t] } else { self.gris[t] }
    }
    /// V of an attempt: (1 - before[turn]) x (r x after + (1 - r) x late) (after/src/rate.rs `worth`; before = 0 without
    /// the race discount).
    pub fn value(&self, cls: u32, breach: bool, turn: i32, bk: Bk) -> f64 {
        if turn > 3 { return self.late; }
        let r = self.resolve(bk & P_UNC != 0, cls, turn, prot_cell(bk));
        (1.0 - self.before[turn.clamp(1, 3) as usize]) * (r * self.after(cls, breach, turn) + (1.0 - r) * self.late)
    }
    /// V of a line the planner found from `s0`: the class, turn and protection of its attempt, times the chance its risky
    /// tutors do not fail (as plan_value discounts them), with the failure counted as late.
    pub fn line_value(&self, l: &Line, s0: &St) -> f64 { self.line_value_with(l, s0, 0) }
    /// The same with protection `extra` added to the attempt's own.
    pub fn line_value_with(&self, l: &Line, s0: &St, extra: Bk) -> f64 {
        let a = l.last();
        let turn = line_turn(l, s0);
        let beseech = a.k == BESEECH as i32;
        let win = if beseech { a.x } else { a.k };
        let breach = win == BREACH as i32;
        let staff_new = win == PSTAFF as i32 && l.plan.iter().any(|x| x.t == AT::Cast && x.k == PSTAFF as i32 && x.s.t == turn);
        let cls = attempt_class_of(win, beseech, staff_new, breach);
        let mut ok = 1.0;
        for x in &l.plan {
            if x.t != AT::Tutor { continue; }
            if x.k == CONSULT as i32 { ok *= 0.93; }
            else if x.rk != 0 { ok *= 0.75; }
            else if x.k == GAMBLE as i32 { let h = (x.s.hand.len() as i32 + x.s.unk) as f64; ok *= (h - 1.0) / h; }
        }
        ok * self.value(cls, breach, turn, a.bk | extra) + (1.0 - ok) * self.late
    }
}

/// The turn of a line's attempt: the turn it starts on plus the turns it passes.
pub fn line_turn(l: &Line, s0: &St) -> i32 { s0.t + l.plan.iter().filter(|x| x.t == AT::Pass).count() as i32 }

/// Free protection a draw can add to a kept hand's attempt without mana (see `Game::hand_value`).
pub const P_DRAW_FREE: Bk = P_FOW | P_PACT | P_FIERCE | P_SWAT | P_MISDIR | P_CMDR | P_DAZE | P_MISSTEP;

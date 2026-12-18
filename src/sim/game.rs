//! One game: mulligans, then the plays the planner chooses, drawing real cards from a shuffled library.
use super::*;
use crate::util::{v8_sort, Rng};
use std::collections::{HashMap, HashSet};

/// Protection in a kept hand is judged as if an Island, a commander and spare mana will be there.
const KEPT_BF: [u16; 1] = [DUAL_UB as u16];
const KEPT_POOL: [Pool; 1] = [[0, 0, 0, 0, 0, 0, 0, 3]];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Fail { #[default] None, Consult, PactGris }

/// The chance that an opponent has a creature on our turn 1, 2, 3 (research/10_opponents/scenarios.py, CREATURE; a guess)
pub const OPP_CREATURE: [f64; 4] = [0.0, 0.30, 0.70, 0.90];

/// What happened in a game (the `rec` object of the JavaScript version).
#[derive(Clone, Debug)]
pub struct Rec {
    pub turn: i32,
    pub kept: i32,
    pub mulls: i32,
    pub kept_plan: i32,
    pub win: i32,
    pub beseech: bool,
    pub necro: bool,
    pub gris_stuck: bool,
    pub bk: Bk,
    pub kept_bk: Bk,
    pub fail: Fail,
    pub gamble_miss: bool,
    pub fallbacks: i32,
    pub powder: i32,
    pub kept_wheel: i32,
    /// the same game from the first wheel on, with the wheels left in hand
    pub cf: Option<Box<Rec>>,
    pub wheel_turn: i32,
    pub wheels: i32,
    pub cantrips: i32,
    pub pact_necro: bool,
    /// the attempt is the natural Underworld Breach win (it needs no Griselbrand)
    pub breach: bool,
    /// the attempt is Proteus Staff's ability and the Staff was cast this turn (its artifact spell could be countered);
    /// false for a Staff that was already on the battlefield (the ability cannot be countered)
    pub staff_new: bool,
    /// research/30_engine_fixes (read by optimize with --wordExtra): the attempt turn had a library search before the attempt
    /// (a tutor other than Demonic Consultation / Tainted Pact, Entomb, a fetch land; Beseech the Mirror is one itself), the
    /// lands on our battlefield at the attempt, a spell cast for no mana on the attempt turn, and Scheming Symmetry cast on an
    /// earlier turn (an opponent has had its free tutor)
    pub searched: bool,
    pub lands: i32,
    pub free_spell: bool,
    pub symmetry: bool,
}
impl Default for Rec {
    fn default() -> Self {
        Rec { turn: 0, kept: 7, mulls: 0, kept_plan: 0, win: -1, beseech: false, necro: false, gris_stuck: false, bk: 0, kept_bk: 0, fail: Fail::None,
            gamble_miss: false, fallbacks: 0, powder: 0, kept_wheel: 0, cf: None, wheel_turn: 0, wheels: 0, cantrips: 0, pact_necro: false, breach: false, staff_new: false,
            searched: false, lands: 0, free_spell: false, symmetry: false }
    }
}

/// A mulligan decision: the cards kept and the ones put on the bottom.
struct Keep { keep: Vec<u8>, rest: Vec<u8>, turn: i32, score: i64 }

/// Candidate play of the fallback (no guaranteed line).
struct Cand { steps: Vec<Act>, eval_s: St, removed: Vec<u8>, forced: i32, score: f64 }

/// Test for Tainted Pact's dig (see Game::pact_also).
pub struct PactAlso { pub memo: [i8; NK], pub base: St, pub next: i32, pub careful: bool, pub r: Option<(i32, i32, bool)> }
impl PactAlso {
    fn test(&self, ctx: &mut Ctx, y: u8, turn: i32, risk: i32, no_n: bool) -> bool {
        let (k0, n0, b0) = (ctx.risk, ctx.no_necro, ctx.need_backup);
        let f0 = ctx.fut.take();
        ctx.risk = risk; ctx.no_necro = no_n; ctx.need_backup = 0;
        let mut sy = self.base;
        sy.hand.ins_sorted(y);
        let ok = search(&sy, ctx, turn).is_some();
        ctx.risk = k0; ctx.no_necro = n0; ctx.need_backup = b0; ctx.fut = f0;
        ok
    }
    pub fn check(&mut self, ctx: &mut Ctx, y: u8, after: bool) -> bool {
        let rr = self.r;
        if after { // Griselbrand is gone: Necropotence (or a piece of the natural Breach win) that makes a line by next turn
                   // (or by the turn the plan was for) still counts
            ctx.gris_gone = true;
            let ok = self.test(ctx, y, self.next, rr.map_or(0, |r| r.1), false)
                || rr.is_some_and(|r| r.0 > self.next && self.test(ctx, y, r.0, r.1, false));
            ctx.gris_gone = false;
            return ok;
        }
        if self.memo[y as usize] != 0 { return self.memo[y as usize] > 0; }
        let mut ok = false;
        if !is_blank(y) && IS_WHEEL[y as usize] == 0 && y != GRISEL {
            if let Some(r) = rr { ok = self.test(ctx, y, r.0, r.1, !r.2); }
            if !ok && self.careful && ctx.is_win[y as usize] != 0 { ok = self.test(ctx, y, self.next, rr.map_or(0, |r| r.1), false); }
        }
        self.memo[y as usize] = if ok { 1 } else { -1 };
        ok
    }
}

pub struct Dig { pub got: i32, pub n: usize, pub gris: bool }

pub struct Game<'a> {
    pub deck: &'a Deck,
    pub cfg: &'a Cfg,
    pub ctx: &'a mut Ctx,
    pub rng: Rng,
    pub lib: Vec<u8>,
    pub bottom: Vec<u8>,
    /// known cards on top of the library (put back by Brainstorm or Ponder), the last one is the top card
    pub stack: Vec<u8>,
    pub log: Option<Vec<String>>,
    /// how game logs name a card kind
    pub namer: Namer,
    pub no_wheel: bool,
    /// the turn Proteus Staff was cast (0: not yet)
    pub staff_turn: i32,
    /// research/30_engine_fixes: the last turn with a library search, with a spell cast for no mana, and the first with Scheming Symmetry (0: none)
    pub search_turn: i32,
    pub free_turn: i32,
    pub sym_turn: i32,
    /// with win weights: V of the hand kept and the value of mulliganing again (for the log)
    pub kept_v: Option<(f64, f64)>,
}

impl<'a> Game<'a> {
    pub fn new(deck: &'a Deck, cfg: &'a Cfg, ctx: &'a mut Ctx, mut rng: Rng) -> Game<'a> {
        let lib = deck.cards.clone();
        ctx.lib = [0; NK];
        for &k in &lib { ctx.lib[k as usize] += 1; }
        ctx.not_first = rng.next() >= cfg.p_first;
        // the first of our turns with an opposing creature (Divergent Transformations' second target), drawn on a stream of its own
        ctx.opp_cre_turn = if !cfg.divergent_odds { if ctx.not_first { 1 } else { 2 } } else {
            let u = rng.fork(0x0D1F_E2E7).next();
            (1..=3).find(|&t| !(t == 1 && !ctx.not_first) && u < OPP_CREATURE[t as usize]).unwrap_or(99)
        };
        ctx.fut = None;
        ctx.gris_gone = false;
        ctx.has_cantrip = cfg.cantrips && (CANTRIPS.iter().any(|&k| ctx.has[k as usize] != 0)
            || (cfg.remora_draws > 0 && ctx.has[REMORA as usize] != 0) || (cfg.rhystic_draws > 0 && ctx.has[RHYSTIC as usize] != 0));
        Game { deck, cfg, ctx, rng, lib, bottom: Vec::new(), stack: Vec::new(), log: None, namer: Namer::raw(), no_wheel: false, staff_turn: 0, search_turn: 0, free_turn: 0, sym_turn: 0, kept_v: None }
    }
    fn n(&self, k: i32) -> String { self.namer.name(k) }
    fn logp(&mut self, line: String) { if let Some(l) = &mut self.log { l.push(line); } }

    fn draw_random(&mut self) -> u8 {
        let i = self.rng.below(self.lib.len());
        let k = self.lib[i];
        let last = self.lib.len() - 1;
        self.lib[i] = self.lib[last];
        self.lib.pop();
        self.ctx.lib[k as usize] -= 1;
        k
    }
    fn put_back(&mut self, cards: &[u8]) { for &k in cards { self.lib.push(k); self.ctx.lib[k as usize] += 1; } }
    fn to_bottom(&mut self, cards: &[u8]) { for &k in cards { self.bottom.push(k); self.ctx.lib[k as usize] += 1; } }
    fn shuffle(&mut self) {
        if !self.bottom.is_empty() || !self.stack.is_empty() {
            let b = std::mem::take(&mut self.bottom);
            let s = std::mem::take(&mut self.stack);
            self.lib.extend(b);
            self.lib.extend(s);
        }
    }
    /// The next card of the library: a known one on top first, then the shuffled part, then the cards bottomed in the
    /// mulligan (only reached after Tainted Pact or Consultation dug into them). -1 when the library is empty.
    fn draw_real(&mut self) -> i32 {
        if let Some(k) = self.stack.pop() { self.ctx.lib[k as usize] -= 1; return k as i32; }
        if !self.lib.is_empty() { return self.draw_random() as i32; }
        if !self.bottom.is_empty() { let k = self.bottom.remove(0); self.ctx.lib[k as usize] -= 1; return k as i32; }
        -1
    }
    fn lib_size(&self) -> usize { self.lib.len() + self.stack.len() + self.bottom.len() }
    fn to_stack(&mut self, cards: &[u8]) { for &k in cards { self.stack.push(k); self.ctx.lib[k as usize] += 1; } }
    pub fn take(&mut self, k: u8) {
        if let Some(i) = self.lib.iter().position(|&x| x == k) {
            let last = self.lib.len() - 1;
            self.lib[i] = self.lib[last];
            self.lib.pop();
        } else if let Some(i) = self.bottom.iter().position(|&x| x == k) {
            self.bottom.remove(i);
        } else {
            match self.stack.iter().position(|&x| x == k) {
                Some(i) => { self.stack.remove(i); }
                None => panic!("take: {} not in library", KN[k as usize]),
            }
        }
        self.ctx.lib[k as usize] -= 1;
    }
    /// Demonic Consultation or Tainted Pact cast as a tutor for a card of kind x. Neither shuffles, and every card above the one
    /// taken is exiled. The library is the shuffled part in a random order with the cards bottomed in the mulligan underneath.
    ///   Consultation names one card: the top six are exiled first, and if the named card is among them the rest of the library
    ///   follows (got = -1).
    ///   Tainted Pact stops at the first card it is happy with: one of kind x, or one that `also` accepts.
    ///   In a list that only wins through Griselbrand, once he has been exiled the polymorphs are dead: the dig then only
    ///   stops at a Necropotence that `also` accepts afterwards, and if there is none the whole library is exiled (got = -1).
    pub fn dig(&mut self, k: u8, x: u8, mut also: Option<&mut PactAlso>) -> Dig {
        let mut top = self.lib.clone();
        let mut i = top.len();
        while i > 1 {
            i -= 1;
            let j = self.rng.below(i + 1);
            top.swap(i, j);
        }
        let mut order: Vec<u8> = self.stack.iter().rev().copied().collect();
        order.extend_from_slice(&top);
        order.extend_from_slice(&self.bottom);
        let n_top = order.len() - self.bottom.len();
        self.stack.clear();
        let mut j: i32 = -1;
        if k == CONSULT {
            let at: Vec<usize> = (0..order.len()).filter(|&i| order[i] == x).collect();
            j = at[self.rng.below(at.len())] as i32;
            if j < 6 { return Dig { got: -1, n: order.len(), gris: false }; }
        } else {
            let mut gone = false;
            for i in 0..order.len() {
                let y = order[i];
                if y == GRISEL && self.ctx.gris_only { gone = true; continue; }
                let hit = if gone {
                    (y == NECRO || (self.ctx.breach && breach_piece(y))) && match also.as_deref_mut() { Some(a) => a.check(self.ctx, y, true), None => false }
                } else {
                    y == x || match also.as_deref_mut() { Some(a) => a.check(self.ctx, y, false), None => false }
                };
                if hit { j = i as i32; break; }
            }
            if j < 0 {
                for &y in &order { self.ctx.lib[y as usize] -= 1; }
                self.lib.clear();
                self.bottom.clear();
                return Dig { got: -1, n: order.len(), gris: gone };
            }
        }
        let j = j as usize;
        if self.cfg.dig_log && self.log.is_some() {
            let names: Vec<String> = order[..j].iter().map(|&y| self.n(y as i32)).collect();
            self.logp(format!("   dig exiles: {}", names.join("; ")));
        }
        let mut gris = false;
        for i in 0..=j {
            self.ctx.lib[order[i] as usize] -= 1;
            if i < j && order[i] == GRISEL { gris = true; }
        }
        let cut = (j + 1).max(n_top);
        self.lib = order[j + 1..cut].to_vec();
        self.bottom = order[cut..].to_vec();
        Dig { got: order[j] as i32, n: j, gris }
    }
    /// Tainted Pact was cast to find x for the line `r`. The player sees each card on the way down and may stop at any of them.
    /// A card is taken when the hand with it instead of x still has a sure line that is no later, no riskier, and a real win
    /// if the plan was a real win. In a list whose only way to win is Griselbrand, the dig also stops at any win card that can
    /// be cast by next turn: Necropotence a turn later is better than digging past it.
    fn pact_also(&self, s: &St, x: u8, r: Option<&Line>) -> Option<PactAlso> {
        let mut base = *s;
        rm_hand(&mut base, x);
        let next = self.cfg.max_turn.min(s.t + 1);
        let careful = self.ctx.gris_only && self.ctx.lib[GRISEL as usize] > 0;
        if r.is_none() && !careful { return None; }
        Some(PactAlso { memo: [0; NK], base, next, careful, r: r.map(|r| (r.turn, r.risk, r.necro)) })
    }
    pub fn eval_hand(&mut self, cards: &[u8], max_turn: i32) -> Option<Line> {
        let ctx = &mut *self.ctx;
        ctx.fut = None; ctx.max_risk = self.cfg.keep_risk; ctx.gamble_min = self.cfg.gamble_min; ctx.last_turn = 99;
        let r = find_best(&mk_state(cards), ctx, max_turn, self.cfg.keep_turn);
        ctx.max_risk = 2; ctx.gamble_min = self.cfg.gamble_min_play; ctx.last_turn = self.cfg.max_turn;
        r
    }
    /// Best `keep_n` cards out of `cards` that guarantee an attempt by `tmax`; None if none.
    fn best_keep(&mut self, cards: &[u8], keep_n: usize, tmax: i32) -> Option<Keep> {
        // A hand with Griselbrand in it is only a keep for its Necropotence line (see search). When cards go to the bottom
        // he can be one of them, so the quick "no line in all seven means none in fewer" check also looks at the seven without him.
        let gi = if self.ctx.gris_only && keep_n < cards.len() { cards.iter().position(|&k| k == GRISEL) } else { None };
        let mut full = match gi {
            Some(gi) => { let wo: Vec<u8> = cards.iter().enumerate().filter(|&(i, _)| i != gi).map(|(_, &k)| k).collect(); self.eval_hand(&wo, tmax) }
            None => None,
        };
        if full.is_none() { full = self.eval_hand(cards, tmax); }
        let full = full?;
        if keep_n >= cards.len() { return Some(Keep { keep: cards.to_vec(), rest: vec![], turn: full.turn, score: 0 }); }
        let mut best: Option<Keep> = None;
        let mut seen: HashSet<Vec<u8>> = HashSet::new();
        let mut cache: HashMap<Vec<u8>, Option<(i32, i32, bool)>> = HashMap::new();
        let n = cards.len();
        let mut idx: Vec<usize> = Vec::new();
        self.best_keep_rec(cards, keep_n, tmax, 0, n, &mut idx, &mut seen, &mut cache, &mut best);
        best
    }
    #[allow(clippy::too_many_arguments)]
    fn best_keep_rec(&mut self, cards: &[u8], keep_n: usize, tmax: i32, start: usize, n: usize, idx: &mut Vec<usize>,
                     seen: &mut HashSet<Vec<u8>>, cache: &mut HashMap<Vec<u8>, Option<(i32, i32, bool)>>, best: &mut Option<Keep>) {
        if idx.len() == keep_n {
            let sub: Vec<u8> = idx.iter().map(|&i| cards[i]).collect();
            let mut key = sub.clone(); key.sort();
            if !seen.insert(key) { return; }
            // protection cards are blanks to the planner: evaluate each distinct "planner hand" once
            let canon = self.canon_hand(&sub);
            let mut ckey = canon.clone(); ckey.sort();
            let r = match cache.get(&ckey) {
                Some(r) => *r,
                None => { let r = self.eval_hand(&canon, tmax).map(|l| (l.turn, l.risk, l.necro)); cache.insert(ckey, r); r }
            };
            let Some((turn, risk, necro)) = r else { return };
            let mut pri: i64 = 0;
            for &k in &sub { pri += (KEEP_PRI[k as usize] + KEEP_BONUS[k as usize]) as i64; }
            if self.cfg.keep_prot != 0 {
                pri += self.cfg.keep_prot as i64 * bk_level(backup_mask(&mut self.ctx.memo, &sub, &KEPT_BF, -1, -1, &KEPT_POOL, true, false, flare_mode(self.ctx.flare_prot, false))) as i64;
            }
            let score = risk as i64 * 100_000_000 + if necro { 10_000_000 } else { 0 } + turn as i64 * 1_000_000 + if sub.contains(&GRISEL) { 10_000 } else { 0 } - pri;
            if best.as_ref().is_none_or(|b| score < b.score) {
                let rest = (0..cards.len()).filter(|i| !idx.contains(i)).map(|i| cards[i]).collect();
                *best = Some(Keep { keep: sub, rest, turn, score });
            }
            return;
        }
        let mut i = start;
        while i + (keep_n - idx.len()) <= n {
            idx.push(i);
            self.best_keep_rec(cards, keep_n, tmax, i + 1, n, idx, seen, cache, best);
            idx.pop();
            i += 1;
        }
    }
    /// The hand as the planner needs it: protection cards are blanks, except next to An Offer You Can't Refuse, which can
    /// turn itself and a free counterspell into two Treasures.
    fn canon_hand(&self, sub: &[u8]) -> Vec<u8> {
        let offer = self.ctx.offer_on && sub.contains(&OFFER);
        sub.iter().map(|&k| if offer && (k == OFFER || k == PACTNEG || k == FIERCE || k == MISSTEP) { k } else { CANON[k as usize] }).collect()
    }
    fn heuristic_keep(&mut self, cards: &[u8], keep_n: usize) -> Keep {
        if keep_n >= cards.len() { return Keep { keep: cards.to_vec(), rest: vec![], turn: 0, score: 0 }; }
        if let Some(r) = self.best_keep(cards, keep_n, self.cfg.max_turn) { return r; }
        let mut order: Vec<usize> = (0..cards.len()).collect();
        order.sort_by(|&a, &b| KEEP_PRI[cards[b] as usize].cmp(&KEEP_PRI[cards[a] as usize]));
        let keep_idx: Vec<usize> = order[..keep_n].to_vec();
        let keep = (0..cards.len()).filter(|i| keep_idx.contains(i)).map(|i| cards[i]).collect();
        let rest = (0..cards.len()).filter(|i| !keep_idx.contains(i)).map(|i| cards[i]).collect();
        Keep { keep, rest, turn: 0, score: 0 }
    }
    // ---------------------------------------------------------------- research/25_win_weights: mulligans by V
    /// V of a hand: the line the game would play from it (as `find_best` chooses during the game, protection tie-break
    /// included) and that line's worth from the value table. Only the cards themselves count: no draw is known (the first two
    /// draws never affect the mulligan). None without a sure line by `tmax`.
    fn hand_value(&mut self, cards: &[u8], tmax: i32) -> Option<(f64, Line)> {
        // research/26_verify_mull (--mullDivBlind): the turn of the first opposing creature is drawn at the start of the game
        // (Game::new) and the planner reads it, so a Divergent hand's value would use a fact about the opponents' future draws.
        // Blind: the value is its expectation over that turn's odds, as Game::new draws it; the line is the likeliest case's.
        if self.cfg.mull_div_blind && self.cfg.divergent_odds && cards.contains(&DIVERGENT) && self.cfg.win_weights.is_some() {
            let real = self.ctx.opp_cre_turn;
            let late = self.cfg.win_weights.as_ref().map_or(0.0, |w| w.late);
            let mut cases: Vec<(i32, f64)> = Vec::new();
            let mut prev = 0.0;
            for t in 1..=3i32 {
                if t == 1 && !self.ctx.not_first { continue; }
                cases.push((t, OPP_CREATURE[t as usize] - prev));
                prev = OPP_CREATURE[t as usize];
            }
            cases.push((99, 1.0 - prev));
            let (mut v, mut best): (f64, Option<(f64, Line)>) = (0.0, None);
            let mut any = false;
            for &(t, p) in &cases {
                self.ctx.opp_cre_turn = t;
                let r = self.hand_value_seen(cards, tmax);
                match r {
                    Some((vi, l)) => {
                        any = true;
                        v += p * vi;
                        if best.as_ref().is_none_or(|b| p > b.0) { best = Some((p, l)); }
                    }
                    None => v += p * late,
                }
            }
            self.ctx.opp_cre_turn = real;
            return if any { best.map(|(_, l)| (v, l)) } else { None };
        }
        self.hand_value_seen(cards, tmax)
    }
    /// `hand_value` with the planner's `opp_cre_turn` as it stands.
    fn hand_value_seen(&mut self, cards: &[u8], tmax: i32) -> Option<(f64, Line)> {
        let ww = self.cfg.win_weights.clone()?;
        let wb = self.ctx.want_backup;
        self.ctx.want_backup = self.cfg.prefer_backup;
        let r = self.eval_hand(cards, tmax);
        self.ctx.want_backup = wb;
        let r = r?;
        let s0 = mk_state(cards);
        let v0 = ww.line_value(&r, &s0);
        // The draws before the attempt are not known, but their chance to bring free protection is: d draws by the attempt's
        // turn (one a turn from turn 2, and on turn 1 unless we start), each a free counterspell of kind k with the library's
        // share of k. A gain is counted per kind (the chance of two is small); paid protection is left out (its mana is not
        // known), so this is still on the low side. Only the library's contents are used, never its order.
        let d = (super::ww::line_turn(&r, &s0) - 1) as f64 + (1.0 - self.cfg.p_first);
        let n: f64 = self.ctx.lib.iter().map(|&x| x.max(0) as f64).sum();
        let mut v = v0;
        if d > 0.0 && n > 0.0 && r.last().bk & P_UNC == 0 {
            for k in 0..NK {
                let pb = PB[k] as Bk & super::ww::P_DRAW_FREE;
                if self.ctx.lib[k] <= 0 || pb == 0 || r.last().bk & pb != 0 { continue; }
                let p = 1.0 - (1.0 - self.ctx.lib[k] as f64 / n).powf(d);
                v += p * (ww.line_value_with(&r, &s0, pb) - v0);
            }
        }
        Some((v, r))
    }
    /// The `keep_n` cards of `cards` whose line has the highest V (ties: the order of before: less risk, a real win, earlier,
    /// no Griselbrand, card priorities). Griselbrand in a subset leaves it only its Necropotence lines (the owner's rule, as in
    /// `best_keep`). None when no subset has a sure line by `tmax`.
    fn best_keep_v(&mut self, cards: &[u8], keep_n: usize, tmax: i32) -> Option<(Keep, f64)> {
        let n = cards.len();
        let m = keep_n.min(n);
        let mut best: Option<(Keep, f64)> = None;
        let mut seen: HashSet<Vec<u8>> = HashSet::new();
        let mut idx: Vec<usize> = Vec::new();
        fn rec(g: &mut Game, cards: &[u8], m: usize, tmax: i32, start: usize, idx: &mut Vec<usize>, seen: &mut HashSet<Vec<u8>>, best: &mut Option<(Keep, f64)>) {
            if idx.len() == m {
                let sub: Vec<u8> = idx.iter().map(|&i| cards[i]).collect();
                let mut key = sub.clone(); key.sort();
                if !seen.insert(key) { return; }
                let Some((v, l)) = g.hand_value(&sub, tmax) else { return };
                let mut pri: i64 = 0;
                for &k in &sub { pri += (KEEP_PRI[k as usize] + KEEP_BONUS[k as usize]) as i64; }
                let score = l.risk as i64 * 100_000_000 + if l.necro { 10_000_000 } else { 0 } + l.turn as i64 * 1_000_000 + if sub.contains(&GRISEL) { 10_000 } else { 0 } - pri;
                let better = match best { None => true, Some((b, bv)) => v > *bv + 1e-12 || ((v - *bv).abs() <= 1e-12 && score < b.score) };
                if better {
                    let rest = (0..cards.len()).filter(|i| !idx.contains(i)).map(|i| cards[i]).collect();
                    *best = Some((Keep { keep: sub, rest, turn: l.turn, score }, v));
                }
                return;
            }
            let mut i = start;
            while i + (m - idx.len()) <= cards.len() {
                idx.push(i);
                rec(g, cards, m, tmax, i + 1, idx, seen, best);
                idx.pop();
                i += 1;
            }
        }
        rec(self, cards, m, tmax, 0, &mut idx, &mut seen, &mut best);
        best
    }
    /// research/26_verify_mull (`optimize guide`): V of these cards as a kept hand and the line it is for (lines by maxTurn).
    pub fn line_v(&mut self, cards: &[u8]) -> Option<(f64, Line)> { self.hand_value(cards, self.cfg.max_turn) }
    /// For tests: the best keep of `keep_n` by V (lines by maxTurn) and its V.
    pub fn keep_v(&mut self, cards: &[u8], keep_n: usize) -> Option<(Vec<u8>, f64)> { self.best_keep_v(cards, keep_n, self.cfg.max_turn).map(|(k, v)| (k.keep, v)) }
    /// For tests: what the mulligan keeps of these cards after `mulls` mulligans (None: mulligan), with or without win weights.
    pub fn keep_decision(&mut self, cards: &[u8], mulls: i32) -> Option<Vec<u8>> {
        let keep_n = Game::keep_size(mulls);
        let tmax = if keep_n as i32 <= self.cfg.t3at { self.cfg.max_turn } else { self.cfg.keep_turn };
        let r = if self.cfg.win_weights.is_some() { self.decide_v(cards, keep_n, tmax, mulls) } else { self.best_keep(cards, keep_n, tmax) };
        r.map(|k| k.keep)
    }
    /// keep_n after `mulls` mulligans (the first one is free)
    pub fn keep_size(mulls: i32) -> usize { (7 - 0.max(mulls - 1)) as usize }
    /// With win weights: the keep (if any) of these cards after `mulls` mulligans. wwMull 1: any sure line by `tmax`, the
    /// subset by V. wwMull 2: the best subset by V when its V is at least the expected V of mulliganing again (`mull_values`);
    /// at the floor any sure line.
    fn decide_v(&mut self, cards: &[u8], keep_n: usize, tmax: i32, mulls: i32) -> Option<Keep> {
        if self.cfg.ww_mull == 1 { return self.best_keep_v(cards, keep_n, tmax).map(|x| x.0); }
        let (k, v) = match self.best_keep_v(cards, keep_n, self.cfg.max_turn) {
            Some(x) => x,
            None => { let nl = self.cfg.no_line_value(keep_n)?; (self.no_line_keep(cards, keep_n)?, nl) } // --mullNoLine
        };
        let mv = self.mull_values();
        let thr = if keep_n as i32 <= self.cfg.floor { f64::NEG_INFINITY } else { mv.get(mulls as usize + 1).copied().unwrap_or(f64::NEG_INFINITY) };
        if v >= thr { self.kept_v = Some((v, thr)); Some(k) } else { None }
    }
    /// research/26 (--mullNoLine): the keep of a hand with no sure line: the cards of highest priority, Griselbrand last (the
    /// owner's rule: a seven with him and no Necropotence line is a mulligan; from six on he goes to the bottom).
    fn no_line_keep(&self, cards: &[u8], keep_n: usize) -> Option<Keep> {
        if keep_n >= cards.len() && self.ctx.gris_only && cards.contains(&GRISEL) { return None; }
        let mut order: Vec<usize> = (0..cards.len()).collect();
        order.sort_by_key(|&i| (cards[i] == GRISEL, -(KEEP_PRI[cards[i] as usize] as i32)));
        let ki: Vec<usize> = order[..keep_n.min(cards.len())].to_vec();
        Some(Keep { keep: (0..cards.len()).filter(|i| ki.contains(i)).map(|i| cards[i]).collect(),
            rest: (0..cards.len()).filter(|i| !ki.contains(i)).map(|i| cards[i]).collect(), turn: 0, score: 0 })
    }
    /// The optimal-stopping thresholds of this list: M[L] = the expected V of the hand kept when L mulligans have been taken,
    /// playing the rule from there on. M at the floor: the best keep of a random seven (late when it has no sure line);
    /// above it M[L] = E[max(V of the best keep, M[L + 1])], with Serum Powder (--powderLondon) redrawing a hand that is not
    /// kept. Simulated on `mullHands` random sevens per level with a fixed seed (the same numbers in every run of the list),
    /// once per process and list; `--mullValues` gives them directly.
    pub fn mull_values(&mut self) -> Vec<f64> {
        if !self.cfg.mull_values.is_empty() { return self.cfg.mull_values.clone(); }
        mull_values_for(self.deck, self.cfg)
    }
    /// Best `keep_n` cards that are sure to cast a wheel by turn cfg.wheel_keep, or None.
    fn wheel_keep(&mut self, cards: &[u8], keep_n: usize) -> Option<Keep> {
        if !cards.iter().any(|&k| IS_WHEEL[k as usize] != 0) { return None; }
        let n = cards.len();
        let (risk, last) = (self.ctx.risk, self.ctx.last_turn);
        {
            let ctx = &mut *self.ctx;
            ctx.fut = None; ctx.risk = 0; ctx.no_necro = false; ctx.need_backup = 0; ctx.last_turn = 99; ctx.wheel_goal = true;
        }
        let mut best: Option<Keep> = None;
        let mut seen: HashSet<Vec<u8>> = HashSet::new();
        let mut idx: Vec<usize> = Vec::new();
        let m = keep_n.min(n);
        fn rec(g: &mut Game, cards: &[u8], m: usize, n: usize, start: usize, idx: &mut Vec<usize>, seen: &mut HashSet<Vec<u8>>, best: &mut Option<Keep>) {
            if idx.len() == m {
                let sub: Vec<u8> = idx.iter().map(|&i| cards[i]).collect();
                if !sub.iter().any(|&k| IS_WHEEL[k as usize] != 0) { return; }
                let canon = g.canon_hand(&sub);
                let mut key = canon.clone(); key.sort();
                if !seen.insert(key) { return; }
                for t in 1..=g.cfg.wheel_keep {
                    if search(&mk_state(&canon), g.ctx, t).is_none() { continue; }
                    let mut pri: i64 = 0;
                    for &k in &sub { pri += (KEEP_PRI[k as usize] + KEEP_BONUS[k as usize]) as i64; }
                    let score = t as i64 * 1_000_000 - pri;
                    if best.as_ref().is_none_or(|b| score < b.score) {
                        let rest = (0..cards.len()).filter(|i| !idx.contains(i)).map(|i| cards[i]).collect();
                        *best = Some(Keep { keep: sub, rest, turn: t, score });
                    }
                    break;
                }
                return;
            }
            let mut i = start;
            while i + (m - idx.len()) <= n {
                idx.push(i);
                rec(g, cards, m, n, i + 1, idx, seen, best);
                idx.pop();
                i += 1;
            }
        }
        rec(self, cards, m, n, 0, &mut idx, &mut seen, &mut best);
        self.ctx.risk = risk; self.ctx.last_turn = last; self.ctx.wheel_goal = false;
        best
    }
    /// powderKeeps: Underworld Breach and Brain Freeze are never exiled by Serum Powder either. Whether a blank of the
    /// seven is the real card is drawn here (with --breachWin off they are blanks of their colour): every copy still in the
    /// deck is equally likely to be it (it is never exiled, so it is always one of them). The draw uses a copy of the
    /// generator, so the shuffles of the game do not move. Returns the places in `seven` of the cards that must stay.
    fn powder_precious(&self, seven: &[u8]) -> Vec<usize> {
        let mut precious: Vec<usize> = Vec::new();
        if self.cfg.powder_keeps != 0 {
            let mut r = self.rng.clone();
            for name in ["Underworld Breach", "Brain Freeze"] {
                let Some(di) = self.deck.names.iter().position(|n| n == name) else { continue };
                let k = self.deck.cards[di];
                let at: Vec<usize> = (0..seven.len()).filter(|&i| seven[i] == k && !precious.contains(&i)).collect();
                let alive = self.ctx.lib[k as usize] as usize + at.len();
                if !at.is_empty() && r.next() * (alive as f64) < at.len() as f64 { precious.push(at[0]); }
            }
        }
        precious
    }
    pub fn mulligan(&mut self, rec: &mut Rec) -> Vec<u8> {
        let cfg = self.cfg;
        let mut mulls = 0;
        loop {
            let mut seven: Vec<u8> = (0..7).map(|_| self.draw_random()).collect();
            let keep_n = (7 - 0.max(mulls - 1)) as usize;
            let tmax = if keep_n as i32 <= cfg.t3at { cfg.max_turn } else { cfg.keep_turn };
            if cfg.no_mull {
                let r = self.eval_hand(&seven, cfg.max_turn);
                rec.kept_plan = r.map_or(0, |r| r.turn); rec.kept = 7; rec.mulls = 0;
                return seven;
            }
            let vmode = cfg.win_weights.is_some();
            loop { // the same mulligan again with a fresh seven after Serum Powder (--powderLondon)
                let kept = if vmode { self.decide_v(&seven, keep_n, tmax, mulls) } else { self.best_keep(&seven, keep_n, tmax) };
                if let Some(r) = kept {
                    self.to_bottom(&r.rest); rec.kept = keep_n as i32; rec.mulls = mulls; rec.kept_plan = r.turn;
                    return r.keep;
                }
                if cfg.wheel != 0 && cfg.wheel_keep != 0 && self.ctx.has_wheel {
                    if let Some(w) = self.wheel_keep(&seven, keep_n) {
                        self.to_bottom(&w.rest); rec.kept = keep_n as i32; rec.mulls = mulls; rec.kept_plan = 0; rec.kept_wheel = w.turn;
                        return w.keep;
                    }
                }
                // --powderLondon true (a what-if; not the Comprehensive Rules, see Cfg::powder_london): Powder exiles all seven
                // and seven are drawn, the bottoming comes only when a hand is kept. Never with Griselbrand in the seven (a
                // polymorph needs him in the library); with --powderKeeps, never with Breach or Brain Freeze either.
                if cfg.use_powder && cfg.powder_london && seven.contains(&POWDER) && !seven.contains(&GRISEL) && self.powder_precious(&seven).is_empty() {
                    rec.powder += 1;
                    if self.log.is_some() {
                        let t = format!("mulligan {}: Serum Powder exiles {} and seven new cards are drawn", mulls, seven.iter().map(|&k| self.n(k as i32)).collect::<Vec<_>>().join(", "));
                        self.logp(t);
                    }
                    seven = (0..7).map(|_| self.draw_random()).collect(); // the exiled seven never return to the library
                    continue;
                }
                break;
            }
            // Serum Powder by CR 103.5 / 103.5b (the default): the cards for this mulligan go to the bottom first (the ones we
            // least want exiled), then Powder exiles the hand left and draws that many
            if cfg.use_powder && !cfg.powder_london && seven.contains(&POWDER) {
                let precious = self.powder_precious(&seven);
                let mut hand = seven.clone();
                let mut rest: Vec<u8> = Vec::new();
                let mut bot: Vec<usize> = Vec::new();
                if keep_n < 7 { // bottom the cards we least want exiled
                    let first_powder = seven.iter().position(|&k| k == POWDER).unwrap();
                    let mut order: Vec<usize> = (0..7).filter(|&i| seven[i] != POWDER || first_powder != i).collect();
                    let p = |i: usize| { let v = KEEP_PRI[seven[i] as usize]; if v == 0 { 999 } else if precious.contains(&i) { 998 } else { v } };
                    v8_sort(&mut order, |a, b| if p(a) < p(b) { 1.0 } else { -1.0 });
                    bot = order[..7 - keep_n].to_vec();
                    hand = (0..7).filter(|i| !bot.contains(i)).map(|i| seven[i]).collect();
                    rest = (0..7).filter(|i| bot.contains(i)).map(|i| seven[i]).collect();
                }
                if !hand.contains(&GRISEL) && precious.iter().all(|i| bot.contains(i)) {
                    self.to_bottom(&rest);
                    rec.powder += 1;
                    if self.log.is_some() {
                        let nm = |v: &[u8]| v.iter().map(|&k| self.n(k as i32)).collect::<Vec<_>>().join(", ");
                        let t = format!("mulligan {}: {}Serum Powder exiles {} and {} new cards are drawn", mulls,
                            if rest.is_empty() { String::new() } else { format!("{} to the bottom, ", nm(&rest)) }, nm(&hand), keep_n);
                        self.logp(t);
                    }
                    let hand: Vec<u8> = (0..keep_n).map(|_| self.draw_random()).collect();
                    let kept = if vmode { self.decide_v(&hand, keep_n, tmax, mulls) } else { self.best_keep(&hand, keep_n, tmax) };
                    if let Some(r) = kept {
                        rec.kept = keep_n as i32; rec.mulls = mulls; rec.kept_plan = r.turn;
                        return r.keep;
                    }
                    if keep_n as i32 <= cfg.floor { rec.kept = keep_n as i32; rec.mulls = mulls; rec.kept_plan = 0; return hand; }
                    self.shuffle(); self.put_back(&hand); mulls += 1;
                    continue;
                }
            }
            if keep_n as i32 <= cfg.floor {
                let h = match if vmode { self.best_keep_v(&seven, keep_n, cfg.max_turn) } else { None } { Some((k, _)) => k, None => self.heuristic_keep(&seven, keep_n) };
                self.to_bottom(&h.rest); rec.kept = keep_n as i32; rec.mulls = mulls; rec.kept_plan = 0;
                return h.keep;
            }
            self.shuffle(); self.put_back(&seven); mulls += 1;
        }
    }
    fn sample_future(&mut self, n: usize) -> Vec<u8> {
        let mut out = Vec::new();
        let mut i = self.stack.len();
        while i > 0 && out.len() < n { i -= 1; out.push(self.stack[i]); }
        let mut used: HashSet<usize> = HashSet::new();
        while out.len() < n && used.len() < self.lib.len() {
            let i = self.rng.below(self.lib.len());
            if !used.insert(i) { continue; }
            out.push(self.lib[i]);
        }
        out
    }
    fn default_target(&self, w: u8, s: &St) -> u8 {
        let wt = self.ctx.wt(w);
        for &k in wt { if self.ctx.lib[k as usize] > 0 && !s.hand.contains(&k) { return k; } }
        if w == W_CS { // the card Demonic Consultation names: one still in the library even if a copy is in hand
            for &k in wt { if self.ctx.lib[k as usize] > 0 { return k; } }
        }
        if wt.is_empty() { return self.default_target(W_ANY, s); }
        wt[0]
    }
    /// Turn a planner step that touches the library into concrete cards. Returns (s, removed, x).
    fn concretize(&self, steps: &[Act], i: usize, forced: Option<i32>) -> (St, Vec<u8>, i32) {
        let a = &steps[i];
        let mut ns = a.s;
        let mut removed: Vec<u8> = ns.taken.to_vec();
        ns.taken.clear();
        if a.mk != 0 {
            let mut x = match forced { Some(f) => f, None => resolve_binding(steps, i) };
            if x < 0 { x = self.default_target(a.mk as u8, &ns) as i32; }
            if ns.top == a.mk { ns.top = x; } else { rm_hand(&mut ns, a.mk as u8); ns.hand.ins_sorted(x as u8); }
            removed.push(x as u8);
            return (ns, removed, x);
        }
        (ns, removed, -1)
    }
    /// No guaranteed line: choose the play that wins most often across sampled futures.
    fn fallback(&mut self, s: &St) -> Cand {
        let cfg = self.cfg;
        let need = ((cfg.max_turn - s.t) + if s.ph < 1 { 1 } else { 0 }).max(0) as usize;
        let mut cands: Vec<(Vec<u16>, Cand)> = Vec::new();
        let add_cand = |g: &Game, cands: &mut Vec<(Vec<u16>, Cand)>, steps: &[Act], plan: Option<&[Act]>| {
            let mut cut = steps.len();
            for (i, a) in steps.iter().enumerate() { if a.t == AT::Draw || a.lib || a.win { cut = i + 1; break; } }
            let pre: Vec<Act> = steps[..cut].to_vec();
            let last_step = pre.last().unwrap();
            let (eval_s, removed, forced) = if last_step.t == AT::Draw || last_step.win {
                (if pre.len() > 1 { pre[pre.len() - 2].s } else { *s }, Vec::new(), NONE)
            } else {
                let (cs, removed, x) = g.concretize(plan.unwrap_or(&pre), pre.len() - 1, None);
                (cs, removed, x)
            };
            let mut key = key_of(&eval_s);
            key.push(u16::MAX); // '#'
            key.extend(removed.iter().map(|&x| x as u16));
            if !cands.iter().any(|(k, _)| *k == key) { cands.push((key, Cand { steps: pre, eval_s, removed, forced, score: 0.0 })); }
        };
        // greedy development is always a candidate
        {
            let mut steps: Vec<Act> = Vec::new();
            let mut cur = *s;
            for _ in 0..80 {
                let acts = expand(&cur, self.ctx, 99);
                let pick = *acts.iter().find(|a| a.win || matches!(a.cls, Cls::Land | Cls::Free | Cls::Rock | Cls::Pass | Cls::Combat | Cls::Draw))
                    .unwrap_or_else(|| acts.last().expect("fallback: no play"));
                steps.push(pick);
                if pick.t == AT::Draw || pick.lib || pick.win { break; }
                cur = pick.s;
            }
            add_cand(self, &mut cands, &steps, None);
        }
        for _ in 0..cfg.k {
            let f = self.sample_future(need);
            self.ctx.fut = Some(f);
            let r = find_best(s, self.ctx, cfg.max_turn, cfg.keep_turn);
            self.ctx.fut = None;
            if let Some(r) = r { add_cand(self, &mut cands, &r.plan, Some(&r.plan)); }
        }
        let mut list: Vec<Cand> = cands.into_iter().map(|(_, c)| c).collect();
        if list.len() == 1 { return list.pop().unwrap(); }
        // Score every candidate exactly over each card the next unknown draw could be (later draws unknown).
        let known = !self.stack.is_empty() && s.top == -1;
        let mut cnt: Vec<(u8, i32)> = Vec::new();
        if known { cnt.push((*self.stack.last().unwrap(), 1)); }
        else {
            for &k in &self.lib {
                match cnt.iter_mut().find(|(x, _)| *x == k) { Some(e) => e.1 += 1, None => cnt.push((k, 1)) }
            }
        }
        let total = if known { 1.0 } else { self.lib.len() as f64 };
        for c in list.iter_mut() {
            for &x in &c.removed { self.ctx.lib[x as usize] -= 1; }
            for &(k, n0) in &cnt {
                let mut n = n0;
                for &x in &c.removed { if x == k && n > 0 { n -= 1; } }
                if n == 0 { continue; }
                self.ctx.fut = Some(vec![k]);
                let r = find_best(&c.eval_s, self.ctx, cfg.max_turn, cfg.keep_turn);
                self.ctx.fut = None;
                if let Some(r) = r { c.score += plan_value(&r, cfg) * n as f64 / total; }
            }
            for &x in &c.removed { self.ctx.lib[x as usize] += 1; }
        }
        let mut best = 0;
        for (i, c) in list.iter().enumerate() { if c.score > list[best].score + 1e-9 { best = i; } }
        if std::env::var_os("SIMDEBUG").is_some() && self.log.is_some() {
            let lines: Vec<String> = list.iter().enumerate().map(|(i, c)| format!("      [cand {} score {}] {}", if i == best { '*' } else { ' ' }, crate::util::to_fixed(c.score, 1),
                c.steps.iter().map(|a| format!("{}{}", at_name(a.t), if a.k != NONE { format!(":{}", KN[a.k as usize]) } else { String::new() })).collect::<Vec<_>>().join(" > "))).collect();
            for l in lines { self.logp(l); }
        }
        list.swap_remove(best)
    }
    /// The same game from this point with the wheels left in hand, on its own random stream. Nothing of this game is changed.
    fn counterfactual(&mut self, s: &St) -> Rec {
        let keep_lib = self.lib.clone();
        let keep_bottom = self.bottom.clone();
        let keep_stack = self.stack.clone();
        let clib = self.ctx.lib;
        let gone = self.ctx.gris_gone;
        let seed = (self.rng.next() * 4294967296.0).floor();
        let keep_rng = std::mem::replace(&mut self.rng, Rng::from_f64(seed));
        let keep_log = self.log.take();
        self.no_wheel = true;
        let mut rec = Rec { turn: 0, win: -1, ..Default::default() };
        self.play_from(*s, &mut rec);
        self.lib = keep_lib; self.bottom = keep_bottom; self.stack = keep_stack;
        self.ctx.lib = clib; self.ctx.gris_gone = gone; self.rng = keep_rng; self.log = keep_log; self.no_wheel = false; self.ctx.fut = None;
        rec
    }
    /// The wheel resolves: the old hand goes (Timetwister: back into the library), a new one is drawn. A tutored card on top is drawn first.
    fn do_wheel(&mut self, a: &Act, rec: &mut Rec, turn: i32) -> St {
        let mut ns = a.s;
        let old: Vec<u8> = ns.hand.to_vec();
        let mut hand: Vec<u8> = Vec::new();
        let n = if a.k == WINDFALL as i32 { (old.len() as i32).max(self.cfg.opp_hand) as usize } else { 7 };
        if self.ctx.breach { // the graveyard: Timetwister shuffles it away and is all that is left; else the old hand, the wheel and a cracked Diamond join it
            if a.k == TWISTER as i32 { ns.gyn = 1; } else { gy_add(&mut ns, self.ctx, old.len() as i32 + 1 + if a.led != 0 { 1 } else { 0 }); }
        }
        if a.k == TWISTER as i32 {
            self.shuffle(); self.put_back(&old);
            if ns.top != -1 { self.put_back(&[ns.top as u8]); }
        } else {
            if ns.top != -1 { hand.push(ns.top as u8); }
            if self.ctx.rean && old.contains(&GRISEL) { ns.gy = 1; }
        }
        ns.top = -1;
        while hand.len() < n && self.lib_size() > 0 { let k = self.draw_real(); hand.push(k as u8); }
        hand.sort();
        ns.hand = Hand::from_slice(&hand); ns.unk = 0;
        normalize(&mut ns, self.ctx);
        if rec.wheel_turn == 0 { rec.wheel_turn = turn; }
        rec.wheels += 1;
        if self.log.is_some() {
            let names: Vec<String> = hand.iter().map(|&k| self.n(k as i32)).collect();
            let floating: i32 = ns.pool.iter().sum();
            self.logp(format!("   new hand: {}   floating: {}", names.join(", "), floating));
        }
        ns
    }
    /// How good a position is when choosing between cards: the sure line it has (earlier, safer, a real win: better), 0 without one.
    fn line_value(&mut self, s: &St) -> f64 {
        let f = self.ctx.fut.take();
        let wb = self.ctx.want_backup;
        self.ctx.want_backup = false;
        let r = find_best(s, self.ctx, self.cfg.max_turn, self.cfg.keep_turn);
        self.ctx.fut = f;
        self.ctx.want_backup = wb;
        match r { Some(r) => plan_value(&r, self.cfg) + (self.cfg.max_turn - r.turn) as f64 * 0.1, None => 0.0 }
    }
    /// Draw the top card of the library into the hand of s (the tutored card if one is waiting there).
    fn draw_to(&mut self, s: &mut St) -> i32 {
        let k = if s.top != -1 { let k = s.top; s.top = -1; k } else { self.draw_real() };
        if k >= 0 { s.hand.ins_sorted(k as u8); }
        k
    }
    /// Take the top n cards off the library to look at them (top card first).
    fn peek(&mut self, s: &mut St, n: usize) -> Vec<u8> {
        let mut out = Vec::new();
        if s.top != -1 { out.push(s.top as u8); s.top = -1; }
        while out.len() < n && self.lib_size() > 0 { let k = self.draw_real(); out.push(k as u8); }
        out
    }
    /// Two cards of the hand to give up, the less useful one first: the least useful pair that leaves the best sure line standing.
    fn pick_two(&mut self, s: &St) -> [u8; 2] {
        let hand = s.hand;
        let pri = |k: u8| if k == GRISEL { -1 } else { (KEEP_PRI[k as usize] + KEEP_BONUS[k as usize]) as i32 };
        let mut idx: Vec<usize> = (0..hand.len()).collect();
        idx.sort_by_key(|&i| pri(hand[i]));
        let mut pick = [idx[0], idx[1]];
        let base = self.line_value(s);
        if base > 0.0 {
            let mut best_v = -1.0;
            let mut n = 0;
            let mut tried: HashSet<(u8, u8)> = HashSet::new();
            'outer: for b in 1..idx.len() {
                for a in 0..b {
                    let (ka, kb) = (hand[idx[a]], hand[idx[b]]);
                    if !tried.insert((ka, kb)) { continue; }
                    let mut t = *s;
                    rm_hand(&mut t, ka); rm_hand(&mut t, kb);
                    let v = self.line_value(&t);
                    if v > best_v { best_v = v; pick = [idx[a], idx[b]]; }
                    if v >= base - 1e-9 { break 'outer; }
                    n += 1;
                    if n >= 24 { break 'outer; }
                }
            }
        }
        [hand[pick[0]], hand[pick[1]]]
    }
    /// One card of the hand to give up: the least useful one that leaves the best sure line standing.
    fn pick_one(&mut self, s: &St) -> u8 {
        let hand = s.hand;
        let pri = |k: u8| (KEEP_PRI[k as usize] + KEEP_BONUS[k as usize]) as i32;
        let mut idx: Vec<usize> = (0..hand.len()).collect();
        idx.sort_by_key(|&i| pri(hand[i]));
        let mut pick = idx[0];
        let base = self.line_value(s);
        if base > 0.0 {
            let mut best_v = -1.0;
            let mut tried: Vec<u8> = Vec::new();
            for &i in &idx {
                let k = hand[i];
                if tried.contains(&k) { continue; }
                tried.push(k);
                let mut t = *s;
                rm_hand(&mut t, k);
                let v = self.line_value(&t);
                if v > best_v { best_v = v; pick = i; }
                if v >= base - 1e-9 { break; }
            }
        }
        hand[pick]
    }
    /// The card-draw spell k resolves in state s (already paid for and out of the hand).
    fn resolve_cantrip(&mut self, s: &mut St, k: u8) {
        let nm = |g: &Game, x: i32| if x < 0 { "nothing (the library is empty)".to_string() } else { g.n(x) };
        if k == PROBE {
            let x = self.draw_to(s);
            if self.log.is_some() { let t = format!("   drew {}", nm(self, x)); self.logp(t); }
            return;
        }
        if k == DRAW2 {
            let a = self.draw_to(s);
            let b = self.draw_to(s);
            if self.log.is_some() { let t = format!("   drew {}, {}", nm(self, a), nm(self, b)); self.logp(t); }
            return;
        }
        if k == BRAINSTORM || k == LOOTING || k == STUDY {
            let n = if k == BRAINSTORM { 3 } else { 2 };
            let mut got = Vec::new();
            for _ in 0..n { let x = self.draw_to(s); if x >= 0 { got.push(x); } }
            if s.hand.len() < 2 { return; }
            let out;
            if k != BRAINSTORM && self.ctx.rean && s.hand.contains(&GRISEL) { // Griselbrand is discarded: the reanimation spells find him in the graveyard
                rm_hand(s, GRISEL); s.gy = 1;
                out = [GRISEL, self.pick_one(s)];
                rm_hand(s, out[1]);
            } else {
                out = self.pick_two(s);
                rm_hand(s, out[0]); rm_hand(s, out[1]);
            }
            if k == BRAINSTORM { self.to_stack(&out); } else { gy_add(s, self.ctx, 2); } // Brainstorm: the less useful card underneath (a search or a fetch land shuffles both away); else both are discarded
            if self.log.is_some() {
                let t = format!("   drew {}{}{}", got.iter().map(|&x| self.n(x)).collect::<Vec<_>>().join(", "),
                    if k == BRAINSTORM { "; put back " } else { "; discarded " }, out.iter().map(|&x| self.n(x as i32)).collect::<Vec<_>>().join(", "));
                self.logp(t);
            }
            return;
        }
        // Ponder (three cards: keep them in any order, or shuffle) and Preordain (two cards: each one on top or on the bottom)
        let seen = self.peek(s, if k == PONDER { 3 } else { 2 });
        let with_card = |g: &mut Game, x: u8, top: i32| { let mut t = *s; t.hand.ins_sorted(x); t.top = top; g.line_value(&t) };
        let (mut bi, mut bj, mut bv): (i32, i32, f64) = (-1, -1, 0.0);
        for i in 0..seen.len() { let v = with_card(self, seen[i], -1); if v > bv { bv = v; bi = i as i32; } }
        for i in 0..seen.len() {
            for j in 0..seen.len() { // one now and one as next turn's draw
                if i == j || (bi >= 0 && i as i32 != bi) { continue; }
                let v = with_card(self, seen[i], seen[j] as i32);
                if v > bv + 1e-9 { bv = v; bi = i as i32; bj = j as i32; }
            }
        }
        if seen.is_empty() { return; }
        let names = |g: &Game| seen.iter().map(|&x| g.n(x as i32)).collect::<Vec<_>>().join(", ");
        if bi < 0 { // nothing here makes a line: shuffle (Ponder) or send both to the bottom (Preordain), and draw a fresh card
            if k == PONDER { self.put_back(&seen); self.shuffle(); } else { self.to_bottom(&seen); }
            let x = self.draw_real();
            if x >= 0 { s.hand.ins_sorted(x as u8); }
            if self.log.is_some() {
                let t = format!("   looked at {}{}, drew {}", names(self), if k == PONDER { ": shuffled" } else { ": both to the bottom" }, nm(self, x));
                self.logp(t);
            }
            return;
        }
        let (bi, bj) = (bi as usize, bj);
        s.hand.ins_sorted(seen[bi]);
        let mut rest: Vec<u8> = (0..seen.len()).filter(|&i| i != bi && i as i32 != bj).map(|i| seen[i]).collect();
        if k == PONDER { rest.sort_by_key(|&x| KEEP_PRI[x as usize]); self.to_stack(&rest); } else { self.to_bottom(&rest); }
        if bj >= 0 { s.top = seen[bj as usize] as i32; }
        if self.log.is_some() {
            let t = format!("   looked at {}: drew {}{}", names(self), self.n(seen[bi] as i32),
                if bj >= 0 { format!(", {} stays on top", self.n(seen[bj as usize] as i32)) } else { String::new() });
            self.logp(t);
        }
    }
    /// Card draw is no use to the planner, which only counts on cards it knows. It is cast with mana that would go unused anyway:
    /// just before a turn is passed, and on the last turn when the hand has no line. `later` are the plan steps still to come,
    /// r the sure line being followed (if any). Returns the state after the spell has resolved, or None if none was cast.
    fn try_cantrip(&mut self, cur: &St, later: &[Act], r: Option<&Line>, rec: &mut Rec) -> Option<St> {
        if !self.ctx.has_cantrip || cur.ph != 1 || cur.pend != 0 { return None; }
        let blue = cur.hand.iter().filter(|&&k| km(k) & U != 0).count() as i32;
        let bk = r.map_or(0, |r| r.last().bk);
        for &k in CANTRIPS.iter().chain([REMORA, RHYSTIC].iter()) {
            if !cur.hand.contains(&k) { continue; }
            // Mystic Remora and Rhystic Study (what-if settings): they stay in play and draw before our next turn
            let engine = k == REMORA || k == RHYSTIC;
            if engine && ((if k == REMORA { self.cfg.remora_draws } else { self.cfg.rhystic_draws }) <= 0 || cur.t >= self.cfg.max_turn || find_perm(cur, k) >= 0) { continue; }
            // the plan has a use for the card itself: Chrome Mox, Gemstone Caverns, a full hand for Gamble
            let need = later.iter().any(|a| (a.x == k as i32 && (a.k == CHROME as i32 || a.t == AT::Caverns)) || (a.t == AT::Tutor && a.k == GAMBLE as i32));
            if need { continue; }
            if km(k) & U != 0 && bk & (P_FOW | P_MISDIR | P_CMDR | P_SHOAL) != 0 && blue <= (if bk & P_CMDR != 0 { 3 } else { 2 }) { continue; } // the blue card a pitch counter needs
            let c = KC[k as usize];
            let pools = self.ctx.memo.pay(&cur.pool, c[0] as i32, c[1] as i32, c[2] as i32, c[3] as i32);
            if pools.is_empty() { continue; }
            let mut ns = *cur;
            ns.pool = pools[0];
            rm_hand(&mut ns, k);
            if self.log.is_some() { let t = format!("T{}: cast {} with mana that was going unused", cur.t, self.n(k as i32)); self.logp(t); }
            if engine { ns.bf.push(k as u16); } else { gy_add(&mut ns, self.ctx, 1); self.resolve_cantrip(&mut ns, k); }
            normalize(&mut ns, self.ctx);
            rec.cantrips += 1;
            return Some(ns);
        }
        None
    }
    /// Last turn, no line: play out the land and the free permanents, then cast card draw with whatever mana there is.
    fn last_cantrip(&mut self, s: &St, rec: &mut Rec) -> Option<St> {
        if !s.hand.iter().any(|k| CANTRIPS.contains(k)) { return None; }
        let mut cur = *s;
        for _ in 0..40 {
            if let Some(c) = self.try_cantrip(&cur, &[], None, rec) { return Some(c); }
            let acts = expand(&cur, self.ctx, 99);
            let mut pick = acts.iter().find(|a| !a.win && (a.cls == Cls::Land || a.cls == Cls::Free)).copied();
            if pick.is_none() { pick = acts.iter().find(|a| a.cls == Cls::Mana && !a.lib && a.t != AT::Led).copied(); }
            let pick = pick?;
            if self.log.is_some() { let t = describe(&pick, &cur, &self.namer); self.logp(t); }
            if pick.lib {
                let (cs, removed, _) = self.concretize(&[pick], 0, None);
                for x in removed { self.take(x); }
                self.shuffle();
                cur = cs;
            } else { cur = pick.s; }
        }
        None
    }
    pub fn play(&mut self, hand: &[u8], rec: &mut Rec) { self.play_from(mk_state(hand), rec) }
    pub fn play_from(&mut self, mut s: St, rec: &mut Rec) {
        let cfg = self.cfg;
        for _ in 0..400 {
            if s.t > cfg.max_turn { return; }
            self.ctx.fut = None;
            // Griselbrand is neither in the library nor in hand (discarded, or exiled to Chrome Mox or Gemstone Caverns): the polymorphs are dead
            if self.ctx.gris_only && !self.ctx.gris_gone && self.ctx.lib[GRISEL as usize] <= 0 && !s.hand.contains(&GRISEL) && s.gy == 0 { self.ctx.gris_gone = true; }
            let r = find_best(&s, self.ctx, cfg.max_turn, cfg.keep_turn);
            let mut forced_last: i32 = NONE;
            let mut wplan: Option<Vec<Act>> = None;
            let wmode = if self.no_wheel { 0 } else { cfg.wheel };
            if wmode != 0 && self.ctx.has_wheel && s.ph == 1 {
                let go = match &r { None => true, Some(r) => wmode == 2 && r.turn > s.t && search(&s, self.ctx, s.t).is_none() };
                if go && s.hand.iter().any(|&k| IS_WHEEL[k as usize] != 0) { wplan = best_wheel(&s, self.ctx); }
            }
            let steps: Vec<Act> = if let Some(w) = &wplan {
                if cfg.wheel_cf && rec.cf.is_none() && rec.wheel_turn == 0 { rec.cf = Some(Box::new(self.counterfactual(&s))); }
                w.clone()
            } else if let Some(r) = &r { r.plan.clone() } else {
                if s.t == cfg.max_turn && s.ph == 1 {
                    let c = if self.ctx.has_cantrip { self.last_cantrip(&s, rec) } else { None };
                    match c { Some(c) => { s = c; continue; } None => return }
                }
                let wb = self.ctx.want_backup;
                self.ctx.want_backup = false;
                let c = self.fallback(&s);
                forced_last = c.forced;
                rec.fallbacks += 1;
                self.ctx.want_backup = wb;
                c.steps
            };
            let line = if wplan.is_some() { None } else { r.as_ref() };
            let mut cur = s;
            let mut advanced = false;
            for i in 0..steps.len() {
                let a = steps[i];
                if a.t == AT::Pass && self.ctx.has_cantrip {
                    if let Some(c) = self.try_cantrip(&cur, &steps[i..], line, rec) { s = c; advanced = true; break; }
                }
                if self.log.is_some() { let t = describe(&a, &cur, &self.namer); self.logp(t); }
                if a.t == AT::Cast && a.k == PSTAFF as i32 { self.staff_turn = cur.t; }
                if a.lib && matches!(a.t, AT::Tutor | AT::Entomb | AT::Land) && !(a.t == AT::Tutor && (a.k == CONSULT as i32 || a.k == PACT as i32 || a.k == LDVAULT as i32)) { self.search_turn = cur.t; } // these dig, they do not search (Opposition Agent)
                if a.t == AT::Cast && a.k >= 0 && (a.k as usize) < NK && kt(a.k as u8) & (T_LAND | T_TOK) == 0 && KC[a.k as usize] == [0, 0, 0, 0] { self.free_turn = cur.t; }
                if (a.t == AT::Tutor || a.t == AT::Cast) && a.k == SYMM as i32 && self.sym_turn == 0 { self.sym_turn = cur.t; }
                if a.win {
                    rec.turn = cur.t;
                    rec.win = if a.k == BESEECH as i32 { a.x } else { a.k };
                    rec.beseech = a.k == BESEECH as i32;
                    rec.necro = rec.win == NECRO as i32;
                    rec.breach = rec.win == BREACH as i32;
                    rec.staff_new = rec.win == PSTAFF as i32 && self.staff_turn == cur.t;
                    rec.searched = self.search_turn == cur.t || rec.beseech;
                    rec.free_spell = self.free_turn == cur.t;
                    rec.symmetry = self.sym_turn != 0 && self.sym_turn < cur.t;
                    rec.lands = cur.bf.iter().filter(|&&c| kt((c & 255) as u8) & T_LAND != 0).count() as i32;
                    if rec.win == PSTAFF as i32 && self.log.is_some() {
                        let t = format!("   Proteus Staff {}", if rec.staff_new { "was cast this turn: its spell could be countered, the ability cannot" } else { "was already on the battlefield: the ability cannot be countered" });
                        self.logp(t);
                    }
                    if rec.win == DIVERGENT as i32 && self.log.is_some() {
                        let opp = !(cur.t < self.ctx.opp_cre_turn || (!self.ctx.not_first && cur.t <= 1));
                        self.logp(if opp { "   Divergent Transformations: the second target is an opponent's creature".into() }
                            else { "   Divergent Transformations: no opponent has a creature yet, the second target is a creature of ours".into() });
                    }
                    // a polymorph finds Griselbrand whenever he is in the library (he is the only creature card in these lists)
                    if self.ctx.need_cre[rec.win as usize] != 0 && self.ctx.lib[GRISEL as usize] <= 0 {
                        rec.gris_stuck = true;
                        self.logp("   the polymorph does not find Griselbrand: he is not in the library".into());
                    }
                    rec.bk = a.bk;
                    if self.log.is_some() {
                        let t = format!("   backup in hand: {}", if rec.bk != 0 { prot_names(rec.bk).join(", ") } else { "none".into() });
                        self.logp(t);
                        // the position the attempt is made from, in kind keys (for research/13_win_rate): hand, battlefield, library
                        let ks = |v: &mut dyn Iterator<Item = u8>| v.map(|k| KN[k as usize]).collect::<Vec<_>>().join(",");
                        let bf = cur.bf.iter().map(|&c| format!("{}{}", KN[(c & 255) as usize], if c & TAP == 0 { "*" } else { "" })).collect::<Vec<_>>().join(",");
                        // appended after the library: ",| pool=<colour mask>:<n> ... gy=<n>" (floating mana by colour mask, 0 = colourless,
                        // 7 = any colour; the counted graveyard). An old reader splitting the library on commas sees one extra token.
                        let pool = (0..8).filter(|&m| cur.pool[m] > 0).map(|m| format!("{m}:{}", cur.pool[m])).collect::<Vec<_>>().join(" ");
                        let t = format!("   state: land={} mana={} hand={} | bf={} | lib={},| pool={} gy={}", cur.land, cur.pool.iter().sum::<i32>(), ks(&mut cur.hand.iter().copied()),
                            bf, ks(&mut self.lib.iter().copied()), pool, cur.gyn);
                        self.logp(t);
                    }
                    return;
                }
                if a.t == AT::Wheel { s = self.do_wheel(&a, rec, cur.t); advanced = true; break; }
                if a.t == AT::Draw {
                    let card = if cur.top != -1 { -1 } else { self.draw_real() };
                    if card < 0 && cur.top == -1 {
                        s = cur; start_main(&mut s, self.ctx); advanced = true;
                        self.logp("   the library is empty: no card".into());
                        break;
                    }
                    s = apply_draw(&cur, self.ctx, card);
                    advanced = true;
                    if self.log.is_some() { let t = format!("   drew {}", self.n(if cur.top != -1 { cur.top } else { card })); self.logp(t); }
                    // a Bauble we are not keeping for Mox Opal or a bargain was cracked since our last turn: its card
                    if !s.hand.contains(&OPAL) && !s.hand.contains(&BESEECH) && find_perm(&s, OPAL) < 0 {
                        loop {
                            let i = find_perm(&s, ART0);
                            if i < 0 { break; }
                            s.bf.remove(i as usize);
                            gy_add(&mut s, self.ctx, 1);
                            let x = self.draw_to(&mut s);
                            if self.log.is_some() && x >= 0 { let t = format!("   {} drew {}", self.n(ART0 as i32), self.n(x)); self.logp(t); }
                        }
                    }
                    // what-if settings: the cards Mystic Remora (not paid for again) and Rhystic Study drew since our last turn
                    for (e, n) in [(REMORA, self.cfg.remora_draws), (RHYSTIC, self.cfg.rhystic_draws)] {
                        let i = find_perm(&s, e);
                        if i < 0 { continue; }
                        if e == REMORA { s.bf.remove(i as usize); }
                        for _ in 0..n {
                            let x = self.draw_to(&mut s);
                            if self.log.is_some() && x >= 0 { let t = format!("   {} drew {}", self.n(e as i32), self.n(x)); self.logp(t); }
                        }
                    }
                    break;
                }
                if a.t == AT::Loot { // the two cards are really drawn; Griselbrand and the least useful card are discarded
                    let mut ns = a.s;
                    ns.unk = cur.unk; ns.gy = 0; ns.hand.ins_sorted(GRISEL);
                    if self.ctx.breach { ns.gyn = (cur.gyn + 1).min(self.ctx.gyn_cap); } // the spell; its two discards follow
                    self.resolve_cantrip(&mut ns, a.k as u8);
                    normalize(&mut ns, self.ctx);
                    s = ns; advanced = true;
                    break;
                }
                if a.lib {
                    let is_last = i == steps.len() - 1;
                    let forced = if is_last && forced_last != NONE && forced_last >= 0 { Some(forced_last) } else { None };
                    let (mut cs, removed, mut cx) = self.concretize(&steps, i, forced);
                    if a.t == AT::Tutor && (a.k == CONSULT as i32 || a.k == PACT as i32) && cx >= 0 && self.ctx.lib[cx as usize] > 0 {
                        // these two dig from the top and exile what they pass; the library is not shuffled
                        let mut also = if a.k == PACT as i32 { self.pact_also(&cs, cx as u8, line) } else { None };
                        let d = self.dig(a.k as u8, cx as u8, also.as_mut());
                        if d.got < 0 && a.k == CONSULT as i32 { rec.fail = Fail::Consult; self.logp("   the named card was in the top six: the library is exiled".into()); return; }
                        if d.got < 0 { rec.fail = Fail::PactGris; self.logp("   Tainted Pact exiled Griselbrand and found no Necropotence to cast by next turn: the game is lost".into()); return; }
                        if d.gris && self.ctx.gris_only { // the polymorphs are dead from here on; Necropotence still counts
                            self.ctx.gris_gone = true;
                            rec.pact_necro = a.k == PACT as i32;
                            self.logp("   Griselbrand is exiled: only Necropotence is left".into());
                        }
                        if d.got != cx { rm_hand(&mut cs, cx as u8); cs.hand.ins_sorted(d.got as u8); cx = d.got; }
                        cs.dug = 0; // what is left of the library is known again
                        if self.log.is_some() {
                            let t = format!("   exiled {} card{} from the top{}", d.n, if d.n == 1 { "" } else { "s" }, if d.gris { ", Griselbrand among them" } else { "" });
                            self.logp(t);
                        }
                    } else {
                        for x in removed { self.take(x); }
                        self.shuffle();
                    }
                    s = cs;
                    if self.log.is_some() && cx >= 0 { let t = format!("   fetched {}", self.n(cx)); self.logp(t); }
                    if a.t == AT::Tutor && a.k == GAMBLE as i32 {
                        let j = self.rng.below(s.hand.len());
                        let d = s.hand.remove(j);
                        if self.log.is_some() { let t = format!("   Gamble discarded {}", self.n(d as i32)); self.logp(t); }
                        if d as i32 == cx { rec.gamble_miss = true; }
                        if d == GRISEL && self.ctx.rean { s.gy = 1; }
                        gy_add(&mut s, self.ctx, 1);
                    }
                    advanced = true;
                    break;
                }
                cur = a.s;
            }
            if !advanced { s = cur; }
        }
        panic!("play loop did not terminate");
    }
    pub fn run(&mut self) -> Rec {
        let mut rec = Rec::default();
        let hand = self.mulligan(&mut rec);
        // protection in the kept hand, before knowing how the game goes (assumes the Island / commander / spare mana will be there)
        rec.kept_bk = backup_mask(&mut self.ctx.memo, &hand, &KEPT_BF, -1, -1, &KEPT_POOL, true, false, flare_mode(self.ctx.flare_prot, false));
        if self.log.is_some() {
            let t = format!("keep {} after {} mull(s): {}{}{}", rec.kept, rec.mulls, hand.iter().map(|&k| self.n(k as i32)).collect::<Vec<_>>().join(", "),
                if self.ctx.not_first { "" } else { " [starting player]" },
                match self.kept_v { Some((v, m)) if m.is_finite() => format!(" (V {v:.3}; mulliganing again {m:.3})"), Some((v, _)) => format!(" (V {v:.3})"), None => String::new() });
            self.logp(t);
        }
        self.ctx.want_backup = self.cfg.prefer_backup;
        self.play(&hand, &mut rec);
        self.ctx.want_backup = false;
        rec
    }
}

pub fn at_name(t: AT) -> &'static str {
    match t {
        AT::Caverns => "caverns", AT::Start => "start", AT::Win => "win", AT::Draw => "draw", AT::Tutor => "tutor", AT::Cast => "cast", AT::Land => "land",
        AT::Exile => "exile", AT::Mana => "mana", AT::Led => "led", AT::Charge => "charge", AT::Equip => "equip", AT::Filter => "filter", AT::Untap => "untap",
        AT::Combat => "combat", AT::Pass => "pass", AT::Wheel => "wheel", AT::Entomb => "entomb", AT::Loot => "loot",
    }
}

/// See `Game::mull_values`. Cached per process by list and settings.
pub fn mull_values_for(deck: &Deck, cfg: &Cfg) -> Vec<f64> {
    use std::sync::{Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<HashMap<String, Vec<f64>>>> = OnceLock::new();
    let key = format!("{:?}|{:?}", deck.cards, cfg);
    let mut cache = CACHE.get_or_init(|| Mutex::new(HashMap::new())).lock().unwrap_or_else(|e| e.into_inner());
    if let Some(v) = cache.get(&key) { return v.clone(); }
    let v = simulate_mull_values(deck, cfg);
    cache.insert(key, v.clone());
    v
}
/// The value of one random seven after `mulls` mulligans, given the thresholds of the later levels (`next`, None at the
/// floor): the kept hand's V, or the value of mulliganing again. `i` numbers the hand (its own random stream).
fn mull_hand_value(deck: &Deck, cfg: &Cfg, ctx: &mut Ctx, mulls: i32, next: Option<f64>, i: usize) -> f64 {
    let mut g = Game::new(deck, cfg, ctx, Rng::new(0x5EED_0025 ^ ((i as u32).wrapping_add(1)).wrapping_mul(0x9E37_79B1) ^ ((mulls as u32) << 24)));
    let keep_n = Game::keep_size(mulls);
    let late = cfg.win_weights.as_ref().map_or(0.0, |w| w.late);
    for _ in 0..4 { // Serum Powder may redraw a hand that is not kept a few times
        let seven: Vec<u8> = (0..7).map(|_| g.draw_random()).collect();
        let v = g.best_keep_v(&seven, keep_n, cfg.max_turn).map(|x| x.1)
            .or(if keep_n >= 7 && g.ctx.gris_only && seven.contains(&GRISEL) { None } else { cfg.no_line_value(keep_n) });
        match next {
            None => return v.unwrap_or(late),
            Some(m) => {
                if let Some(v) = v { if v >= m { return v; } }
                if !(cfg.use_powder && cfg.powder_london && seven.contains(&POWDER) && !seven.contains(&GRISEL)) { return m; }
            }
        }
    }
    next.unwrap_or(late)
}
fn simulate_mull_values(deck: &Deck, cfg: &Cfg) -> Vec<f64> {
    let mut lf = 0;
    while Game::keep_size(lf) as i32 > cfg.floor { lf += 1; }
    let n = cfg.mull_hands.max(1) as usize;
    let threads = std::thread::available_parallelism().map_or(4, |x| x.get()).min(24);
    let mut m = vec![0.0f64; lf as usize + 1];
    for l in (0..=lf).rev() {
        let next = if l == lf { None } else { Some(m[l as usize + 1]) };
        let mut vals = vec![0.0f64; n];
        std::thread::scope(|sc| {
            let chunks: Vec<&mut [f64]> = vals.chunks_mut(n.div_ceil(threads)).collect();
            let per = n.div_ceil(threads);
            for (ci, ch) in chunks.into_iter().enumerate() {
                sc.spawn(move || {
                    let mut ctx = make_ctx(deck, cfg);
                    for (j, x) in ch.iter_mut().enumerate() { *x = mull_hand_value(deck, cfg, &mut ctx, l, next, ci * per + j); }
                });
            }
        });
        m[l as usize] = vals.iter().sum::<f64>() / n as f64;
    }
    m
}

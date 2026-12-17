//! One game: London mulligans, the play loop and the fallback for hands without a guaranteed line
//! (the second half of `engine/sim_dack.js`).
use super::*;
use crate::util::{to_fixed, Rng};

/// What one game reports (the JS `rec`).
#[derive(Clone, Debug, Default)]
pub struct Rec {
    /// turn Dack was castable, 0 = not by the last turn
    pub turn: i32,
    pub kept: i32,
    pub mulls: i32,
    pub kept_plan: i32,
    pub cavern: bool,
    pub silence: bool,
    pub hoped: bool,
    pub purse: i32,
    pub fallbacks: i32,
}

/// A kept hand: the cards kept, the cards to the bottom, and the guaranteed turn (0 = none).
#[derive(Clone, Debug)]
pub struct Keep {
    pub keep: Vec<u8>,
    pub rest: Vec<u8>,
    pub turn: i32,
    pub score: f64,
}

/// A candidate play of the fallback.
#[derive(Clone)]
pub struct Cand {
    pub steps: Vec<Action>,
    pub eval_s: State,
    pub removed: Vec<u8>,
    pub forced: Option<i32>,
    pub score: f64,
    key: (Vec<u16>, Vec<u8>),
}

pub struct Concrete {
    pub s: State,
    pub removed: Vec<u8>,
    pub x: i32,
}

fn stops(a: &Action) -> bool { a.t == Act::Draw || a.lib || a.win || a.rand != Rand::None }

/// Cards and counts in first-occurrence order (a JS Map built by iterating the library).
fn count_lib(lib: &[u8]) -> Vec<(u8, i32)> {
    let mut cnt: Vec<(u8, i32)> = Vec::new();
    let mut pos = [usize::MAX; NK];
    for &k in lib {
        let p = pos[k as usize];
        if p == usize::MAX { pos[k as usize] = cnt.len(); cnt.push((k, 1)); } else { cnt[p].1 += 1; }
    }
    cnt
}

/// Every `keep_n`-subset of `cards` (by index, in lexicographic order), skipping repeats of the same multiset.
fn for_each_subset(cards: &[u8], keep_n: usize, mut f: impl FnMut(&[usize], Vec<u8>)) {
    let n = cards.len();
    let mut seen: Vec<Vec<u8>> = Vec::new();
    let mut idx: Vec<usize> = Vec::new();
    fn rec(start: usize, n: usize, keep_n: usize, cards: &[u8], idx: &mut Vec<usize>, seen: &mut Vec<Vec<u8>>, f: &mut dyn FnMut(&[usize], Vec<u8>)) {
        if idx.len() == keep_n {
            let sub: Vec<u8> = idx.iter().map(|&i| cards[i]).collect();
            let mut key = sub.clone(); key.sort();
            if seen.contains(&key) { return; }
            seen.push(key);
            f(idx, sub);
            return;
        }
        let mut i = start;
        while i + (keep_n - idx.len()) <= n {
            idx.push(i); rec(i + 1, n, keep_n, cards, idx, seen, f); idx.pop();
            i += 1;
        }
    }
    rec(0, n, keep_n, cards, &mut idx, &mut seen, &mut f);
}
fn rest_of(cards: &[u8], idx: &[usize]) -> Vec<u8> { cards.iter().enumerate().filter(|(i, _)| !idx.contains(i)).map(|(_, &k)| k).collect() }

pub struct Game<'a> {
    pub deck: &'a Deck,
    pub cfg: &'a Cfg,
    pub ctx: &'a mut Ctx,
    pub rng: &'a mut Rng,
    pub lib: Vec<u8>,
    pub bottom: Vec<u8>,
    pub log: Option<Vec<String>>,
}

impl<'a> Game<'a> {
    pub fn new(deck: &'a Deck, cfg: &'a Cfg, ctx: &'a mut Ctx, rng: &'a mut Rng) -> Self {
        let lib = deck.cards.clone();
        ctx.lib = [0; NK];
        for &k in &lib { ctx.lib[k as usize] += 1; }
        ctx.not_first = rng.next() >= cfg.p_first;
        ctx.fut = None;
        Game { deck, cfg, ctx, rng, lib, bottom: Vec::new(), log: None }
    }
    pub fn draw_random(&mut self) -> u8 {
        let i = self.rng.below(self.lib.len());
        let k = self.lib.swap_remove(i);
        self.ctx.lib[k as usize] -= 1;
        k
    }
    pub fn put_back(&mut self, cards: &[u8]) { for &k in cards { self.lib.push(k); self.ctx.lib[k as usize] += 1; } }
    pub fn to_bottom(&mut self, cards: &[u8]) { for &k in cards { self.bottom.push(k); self.ctx.lib[k as usize] += 1; } }
    pub fn shuffle(&mut self) { if !self.bottom.is_empty() { self.lib.append(&mut self.bottom); } }
    pub fn take(&mut self, k: u8) {
        if let Some(i) = self.lib.iter().position(|&x| x == k) { self.lib.swap_remove(i); }
        else {
            match self.bottom.iter().position(|&x| x == k) {
                Some(i) => { self.bottom.remove(i); }
                None => panic!("take: {} not in library", KN[k as usize]),
            }
        }
        self.ctx.lib[k as usize] -= 1;
    }
    pub fn eval_hand(&mut self, cards: &[u8], max_turn: i32) -> Option<Best> {
        self.ctx.fut = None;
        find_best(&mk_state(cards), self.ctx, max_turn)
    }
    /// Best `keep_n` cards out of `cards` that guarantee Dack by `tmax`; None if none.
    pub fn best_keep(&mut self, cards: &[u8], keep_n: usize, tmax: i32) -> Option<Keep> {
        let full = self.eval_hand(cards, tmax)?;
        if keep_n >= cards.len() { return Some(Keep { keep: cards.to_vec(), rest: vec![], turn: full.turn, score: 0.0 }); }
        let mut best: Option<Keep> = None;
        for_each_subset(cards, keep_n, |idx, sub| {
            let Some(r) = self.eval_hand(&sub, tmax) else { return };
            let mut pri: i32 = 0; for &k in &sub { pri += KEEP_PRI[k as usize] as i32; }
            let score = r.turn as f64 * 1e6 - pri as f64;
            if best.as_ref().map_or(true, |b| score < b.score) { best = Some(Keep { rest: rest_of(cards, idx), keep: sub, turn: r.turn, score }); }
        });
        best
    }
    pub fn heuristic_keep(&mut self, cards: &[u8], keep_n: usize) -> Keep {
        if keep_n >= cards.len() { return Keep { keep: cards.to_vec(), rest: vec![], turn: 0, score: 0.0 }; }
        if let Some(r) = self.best_keep(cards, keep_n, self.cfg.max_turn) { return r; }
        // Nothing is certain: keep the cards most likely to get there, scored over every card the first draw could be.
        let cnt = count_lib(&self.lib);
        let total = self.lib.len() as f64;
        let cfg = self.cfg;
        let mut best: Option<Keep> = None;
        let ctx = &mut *self.ctx;
        for_each_subset(cards, keep_n, |idx, sub| {
            let mut score = 0.0f64; let mut pri: i32 = 0;
            for &k in &sub { pri += KEEP_PRI[k as usize] as i32; }
            let s0 = mk_state(&sub);
            for &(k, c) in &cnt {
                ctx.fut = Some(vec![k]);
                if let Some(q) = find_best(&s0, ctx, cfg.max_turn) { score += plan_value(&q, cfg) * c as f64 / total; }
            }
            ctx.fut = None;
            score += pri as f64 * 1e-6;
            if best.as_ref().map_or(true, |b| score > b.score) { best = Some(Keep { rest: rest_of(cards, idx), keep: sub, turn: 0, score }); }
        });
        best.unwrap()
    }
    pub fn mulligan(&mut self, rec: &mut Rec) -> Vec<u8> {
        let cfg = self.cfg; let mut mulls = 0;
        loop {
            let mut seven = Vec::with_capacity(7);
            for _ in 0..7 { seven.push(self.draw_random()); }
            let keep_n = 7 - 0.max(mulls - 1);
            let tmax = if keep_n <= cfg.t3at && !(cfg.t2first && mulls == 0) { cfg.max_turn } else { cfg.keep_turn };
            if cfg.no_mull {
                let r = self.eval_hand(&seven, cfg.max_turn);
                rec.kept_plan = r.map_or(0, |r| r.turn); rec.kept = 7; rec.mulls = 0;
                return seven;
            }
            if let Some(r) = self.best_keep(&seven, keep_n as usize, tmax) {
                self.to_bottom(&r.rest); rec.kept = keep_n; rec.mulls = mulls; rec.kept_plan = r.turn;
                return r.keep;
            }
            if keep_n <= cfg.floor {
                let h = self.heuristic_keep(&seven, keep_n as usize);
                self.to_bottom(&h.rest); rec.kept = keep_n; rec.mulls = mulls; rec.kept_plan = h.turn;
                return h.keep;
            }
            self.shuffle(); self.put_back(&seven); mulls += 1;
        }
    }
    pub fn sample_future(&mut self, n: i32) -> Vec<u8> {
        let mut out = Vec::new();
        let mut used = vec![false; self.lib.len()]; let mut n_used = 0;
        while (out.len() as i32) < n && n_used < self.lib.len() {
            let i = self.rng.below(self.lib.len());
            if used[i] { continue; }
            used[i] = true; n_used += 1;
            out.push(self.lib[i]);
        }
        out
    }
    pub fn default_target(&self, w: i32) -> i32 {
        for &k in wt(w as u8) { if self.ctx.lib[k as usize] > 0 { return k as i32; } }
        -1
    }
    /// Turn a planner step that touches the library into concrete cards.
    pub fn concretize(&self, steps: &[Action], i: usize, forced: Option<i32>) -> Concrete {
        let a = &steps[i];
        let mut ns = a.s;
        let mut removed: Vec<u8> = ns.taken.to_vec();
        ns.taken.clear();
        if a.mk != 0 {
            let mut x = match forced { Some(f) => f, None => resolve_binding(steps, i) };
            if x < 0 { x = self.default_target(a.mk); }
            if x < 0 { // nothing left to find
                if ns.top == a.mk { ns.top = -1; } else { rm_hand(&mut ns, a.mk as u8); }
                return Concrete { s: ns, removed, x: -1 };
            }
            if ns.top == a.mk { ns.top = x; } else { rm_hand(&mut ns, a.mk as u8); ns.hand.ins_sorted(x as u8); }
            removed.push(x as u8);
            return Concrete { s: ns, removed, x };
        }
        Concrete { s: ns, removed, x: -1 }
    }
    fn add_cand(&self, s: &State, cands: &mut Vec<Cand>, steps: &[Action], plan: Option<&[Action]>) {
        let mut cut = steps.len();
        for (i, a) in steps.iter().enumerate() { if stops(a) { cut = i + 1; break; } }
        let pre = &steps[..cut];
        let last = &pre[pre.len() - 1];
        let (eval_s, removed, forced);
        if last.t == Act::Draw || last.win { eval_s = if pre.len() > 1 { pre[pre.len() - 2].s } else { *s }; removed = vec![]; forced = None; }
        else if last.rand != Rand::None { eval_s = last.s; removed = vec![]; forced = None; }
        else { let c = self.concretize(plan.unwrap_or(pre), pre.len() - 1, None); eval_s = c.s; removed = c.removed; forced = Some(c.x); }
        let key = (key_of(&eval_s), removed.clone());
        if !cands.iter().any(|c| c.key == key) { cands.push(Cand { steps: pre.to_vec(), eval_s, removed, forced, score: 0.0, key }); }
    }
    /// No guaranteed line: propose plays, score each over every card the next draw could be.
    pub fn fallback(&mut self, s: &State) -> Cand {
        let cfg = self.cfg;
        let need = (cfg.max_turn - s.t) + if s.ph < 1 { 1 } else { 0 } + 1;
        let mut cands: Vec<Cand> = Vec::new();
        { // greedy development is always a candidate
            let mut steps: Vec<Action> = Vec::new(); let mut cur = *s;
            for _ in 0..80 {
                let acts = expand(&cur, self.ctx, 99);
                let pick = *acts.iter().find(|a| a.win || a.cls.greedy()).unwrap_or_else(|| acts.last().expect("fallback: no action"));
                steps.push(pick);
                if stops(&pick) { break; }
                cur = pick.s;
            }
            self.add_cand(s, &mut cands, &steps, None);
        }
        for _ in 0..cfg.k {
            let f = self.sample_future(need);
            self.ctx.fut = Some(f);
            let r = find_best(s, self.ctx, cfg.max_turn);
            self.ctx.fut = None;
            if let Some(r) = r { self.add_cand(s, &mut cands, &r.plan, Some(&r.plan)); }
        }
        if cands.len() == 1 { return cands.pop().unwrap(); }
        let cnt = count_lib(&self.lib);
        let total = self.lib.len() as f64;
        let ctx = &mut *self.ctx;
        for c in cands.iter_mut() {
            for &x in &c.removed { ctx.lib[x as usize] -= 1; }
            for &(k, n0) in &cnt {
                let mut n = n0;
                for &x in &c.removed { if x == k && n > 0 { n -= 1; } }
                if n == 0 { continue; }
                let mut es = c.eval_s;
                if es.unk > 0 { es.unk -= 1; es.hand.ins_sorted(k); ctx.fut = None; } // a card drawn mid-turn (Kozilek's Command)
                else { ctx.fut = Some(vec![k]); }
                let r = find_best(&es, ctx, cfg.max_turn);
                ctx.fut = None;
                if let Some(r) = r { c.score += plan_value(&r, cfg) * n as f64 / total; }
            }
            for &x in &c.removed { ctx.lib[x as usize] += 1; }
        }
        let mut bi = 0;
        for (i, c) in cands.iter().enumerate() { if c.score > cands[bi].score + 1e-9 { bi = i; } }
        if ctx.simdebug {
            if let Some(log) = self.log.as_mut() {
                for (i, c) in cands.iter().enumerate() {
                    let steps: Vec<String> = c.steps.iter().map(|a| format!("{}{}", a.t.name(), if a.k >= 0 { format!(":{}", KN[a.k as usize]) } else { String::new() })).collect();
                    log.push(format!("      [cand {} score {}] {}", if i == bi { '*' } else { ' ' }, to_fixed(c.score, 2), steps.join(" > ")));
                }
            }
        }
        cands.swap_remove(bi)
    }
    pub fn play(&mut self, hand: &[u8], rec: &mut Rec) {
        let cfg = self.cfg;
        let mut s = mk_state(hand);
        for _guard in 0..400 {
            if s.t > cfg.max_turn { return; }
            self.ctx.fut = None;
            let r = find_best(&s, self.ctx, cfg.max_turn);
            let steps: Vec<Action>;
            let mut forced_last: Option<i32> = None;
            if let Some(r) = r { steps = r.plan; }
            else if s.t == cfg.max_turn && s.ph == 1 {
                // nothing certain on the last turn: roll Bucknard's Purse if a good roll would get there
                self.ctx.hope = true; let h = find_best(&s, self.ctx, cfg.max_turn); self.ctx.hope = false;
                let Some(h) = h else { return };
                steps = h.plan; rec.hoped = true;
            } else {
                self.ctx.want_prot = false; let c = self.fallback(&s); self.ctx.want_prot = true;
                steps = c.steps; forced_last = c.forced; rec.fallbacks += 1;
            }
            let mut cur = s; let mut advanced = false;
            for i in 0..steps.len() {
                let a = &steps[i];
                if let Some(log) = self.log.as_mut() { log.push(describe(a, &cur)); }
                if a.win {
                    rec.turn = cur.t;
                    // protection, measured as it falls (no line is chosen for it)
                    rec.cavern = a.cav; rec.silence = a.sil;
                    if let Some(log) = self.log.as_mut() {
                        let parts: Vec<&str> = [if rec.cavern { "Cavern of Souls (uncounterable)" } else { "" }, if a.sil { "Silence / Orim's Chant first" } else { "" }]
                            .into_iter().filter(|x| !x.is_empty()).collect();
                        let p = parts.join(", ");
                        log.push(format!("   protection: {}", if p.is_empty() { "none" } else { &p }));
                    }
                    return;
                }
                if a.t == Act::Draw {
                    let card = if cur.top != -1 { -1 } else { self.draw_random() as i32 };
                    s = apply_draw(&cur, self.ctx, card); advanced = true;
                    if let Some(log) = self.log.as_mut() { log.push(format!("   drew {}", KN[(if cur.top != -1 { cur.top } else { card }) as usize])); }
                    break;
                }
                if a.rand == Rand::Draw { // Kozilek's Command: a real card instead of the planner's unknown one
                    let mut ns = a.s; let card = self.draw_random(); ns.unk -= 1; ns.hand.ins_sorted(card);
                    if let Some(log) = self.log.as_mut() { log.push(format!("   drew {}", KN[card as usize])); }
                    s = ns; advanced = true; break;
                }
                if a.rand == Rand::Purse { // d4 Treasures; the planner counted one
                    let mut ns = a.s; let roll = 1 + self.rng.below(4) as i32;
                    let have = a.s.bf.iter().filter(|&&c| (c & 255) as u8 == TREASURE).count() as i32;
                    let was = cur.bf.iter().filter(|&&c| (c & 255) as u8 == TREASURE).count() as i32;
                    let planned = have - was; // 1 normally, 4 in last-ditch planning
                    for _ in planned..roll { ns.bf.push(TREASURE as u16); }
                    for _ in roll..planned { let p = find_perm(&ns, TREASURE); ns.bf.remove(p as usize); }
                    normalize(&mut ns);
                    if let Some(log) = self.log.as_mut() { log.push(format!("   rolled {}", roll)); }
                    rec.purse = roll; s = ns; advanced = true; break;
                }
                if a.lib {
                    let is_last = i == steps.len() - 1;
                    let forced = if is_last { forced_last.filter(|&f| f >= 0) } else { None };
                    let c = self.concretize(&steps, i, forced);
                    for &x in &c.removed { self.take(x); }
                    self.shuffle();
                    s = c.s;
                    if c.x >= 0 { if let Some(log) = self.log.as_mut() { log.push(format!("   fetched {}", KN[c.x as usize])); } }
                    advanced = true; break;
                }
                cur = a.s;
            }
            if !advanced { s = cur; }
        }
        panic!("play loop did not terminate");
    }
    pub fn run(&mut self) -> Rec {
        let mut rec = Rec { turn: 0, kept: 7, mulls: 0, kept_plan: 0, ..Default::default() };
        let hand = self.mulligan(&mut rec);
        if self.log.is_some() {
            let names: Vec<&str> = hand.iter().map(|&k| KN[k as usize]).collect();
            let line = format!("keep {} after {} mull(s): {}{}", rec.kept, rec.mulls, names.join(", "), if self.ctx.not_first { "" } else { " [starting player]" });
            self.log.as_mut().unwrap().push(line);
        }
        self.ctx.want_prot = true;
        // (the JS resets wantProt in a finally block; a panic here ends the run anyway)
        self.play(&hand, &mut rec);
        self.ctx.want_prot = false;
        rec
    }
}

pub fn describe(a: &Action, s: &State) -> String {
    let pre = format!("T{}{}: ", s.t, if s.ph == 0 { " upkeep" } else { "" });
    let via = if a.via != 0 { " (tutored)" } else { "" };
    let kn = |k: i32| KN[k as usize];
    match a.t {
        Act::Win => {
            let names = ["C", "W", "Workshop", "legend-only", "Cavern", "filter", "Great Hall"];
            let parts: Vec<String> = (0..NP).filter(|&i| a.pool[i] != 0).map(|i| format!("{} {}", a.pool[i], names[i])).collect();
            format!("{}CAST DACK  (pool: {}{})", pre, parts.join(", "), if a.med != 0 { "; Pearl Medallion" } else { "" })
        }
        Act::Land => format!("{}land {}{}", pre, kn(a.k), via),
        Act::Cast => {
            let extra = if a.k == KCMD as i32 { format!(" (X={})", a.x.unwrap()) } else if let Some(x) = a.x { format!(" [{}]", kn(x)) } else { String::new() };
            format!("{}cast {}{}{}", pre, kn(a.k), extra, via)
        }
        Act::Tutor => format!("{}tutor with {}", pre, kn(a.k)),
        Act::Saga => {
            if a.k >= 0 { format!("{}Urza's Saga III -> {}{}", pre, kn(a.k), a.x.map_or(String::new(), |x| format!(" [{}]", kn(x)))) }
            else { format!("{}Urza's Saga III (nothing to find)", pre) }
        }
        Act::Mana => format!("{}use {}{}", pre, kn(a.k), if a.x.is_some() { " (sac)" } else { "" }),
        Act::Untap => format!("{}{} untaps {}", pre, kn(a.k), kn(a.x.unwrap())),
        Act::Copy => format!("{}The Mycosynth Gardens becomes a copy of {}", pre, kn(a.x.unwrap())),
        Act::Led => format!("{}crack LED for WWW", pre),
        Act::Charge => format!("{}charge Jeweled Amulet", pre),
        Act::Purse => format!("{}activate Bucknard's Everfull Purse", pre),
        Act::Pass => format!("{}pass", pre),
        Act::Draw => format!("{}draw", pre),
        Act::Caverns => format!("pregame: Gemstone Caverns, exile {}", kn(a.x.unwrap())),
        Act::Start => "pregame: -".to_string(),
    }
}

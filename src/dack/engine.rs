//! State, mana payment, move generation and the planner (the first half of `engine/sim_dack.js`).
use super::*;

// ---------------------------------------------------------------- fixed-capacity list
/// A small inline vector: the state is plain old data, so cloning a position is a memcpy.
#[derive(Clone, Copy)]
pub struct SVec<T: Copy, const N: usize> {
    len: u8,
    a: [T; N],
}
impl<T: Copy + Default, const N: usize> Default for SVec<T, N> {
    fn default() -> Self { SVec { len: 0, a: [T::default(); N] } }
}
impl<T: Copy + Default + PartialEq + PartialOrd, const N: usize> SVec<T, N> {
    pub fn new() -> Self { Self::default() }
    pub fn from_slice(s: &[T]) -> Self {
        let mut v = Self::new();
        for &x in s { v.push(x); }
        v
    }
    #[inline]
    pub fn push(&mut self, x: T) {
        let n = self.len as usize;
        if n >= N { panic!("SVec capacity {} exceeded", N); }
        self.a[n] = x;
        self.len += 1;
    }
    /// Array.prototype.splice(i, 1)
    #[inline]
    pub fn remove(&mut self, i: usize) -> T {
        let n = self.len as usize;
        let x = self.a[i];
        self.a.copy_within(i + 1..n, i);
        self.len -= 1;
        x
    }
    #[inline]
    pub fn clear(&mut self) { self.len = 0; }
    /// Insert keeping ascending order (after any equal elements).
    #[inline]
    pub fn ins_sorted(&mut self, k: T) {
        let mut i = self.len as usize;
        self.push(k);
        while i > 0 && self.a[i - 1] > k { self.a[i] = self.a[i - 1]; i -= 1; }
        self.a[i] = k;
    }
    #[inline]
    pub fn index_of(&self, k: T) -> Option<usize> { self.iter().position(|&x| x == k) }
}
impl<T: Copy, const N: usize> std::ops::Deref for SVec<T, N> {
    type Target = [T];
    #[inline]
    fn deref(&self) -> &[T] { &self.a[..self.len as usize] }
}
impl<T: Copy, const N: usize> std::ops::DerefMut for SVec<T, N> {
    #[inline]
    fn deref_mut(&mut self) -> &mut [T] { &mut self.a[..self.len as usize] }
}
impl<T: Copy + std::fmt::Debug, const N: usize> std::fmt::Debug for SVec<T, N> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.debug_list().entries(self.iter()).finish() }
}

pub type Pool = [i32; NP];
pub type Hand = SVec<u8, 40>;
pub type Taken = SVec<u8, 16>;
pub type Bf = SVec<u16, 64>;

// ---------------------------------------------------------------- mana
/// The distinct pools one payment can leave (one per split of at most three mana over F/V/H: never more than 20).
pub type Pays = SVec<Pool, 24>;

/// Pay `g` generic, `w` white and `cc` colourless-only mana. art: an artifact spell (Workshop mana allowed for its
/// generic part). Returns every distinct pool that can result (plain colourless is always spent first; the rest is a
/// real choice).
pub fn pay(pool: &Pool, mut g: i32, mut w: i32, mut cc: i32, art: bool) -> Pays {
    let mut out = Pays::new();
    let mut p = *pool;
    let mut g_no_a = 0;
    if w != 0 {
        let x = w.min(p[PW]); p[PW] -= x; w -= x;
        if w != 0 {
            if p[PF] < w { return out; }
            p[PF] -= w; g_no_a += w; // filter: {1} + tap for one white
        }
    }
    if art && g != 0 { let x = g.min(p[PA]); p[PA] -= x; g -= x; }
    g += g_no_a;
    let x = cc.min(p[PC]); p[PC] -= x; cc -= x;
    let x = g.min(p[PC]); p[PC] -= x; g -= x;
    if cc == 0 && g == 0 { out.push(p); return out; }
    // cc from F/V/H, generic from F/V/H/W
    let mut f = 0;
    while f <= p[PF].min(cc + g) {
        let mut v = 0;
        while v <= p[PV].min(cc + g - f) {
            let mut h = 0;
            while h <= p[PH].min(cc + g - f - v) {
                let fvh = f + v + h;
                if fvh >= cc {
                    let w_need = cc + g - fvh;
                    if w_need <= p[PW] {
                        let mut q = p;
                        q[PF] -= f; q[PV] -= v; q[PH] -= h; q[PW] -= w_need;
                        if !out.iter().any(|o| *o == q) { out.push(q); }
                    }
                }
                h += 1;
            }
            v += 1;
        }
        f += 1;
    }
    out
}

/// Can Dack ({4}{W}{W}, one less generic per Pearl Medallion) be cast from this pool?
pub fn dack_castable(p: &Pool, med: i32) -> bool {
    let need = 2.max(6 - med);
    if p[PC] + p[PW] + p[PD] + p[PV] + p[PF] + p[PH] < need { return false; }
    for h in 0..=p[PH] {
        for f in 0..=p[PF] {
            let mut payers = h + f;
            let (mut c, mut fl, mut hl, mut v, mut w) = (p[PC], p[PF] - f, p[PH] - h, p[PV], p[PW] + f);
            let d = p[PD] + 2 * h;
            let x = payers.min(c); c -= x; payers -= x;
            let x = payers.min(fl); fl -= x; payers -= x;
            let x = payers.min(hl); hl -= x; payers -= x;
            let x = payers.min(v); v -= x; payers -= x;
            let x = payers.min(w); w -= x; payers -= x;
            if payers != 0 { continue; }
            if w + d + v >= 2 && c + fl + hl + v + w + d >= need { return true; }
        }
    }
    false
}

// ---------------------------------------------------------------- state
/// Permanent code: kind | tapped<<8 | extra<<10
///   extra: Chrome Mox = imprinted; Gemstone Caverns = luck counter; Remote Farm = depletion counters; Amulet = stored
///          mana (1 C, 2 W); Coalition Relic = charge counters; Urza's Saga = lore counters; Tezzeret = -3 already used.
pub const TAP: u16 = 256;

#[derive(Clone, Copy, Debug)]
pub struct State {
    pub t: i32,
    pub ph: i32,
    pub hand: Hand,
    pub unk: i32,
    pub top: i32,
    pub bf: Bf,
    pub pool: Pool,
    pub land: i32,
    pub saga: i32,
    pub taken: Taken,
    pub fi: i32,
}
pub fn mk_state(hand: &[u8]) -> State {
    let mut h = hand.to_vec();
    h.sort();
    State { t: 1, ph: -1, hand: Hand::from_slice(&h), unk: 0, top: -1, bf: Bf::new(), pool: [0; NP], land: 0, saga: 0, taken: Taken::new(), fi: 0 }
}

pub const KEY_CAP: usize = 512;
/// Position key: every field of the state packed into 16-bit units (the battlefield in sorted order, so two orders of
/// the same permanents are one position). Returns the key's length.
pub fn key_fill(s: &State, b: &mut [u16; KEY_CAP]) -> usize {
    let mut n = 0;
    let mut put = |x: i64, b: &mut [u16; KEY_CAP]| { b[n] = x as u16; n += 1; };
    put(s.t as i64, b); put((s.ph + 2) as i64, b); put(s.unk as i64, b); put((s.top + 1) as i64, b);
    put(s.land as i64, b); put(s.saga as i64, b); put(s.fi as i64, b);
    for i in 0..NP { put(s.pool[i] as i64, b); }
    put(s.hand.len() as i64, b); for &k in s.hand.iter() { put(k as i64, b); }
    put(s.taken.len() as i64, b); for &k in s.taken.iter() { put(k as i64, b); }
    let mut sb = s.bf;
    sb.sort_unstable();
    for &c in sb.iter() { put((c as i64) & 0xFFFF, b); put((c as i64) >> 16, b); }
    n
}
pub fn key_of(s: &State) -> Vec<u16> {
    let mut b = [0u16; KEY_CAP];
    let n = key_fill(s, &mut b);
    b[..n].to_vec()
}

/// Visited positions of one search: an exact set (open addressing, whole keys kept in an arena).
pub struct Seen {
    slot: Vec<u32>,
    hash: Vec<u32>,
    mask: usize,
    n: usize,
    arena: Vec<u16>,
    top: usize,
    buf: [u16; KEY_CAP],
}
impl Default for Seen {
    fn default() -> Self { Seen { slot: vec![0; 1 << 12], hash: vec![0; 1 << 12], mask: (1 << 12) - 1, n: 0, arena: vec![0; 1 << 16], top: 1, buf: [0; KEY_CAP] } }
}
impl Seen {
    pub fn reset(&mut self) {
        let m = self.mask + 1;
        self.slot[..m].fill(0);
        self.mask = (1 << 12) - 1; self.n = 0; self.top = 1;
    }
    fn grow(&mut self) {
        let old_cap = self.mask + 1; let cap = old_cap * 2;
        let mut offs = Vec::with_capacity(self.n);
        for i in 0..old_cap { if self.slot[i] != 0 { offs.push((self.slot[i], self.hash[i])); } }
        if cap > self.slot.len() { self.slot = vec![0; cap]; self.hash = vec![0; cap]; } else { self.slot[..cap].fill(0); }
        self.mask = cap - 1;
        for (o, h) in offs {
            let mut i = h as usize & self.mask;
            while self.slot[i] != 0 { i = (i + 1) & self.mask; }
            self.slot[i] = o; self.hash[i] = h;
        }
    }
    /// True when the position was already there.
    pub fn add(&mut self, s: &State) -> bool {
        let n = key_fill(s, &mut self.buf);
        let b = &self.buf[..n];
        let mut h: u32 = 0x811c9dc5;
        for &x in b { h = (h ^ x as u32).wrapping_mul(0x01000193); }
        h ^= h >> 15; h = h.wrapping_mul(0x2c1b3c6d); h ^= h >> 12;
        let mut i = h as usize & self.mask;
        loop {
            let off = self.slot[i] as usize;
            if off == 0 { break; }
            if self.hash[i] == h && self.arena[off] as usize == n && &self.arena[off + 1..off + 1 + n] == b { return true; }
            i = (i + 1) & self.mask;
        }
        if self.top + n + 1 > self.arena.len() { let l = self.arena.len() * 2; self.arena.resize(l, 0); }
        self.arena[self.top] = n as u16;
        self.arena[self.top + 1..self.top + 1 + n].copy_from_slice(b);
        self.slot[i] = self.top as u32; self.hash[i] = h; self.top += n + 1;
        self.n += 1;
        if self.n * 2 > self.mask + 1 { self.grow(); }
        false
    }
}

#[inline]
pub fn rm_hand(s: &mut State, k: u8) {
    match s.hand.index_of(k) {
        Some(i) => { s.hand.remove(i); }
        None => panic!("rmHand: {} not in hand", KN[k as usize]),
    }
}
#[inline]
pub fn find_perm(s: &State, k: u8) -> i32 {
    for (i, &c) in s.bf.iter().enumerate() { if (c & 255) as u8 == k { return i as i32; } }
    -1
}
#[inline]
pub fn count_arts(s: &State) -> i32 { s.bf.iter().filter(|&&c| kt((c & 255) as u8) & T_ART != 0).count() as i32 }
#[inline]
pub fn lib_avail(s: &State, ctx: &Ctx, k: u8) -> bool {
    let mut n = ctx.lib[k as usize] as i32;
    if n <= 0 { return false; }
    for &x in s.taken.iter() { if x == k { n -= 1; } }
    n > 0
}

/// Tap everything whose mana is free to float. Sources with a real choice or a one-shot use stay explicit.
pub fn normalize(s: &mut State) {
    if s.ph != 1 { return; }
    let mut changed = true;
    while changed {
        changed = false;
        for i in 0..s.bf.len() {
            let c = s.bf[i];
            if c & TAP != 0 { continue; }
            let mut t: i32 = -1;
            let mut n = 1;
            match (c & 255) as u8 {
                PLAINS | LANDW | MDFC | DEN | SIGNET | DIAMOND | TOOTH => t = PW as i32,
                TOMB | CITY | SOLRING => { t = PC as i32; n = 2; }
                WORKSHOP => { t = PA as i32; n = 3; }
                LANDC | SAGA => t = PC as i32,
                CAVERNS => t = if (c >> 10) != 0 { PW as i32 } else { PC as i32 },
                CAVERN => t = PV as i32,
                GHALL => t = PH as i32,
                FILTER | LENS => t = PF as i32,
                CHROME => { if (c >> 10) != 0 { t = PW as i32; } }
                OPAL => { if count_arts(s) >= 3 { t = PW as i32; } }
                _ => {}
            }
            if t >= 0 { s.bf[i] |= TAP; s.pool[t as usize] += n; changed = true; }
        }
    }
}
pub fn start_main(s: &mut State) {
    s.ph = 1;
    let mut i = s.bf.len() as i32 - 1;
    while i >= 0 {
        let iu = i as usize;
        let c = s.bf[iu]; let k = (c & 255) as u8; let x = c >> 10;
        if k == RELIC && x != 0 { s.pool[PW] += x as i32; s.bf[iu] = RELIC as u16 | (c & TAP); }
        else if k == SAGA {
            // chapter III: tap it for mana with the trigger on the stack, then it fetches and is sacrificed
            if x + 1 >= 3 { if c & TAP == 0 { s.pool[PC] += 1; } s.bf.remove(iu); s.saga = 1; }
            else { s.bf[iu] = SAGA as u16 | (c & TAP) | ((x + 1) << 10); }
        }
        i -= 1;
    }
    normalize(s);
}
pub fn end_turn(s: &State) -> State {
    let mut ns = *s;
    ns.pool = [0; NP]; ns.t += 1; ns.ph = 0; ns.land = 0;
    for i in 0..ns.bf.len() {
        let mut c = ns.bf[i]; let k = (c & 255) as u8;
        if k == RELIC && c & TAP == 0 { c = RELIC as u16 | (((c >> 10) + 1) << 10); } // unused Coalition Relic: charge it instead
        ns.bf[i] = if k == VAULT || k == GRIM || k == BASALT { c } else { c & !TAP };
    }
    ns
}
pub fn draw_into(ns: &mut State, ctx: &Ctx, card: i32) {
    if ns.top != -1 { ns.hand.ins_sorted(ns.top as u8); ns.top = -1; }
    else if card >= 0 { ns.hand.ins_sorted(card as u8); }
    else if let Some(f) = ctx.fut.as_ref().filter(|f| (ns.fi as usize) < f.len()) { let k = f[ns.fi as usize]; ns.fi += 1; ns.hand.ins_sorted(k); }
    else { ns.unk += 1; }
}
pub fn apply_draw(s: &State, ctx: &Ctx, card: i32) -> State {
    let mut ns = *s;
    draw_into(&mut ns, ctx, card);
    start_main(&mut ns);
    ns
}

// ---------------------------------------------------------------- actions
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act { Win, Land, Cast, Tutor, Saga, Mana, Untap, Copy, Led, Charge, Purse, Pass, Draw, Caverns, Start }
impl Act {
    pub fn name(self) -> &'static str {
        match self {
            Act::Win => "win", Act::Land => "land", Act::Cast => "cast", Act::Tutor => "tutor", Act::Saga => "saga", Act::Mana => "mana",
            Act::Untap => "untap", Act::Copy => "copy", Act::Led => "led", Act::Charge => "charge", Act::Purse => "purse", Act::Pass => "pass",
            Act::Draw => "draw", Act::Caverns => "caverns", Act::Start => "start",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cls { None, Free, FreeX, Pass, Draw, Tut, Land, Rock, Store, Mana, Gtap }
impl Cls {
    /// The greedy development classes of the fallback.
    pub fn greedy(self) -> bool { matches!(self, Cls::Land | Cls::Free | Cls::Gtap | Cls::Rock | Cls::Store | Cls::Pass | Cls::Draw) }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rand { None, Draw, Purse }

/// One planner step. `k == -1` stands for an absent `k`, `via == 0` / `mk == 0` for none.
#[derive(Clone, Copy, Debug)]
pub struct Action {
    pub t: Act,
    pub k: i32,
    pub via: i32,
    pub x: Option<i32>,
    pub mk: i32,
    pub lib: bool,
    pub cls: Cls,
    pub rand: Rand,
    pub win: bool,
    pub med: i32,
    pub pool: Pool,
    pub cav: bool,
    pub sil: bool,
    /// order of the action lists in expandMain (group << 8 | rank)
    ord: u16,
    /// the position after the step (for a win: the position it is cast from)
    pub s: State,
}
impl Action {
    #[inline]
    fn new(t: Act, cls: Cls, s: State) -> Self {
        Action { t, k: -1, via: 0, x: None, mk: 0, lib: false, cls, rand: Rand::None, win: false, med: 0, pool: [0; NP], cav: false, sil: false, ord: 0, s }
    }
    #[inline]
    fn k(mut self, k: u8) -> Self { self.k = k as i32; self }
    #[inline]
    fn via(mut self, v: u8) -> Self { self.via = v as i32; self.lib = v != 0; self }
    #[inline]
    fn x(mut self, x: i32) -> Self { self.x = Some(x); self }
    #[inline]
    fn lib(mut self) -> Self { self.lib = true; self }
    #[inline]
    fn tutor(k: u8, mk: u8, s: State) -> Self { let mut a = Action::new(Act::Tutor, Cls::Tut, s).k(k); a.mk = mk as i32; a.lib = true; a }
    #[inline]
    fn ord(mut self, g: u16, rank: i8) -> Self { self.ord = (g << 8) | (rank as u8 as u16); self }
}

// ---------------------------------------------------------------- context
pub struct Ctx {
    pub lib: [i16; NK],
    pub max_nodes: f64,
    pub not_first: bool,
    pub fut: Option<Vec<u8>>,
    pub budget_hit: bool,
    pub nodes: u64,
    pub hope: bool,
    pub need_prot: bool,
    pub want_prot: bool,
    pub simdebug: bool,
    seen: Seen,
    bufs: Vec<Vec<Action>>,
}
pub fn make_ctx(_deck: &Deck, cfg: &Cfg) -> Ctx {
    Ctx {
        lib: [0; NK], max_nodes: cfg.max_nodes, not_first: true, fut: None, budget_hit: false, nodes: 0, hope: false, need_prot: false, want_prot: false,
        simdebug: std::env::var_os("SIMDEBUG").map_or(false, |v| !v.is_empty()),
        seen: Seen::default(), bufs: Vec::new(),
    }
}

// ---------------------------------------------------------------- move generation
pub fn expand(s: &State, ctx: &Ctx, target: i32) -> Vec<Action> {
    let mut out = Vec::new();
    expand_into(s, ctx, target, &mut out);
    out
}
#[inline(never)]
pub fn expand_into(s: &State, ctx: &Ctx, target: i32, out: &mut Vec<Action>) {
    out.clear();
    if s.ph == 1 { expand_main(s, ctx, target, out) } else if s.ph == 0 { expand_upkeep(s, ctx, out) } else { expand_pregame(s, ctx, out) }
}
fn expand_pregame(s: &State, ctx: &Ctx, out: &mut Vec<Action>) {
    if ctx.not_first && s.hand.contains(&CAVERNS) {
        let mut kinds: Vec<u8> = Vec::new();
        for &k in s.hand.iter() { if !kinds.contains(&k) { kinds.push(k); } }
        kinds.retain(|&k| k != CAVERNS);
        kinds.sort_by_key(|&k| KEEP_PRI[k as usize]);
        for x in kinds {
            let mut ns = *s; rm_hand(&mut ns, CAVERNS); rm_hand(&mut ns, x); ns.bf.push(CAVERNS as u16 | (1 << 10)); ns.ph = 0;
            let cls = if KEEP_PRI[x as usize] <= 20 { Cls::Free } else { Cls::FreeX };
            out.push(Action::new(Act::Caverns, cls, ns).k(CAVERNS).x(x as i32));
        }
    }
    let mut ns = *s; ns.ph = 0;
    out.push(Action::new(Act::Start, Cls::Pass, ns));
}
pub fn white_source(s: &State, c: u16) -> bool {
    match (c & 255) as u8 {
        PLAINS | LANDW | MDFC | DEN | SIGNET | DIAMOND | TOOTH | PETAL | TREASURE | RELIC | RUINS => true,
        CAVERNS | CHROME => (c >> 10) > 0,
        OPAL => count_arts(s) >= 3,
        _ => false,
    }
}
fn expand_upkeep(s: &State, ctx: &Ctx, out: &mut Vec<Action>) {
    out.push(Action::new(Act::Draw, Cls::Draw, apply_draw(s, ctx, -1)));
    if s.top == -1 && s.hand.contains(&ETUTOR) {
        let mut seen: SVec<u16, 64> = SVec::new();
        for i in 0..s.bf.len() {
            let c = s.bf[i];
            if c & TAP != 0 || seen.contains(&c) || !white_source(s, c) { continue; }
            seen.push(c);
            let mut ns = *s; rm_hand(&mut ns, ETUTOR);
            let k = (c & 255) as u8;
            if k == PETAL || k == TREASURE { ns.bf.remove(i); } else { ns.bf[i] |= TAP; }
            ns.top = W_AE as i32;
            out.push(Action::tutor(ETUTOR, W_AE, ns));
        }
    }
}
/// Generous upper bound on the mana this state could still make this turn (used only to cut hopeless last-turn branches).
pub fn burst_bound(s: &State) -> i32 {
    let mut n = 0; for i in 0..NP { n += s.pool[i]; }
    let mut keys = 0;
    for &c in s.bf.iter() {
        let k = (c & 255) as u8; let tapped = c & TAP != 0;
        match k {
            PETAL | TREASURE | ELD => n += 1,
            LED => n += 3,
            VAULT | GRIM | BASALT => { if !tapped { n += 3; } }
            VEIN | RUINS | FARM => { if !tapped { n += 2; } }
            GARDENS => { if !tapped { n += 3; } }
            TOOTH => n += 1,
            RELIC | AMULET => { if !tapped { n += 1; } }
            KEY | TEZ => { if !tapped { keys += 1; } }
            PURSE => { if !tapped { n += 4; } }
            MOONKEY | MAP => { if !tapped { n += 3; } }
            MEDALLION => n += 1,
            OPAL => { if !tapped { n += 1; } }
            _ => {}
        }
    }
    let mut land_best = 0;
    for &k in s.hand.iter() {
        if kt(k) & T_LAND != 0 || k == MDFC {
            land_best = land_best.max(if k == WORKSHOP || k == GARDENS { 3 } else if k == TOMB || k == CITY { 2 } else { 1 });
            continue;
        }
        if k == KEY || k == TEZ { keys += 1; continue; }
        if k == W_LAND { land_best = 3; continue; }
        if kt(k) & T_ART != 0 || is_wild(k as i32) { n += 3; }
    }
    if s.land == 0 { n += land_best; }
    n += keys * 3;
    if s.saga != 0 { n += 3; }
    n
}

// output groups of expandMain, in the order the lists are concatenated
const G_LAND: u16 = 0;
const G_FREE: u16 = 1;
const G_GTAP: u16 = 2;
const G_ROCK: u16 = 3;
const G_STORE: u16 = 4;
const G_PASS: u16 = 5;
const G_MANA: u16 = 6;
const G_TUT: u16 = 7;

/// Tapped artifacts worth untapping (Manifold Key, Tezzeret).
fn untap_targets(bf: &[u16]) -> SVec<u8, 8> {
    let mut res: SVec<u8, 8> = SVec::new();
    let mut w_rock: i32 = -1;
    let mut seen: SVec<u8, 8> = SVec::new();
    for (j, &c) in bf.iter().enumerate() {
        if c & TAP == 0 { continue; }
        let k = (c & 255) as u8;
        if k == VAULT || k == GRIM || k == BASALT || k == SOLRING {
            if !seen.contains(&k) { seen.push(k); res.push(j as u8); }
        } else if w_rock < 0 && (k == SIGNET || k == TOOTH || k == DIAMOND || k == DEN || k == RELIC || (k == CHROME && (c >> 10) != 0) || k == OPAL) {
            w_rock = j as i32;
        }
    }
    if w_rock >= 0 { res.push(w_rock as u8); }
    res
}

fn expand_main(s: &State, ctx: &Ctx, target: i32, out: &mut Vec<Action>) {
    let bf = &s.bf[..];
    let hand = &s.hand[..];
    let (mut med, mut n_art, mut has_city, mut opal_on) = (0, 0, false, false);
    for &c in bf {
        let k = (c & 255) as u8;
        if k == MEDALLION { med += 1; }
        if kt(k) & T_ART != 0 { n_art += 1; }
        if k == CITY { has_city = true; }
        if k == OPAL { opal_on = true; }
    }
    if dack_castable(&s.pool, med) {
        // protection: Cavern of Souls mana on Dack (cannot be countered), or Silence / Orim's Chant cast first with a spare white
        let cav = s.pool[PV] > 0;
        let mut sil = false;
        if s.pool[PW] > 0 && hand.contains(&SILENCE) { let mut sp = s.pool; sp[PW] -= 1; sil = dack_castable(&sp, med); }
        if !ctx.need_prot || cav || sil {
            let mut a = Action::new(Act::Win, Cls::None, *s);
            a.win = true; a.med = med; a.pool = s.pool; a.cav = cav; a.sil = sil;
            out.push(a);
            return;
        }
    }
    if s.t >= target && burst_bound(s) < 6 - med { return; }

    // ---- Urza's Saga chapter III: an artifact with mana cost {0} or {1} enters the battlefield
    if s.saga != 0 {
        for &k in SAGA_FETCH.iter() {
            if !lib_avail(s, ctx, k) { continue; }
            let mut base = *s; base.saga = 0; base.taken.ins_sorted(k);
            if k == CHROME {
                let mut last: i32 = -1; let mut any = false;
                for &x in hand {
                    if x as i32 == last { continue; }
                    last = x as i32;
                    if kt(x) & T_WHITE == 0 { continue; }
                    let mut ns = base; rm_hand(&mut ns, x); ns.bf.push(CHROME as u16 | (1 << 10)); normalize(&mut ns);
                    out.push(Action::new(Act::Saga, Cls::Free, ns).k(k).x(x as i32).lib());
                    any = true;
                }
                if any { continue; }
            }
            if k == DIAMOND {
                let mut last: i32 = -1;
                for &x in hand {
                    if x as i32 == last { continue; }
                    last = x as i32;
                    if kt(x) & T_LAND == 0 { continue; }
                    let mut ns = base; rm_hand(&mut ns, x); ns.bf.push(DIAMOND as u16); normalize(&mut ns);
                    out.push(Action::new(Act::Saga, Cls::Free, ns).k(k).x(x as i32).lib());
                }
                continue;
            }
            base.bf.push(k as u16); normalize(&mut base);
            out.push(Action::new(Act::Saga, Cls::Free, base).k(k).lib());
        }
        if out.is_empty() {
            let mut ns = *s; ns.saga = 0;
            let mut a = Action::new(Act::Saga, Cls::Free, ns); a.k = -1;
            out.push(a);
        }
        return;
    }
    // ---- forced plays: free artifacts with no choice attached
    for &k in hand {
        if FORCED_FREE[k as usize] {
            let mut ns = *s; rm_hand(&mut ns, k); ns.bf.push(k as u16); normalize(&mut ns);
            out.push(Action::new(Act::Cast, Cls::Free, ns).k(k));
            return;
        }
    }
    let later = s.t < target; // store actions and passing only matter if there is a later turn
    let opal_wanted = (opal_on || hand.contains(&OPAL)) && n_art < 3;

    // ---- candidate cards: real hand cards plus every card a tutor wildcard could be
    let mut cands: SVec<(u8, u8), 128> = SVec::new();
    {
        let mut last: i32 = -1;
        for &k in hand {
            if k as i32 == last { continue; }
            last = k as i32;
            if is_wild(k as i32) { for &x in wt(k) { if lib_avail(s, ctx, x) { cands.push((x, k)); } } }
            else { cands.push((k, 0)); }
        }
    }
    let mut real_land_playable = false;
    for &(k, via) in cands.iter() {
        let src = if via != 0 { via } else { k };
        if kt(k) & T_LAND != 0 || k == MDFC {
            // genLand
            if s.land != 0 { continue; }
            let mut ns = *s; rm_hand(&mut ns, src); if via != 0 { ns.taken.ins_sorted(k); }
            if has_city { let i = find_perm(&ns, CITY); ns.bf.remove(i as usize); }
            ns.bf.push(if k == FARM { FARM as u16 | TAP | (2 << 10) } else if k == RUINS { RUINS as u16 | TAP } else if k == SAGA { SAGA as u16 | (1 << 10) } else { k as u16 });
            ns.land = 1; normalize(&mut ns);
            out.push(Action::new(Act::Land, Cls::Land, ns).k(k).via(via).ord(G_LAND, LAND_RANK[k as usize]));
            if via == 0 { real_land_playable = true; }
            continue;
        }
        match k {
            DIAMOND => {
                let mut n_lands = 0; for &x in hand { if kt(x) & T_LAND != 0 { n_lands += 1; } }
                let mut opts: SVec<u8, 40> = SVec::new(); let mut last: i32 = -1;
                for &x in hand { if x as i32 == last || kt(x) & T_LAND == 0 { continue; } last = x as i32; opts.push(x); }
                opts.sort_by(|&a, &b| LAND_RANK[b as usize].cmp(&LAND_RANK[a as usize])); // discard the worst land first
                for &x in opts.iter() {
                    let mut ns = *s; rm_hand(&mut ns, src); if via != 0 { ns.taken.ins_sorted(k); } rm_hand(&mut ns, x); ns.bf.push(DIAMOND as u16); normalize(&mut ns);
                    let cls = if n_lands >= 2 { Cls::Free } else { Cls::FreeX };
                    out.push(Action::new(Act::Cast, cls, ns).k(k).via(via).x(x as i32).ord(G_FREE, 0));
                }
            }
            CHROME => {
                let mut opts: SVec<u8, 40> = SVec::new(); let mut last: i32 = -1;
                for &x in hand { if x as i32 == last { continue; } last = x as i32; if kt(x) & T_WHITE != 0 { opts.push(x); } }
                opts.sort_by(|&a, &b| KEEP_PRI[a as usize].cmp(&KEEP_PRI[b as usize]).then(b.cmp(&a)));
                for &x in opts.iter() {
                    let mut ns = *s; rm_hand(&mut ns, src); if via != 0 { ns.taken.ins_sorted(k); } rm_hand(&mut ns, x); ns.bf.push(CHROME as u16 | (1 << 10)); normalize(&mut ns);
                    let cls = if KEEP_PRI[x as usize] <= 20 { Cls::Free } else { Cls::FreeX };
                    out.push(Action::new(Act::Cast, cls, ns).k(k).via(via).x(x as i32).ord(G_FREE, 0));
                }
                if opal_wanted {
                    let mut ns = *s; rm_hand(&mut ns, src); if via != 0 { ns.taken.ins_sorted(k); } ns.bf.push(CHROME as u16); normalize(&mut ns);
                    out.push(Action::new(Act::Cast, Cls::FreeX, ns).k(k).via(via).ord(G_FREE, 0));
                }
            }
            PETAL | LED | OPAL | AMULET => { // only reached via a wildcard
                let mut ns = *s; rm_hand(&mut ns, via); ns.taken.ins_sorted(k); ns.bf.push(k as u16); normalize(&mut ns);
                let mut a = Action::new(Act::Cast, Cls::Free, ns).k(k).via(via).ord(G_FREE, 0); a.lib = true;
                out.push(a);
            }
            ART1 | ART2 | SOLRING | VAULT | KEY | MAP | GRIM | SIGNET | LENS | MEDALLION | PURSE | MOONKEY | BASALT | TOOTH | RELIC | TEZ => {
                if (k == ART1 || k == ART2) && !opal_wanted { continue; } // only worth casting for metalcraft
                for p in pay(&s.pool, KG[k as usize], 0, 0, k != TEZ).iter() {
                    let mut ns = *s; ns.pool = *p; rm_hand(&mut ns, src); if via != 0 { ns.taken.ins_sorted(k); } ns.bf.push(k as u16); normalize(&mut ns);
                    let cls = if k == ART1 || k == ART2 || k == MAP { Cls::FreeX } else { Cls::Rock };
                    out.push(Action::new(Act::Cast, cls, ns).k(k).via(via).ord(G_ROCK, ROCK_RANK[k as usize]));
                }
            }
            ETUTOR => {
                if s.top != -1 { continue; }
                for p in pay(&s.pool, 0, 1, 0, false).iter() {
                    let mut ns = *s; ns.pool = *p; rm_hand(&mut ns, k); ns.top = W_AE as i32;
                    out.push(Action::tutor(k, W_AE, ns).ord(G_TUT, 0));
                }
            }
            WAIL => { // {1}{C}: an Eldrazi Scion that can be sacrificed for {C} on a later turn
                if !later { continue; }
                for p in pay(&s.pool, 1, 0, 1, false).iter() {
                    let mut ns = *s; ns.pool = *p; rm_hand(&mut ns, k); ns.bf.push(ELD as u16);
                    out.push(Action::new(Act::Cast, Cls::Store, ns).k(k).ord(G_STORE, 0));
                }
            }
            KCMD => { // {X}{C}{C}: X Eldrazi Spawn (mana for a later turn) and draw a card. X = everything left over.
                if !later { continue; }
                if let Some(p) = pay(&s.pool, 0, 0, 2, false).iter().next() {
                    let x = p[PC] + p[PW] + p[PV] + p[PF] + p[PH];
                    let mut ns = *s; ns.pool = [0, 0, p[PA], p[PD], 0, 0, 0]; rm_hand(&mut ns, k);
                    for _ in 0..x { ns.bf.push(ELD as u16); }
                    let known = ns.top != -1;
                    if known { ns.hand.ins_sorted(ns.top as u8); ns.top = -1; } else { ns.unk += 1; } // a mid-turn draw is always an unknown card to the planner
                    let mut a = Action::new(Act::Cast, Cls::Store, ns).k(k).x(x).ord(G_STORE, 0);
                    if !known { a.rand = Rand::Draw; }
                    out.push(a);
                    // which mana pays for it does not matter: everything is spent
                }
            }
            _ => {}
        }
    }
    // ---- permanents with explicit abilities
    let mut seen_code: SVec<u16, 64> = SVec::new();
    for i in 0..bf.len() {
        let c = bf[i];
        if seen_code.contains(&c) { continue; }
        seen_code.push(c);
        let k = (c & 255) as u8; let tapped = c & TAP != 0; let x = (c >> 10) as i32;
        let mana = |a: Action| a.ord(G_MANA, 0);
        match k {
            PETAL | TREASURE => { let mut ns = *s; ns.bf.remove(i); ns.pool[PW] += 1; normalize(&mut ns); out.push(mana(Action::new(Act::Mana, Cls::Mana, ns).k(k))); }
            ELD => { let mut ns = *s; ns.bf.remove(i); ns.pool[PC] += 1; out.push(mana(Action::new(Act::Mana, Cls::Mana, ns).k(k))); }
            LED => { let mut ns = *s; ns.bf.remove(i); ns.hand.clear(); ns.unk = 0; ns.pool[PW] += 3; normalize(&mut ns); out.push(mana(Action::new(Act::Led, Cls::Mana, ns).k(k))); }
            VAULT | GRIM | BASALT => if !tapped { let mut ns = *s; ns.bf[i] |= TAP; ns.pool[PC] += 3; out.push(mana(Action::new(Act::Mana, Cls::Mana, ns).k(k))); },
            VEIN => if !tapped {
                let mut ns = *s; ns.bf[i] |= TAP; ns.pool[PC] += 1; out.push(mana(Action::new(Act::Mana, Cls::Mana, ns).k(k)));
                let mut n2 = *s; n2.bf.remove(i); n2.pool[PC] += 2; out.push(mana(Action::new(Act::Mana, Cls::Mana, n2).k(k).x(1)));
            },
            RUINS => if !tapped {
                let mut ns = *s; ns.bf[i] |= TAP; ns.pool[PW] += 1; out.push(mana(Action::new(Act::Mana, Cls::Mana, ns).k(k)));
                let mut n2 = *s; n2.bf.remove(i); n2.pool[PW] += 2; out.push(mana(Action::new(Act::Mana, Cls::Mana, n2).k(k).x(1)));
            },
            FARM => if !tapped && x > 0 {
                let mut ns = *s; ns.pool[PW] += 2;
                if x == 1 { ns.bf.remove(i); } else { ns.bf[i] = FARM as u16 | TAP | (((x - 1) as u16) << 10); }
                out.push(mana(Action::new(Act::Mana, Cls::Mana, ns).k(k)));
            },
            TOOTH => { let mut ns = *s; ns.bf.remove(i); ns.pool[PW] += if tapped { 1 } else { 2 }; normalize(&mut ns); out.push(mana(Action::new(Act::Mana, Cls::Mana, ns).k(k).x(1))); }
            RELIC => if !tapped { let mut ns = *s; ns.bf[i] |= TAP; ns.pool[PW] += 1; out.push(mana(Action::new(Act::Mana, Cls::Mana, ns).k(k))); },
            GARDENS => if !tapped { // a filter land, or {X},T: becomes a copy of an artifact with mana value X. X=0 on Lion's Eye Diamond: a second LED.
                if find_perm(s, LED) >= 0 { let mut n2 = *s; n2.bf[i] = LED as u16; out.push(mana(Action::new(Act::Copy, Cls::Mana, n2).k(k).x(LED as i32))); }
                let mut ns = *s; ns.bf[i] |= TAP; ns.pool[PF] += 1; out.push(Action::new(Act::Mana, Cls::Gtap, ns).k(k).ord(G_GTAP, 0));
            },
            AMULET => if !tapped {
                if x > 0 { let mut ns = *s; ns.bf[i] = AMULET as u16 | TAP; ns.pool[if x == 2 { PW } else { PC }] += 1; out.push(mana(Action::new(Act::Mana, Cls::Mana, ns).k(k))); }
                else if later {
                    if s.pool[PW] != 0 { let mut ns = *s; ns.pool[PW] -= 1; ns.bf[i] = AMULET as u16 | TAP | (2 << 10); out.push(Action::new(Act::Charge, Cls::Store, ns).k(k).x(2).ord(G_STORE, 0)); }
                    if s.pool[PC] != 0 { let mut ns = *s; ns.pool[PC] -= 1; ns.bf[i] = AMULET as u16 | TAP | (1 << 10); out.push(Action::new(Act::Charge, Cls::Store, ns).k(k).x(1).ord(G_STORE, 0)); }
                }
            },
            KEY => if !tapped { // {1},T: untap an artifact
                let tg = untap_targets(bf);
                if tg.is_empty() { continue; }
                for p in pay(&s.pool, 1, 0, 0, false).iter() {
                    for &j in tg.iter() {
                        let j = j as usize;
                        let mut ns = *s; ns.pool = *p; ns.bf[i] |= TAP; ns.bf[j] &= !TAP; normalize(&mut ns);
                        out.push(mana(Action::new(Act::Untap, Cls::Mana, ns).k(k).x((bf[j] & 255) as i32)));
                    }
                }
            },
            TEZ => if !tapped { // one loyalty ability a turn. 0: untap an artifact. -3 (once): artifact with mana value <= 1 to hand
                for &j in untap_targets(bf).iter() {
                    let j = j as usize;
                    let mut ns = *s; ns.bf[i] |= TAP; ns.bf[j] &= !TAP; normalize(&mut ns);
                    out.push(mana(Action::new(Act::Untap, Cls::Mana, ns).k(k).x((bf[j] & 255) as i32)));
                }
                if x == 0 && s.top == -1 {
                    let mut ns = *s; ns.bf[i] = TEZ as u16 | TAP | (1 << 10); ns.hand.ins_sorted(W_A1);
                    out.push(Action::tutor(k, W_A1, ns).ord(G_TUT, 0));
                }
            },
            PURSE => if !tapped { // {1},T: d4 Treasures. The planner only counts on the one it is sure to get.
                // On the last turn it still turns a colourless mana into a Treasure. ctx.hope: last-ditch planning that counts on rolling a 4.
                for p in pay(&s.pool, 1, 0, 0, false).iter() {
                    let mut ns = *s; ns.pool = *p; ns.bf.remove(i);
                    for _ in 0..(if ctx.hope { 4 } else { 1 }) { ns.bf.push(TREASURE as u16); }
                    normalize(&mut ns);
                    let mut a = Action::new(Act::Purse, Cls::Store, ns).k(k); a.rand = Rand::Purse;
                    out.push(a.ord(if later { G_STORE } else { G_MANA }, 0));
                }
            },
            MOONKEY => if !tapped && s.top == -1 {
                for p in pay(&s.pool, 1, 0, 0, false).iter() {
                    let mut ns = *s; ns.pool = *p; ns.bf.remove(i); ns.hand.ins_sorted(W_MA);
                    out.push(Action::tutor(k, W_MA, ns).ord(G_TUT, 0));
                }
            },
            MAP => if !tapped && s.top == -1 {
                for p in pay(&s.pool, 2, 0, 0, false).iter() {
                    let mut ns = *s; ns.pool = *p; ns.bf.remove(i); ns.hand.ins_sorted(W_LAND);
                    out.push(Action::tutor(k, W_LAND, ns).ord(G_TUT, 0));
                }
            },
            _ => {}
        }
    }
    if later && !(real_land_playable && !has_city) {
        out.push(Action::new(Act::Pass, Cls::Pass, end_turn(s)).ord(G_PASS, 0));
    }
    // the JS concatenates per-kind lists (lands and rocks each sorted by rank): a stable sort on (group, rank)
    out.sort_by_key(|a| a.ord);
}

// ---------------------------------------------------------------- planner
fn dfs(s: &State, ctx: &mut Ctx, target: i32, nodes: &mut u64, depth: usize) -> Option<Vec<Action>> {
    if ctx.seen.add(s) { return None; }
    *nodes += 1;
    if (*nodes as f64) > ctx.max_nodes { ctx.budget_hit = true; return None; }
    if ctx.bufs.len() <= depth { ctx.bufs.resize_with(depth + 1, Vec::new); }
    let mut acts = std::mem::take(&mut ctx.bufs[depth]);
    expand_into(s, ctx, target, &mut acts);
    let mut res = None;
    if let Some(a) = acts.iter().find(|a| a.win) {
        res = Some(vec![*a]);
    } else {
        for a in acts.iter() {
            if let Some(mut r) = dfs(&a.s, ctx, target, nodes, depth + 1) { r.push(*a); res = Some(r); break; }
        }
    }
    acts.clear();
    ctx.bufs[depth] = acts;
    res
}
pub fn search(s0: &State, ctx: &mut Ctx, target: i32) -> Option<Vec<Action>> {
    let mut nodes = 0u64;
    ctx.seen.reset();
    let r = dfs(s0, ctx, target, &mut nodes, 0);
    ctx.nodes += nodes;
    r.map(|mut v| { v.reverse(); v })
}
pub struct Best {
    pub plan: Vec<Action>,
    pub turn: i32,
}
/// Earliest turn on which Dack is certain to be castable using only known cards, or None.
pub fn find_best(s: &State, ctx: &mut Ctx, max_turn: i32) -> Option<Best> {
    // A later target turn only ever adds options (passing, storing mana) and prunes less, so every line the planner
    // can find for an earlier target is also there for the last one. If the search for the last turn comes up empty
    // (without running out of budget), no earlier target can succeed either: skip those searches.
    let t0 = 1.max(s.t);
    let mut p_last: Option<Vec<Action>> = None;
    if t0 < max_turn {
        let hit = ctx.budget_hit; ctx.budget_hit = false;
        p_last = search(s, ctx, max_turn);
        let ran_out = ctx.budget_hit; ctx.budget_hit = hit;
        if p_last.is_none() && !ran_out { return None; }
        if ran_out { p_last = None; }
    }
    let mut t = t0;
    while t <= max_turn {
        let found = if p_last.is_some() && t == max_turn { p_last.take() } else { search(s, ctx, t) };
        let Some(mut p) = found else { t += 1; continue };
        let w = *p.last().unwrap();
        if ctx.want_prot && !w.cav && !w.sil { // same turn, but protected, if there is such a line
            let mut could = s.hand.contains(&SILENCE) || s.hand.contains(&CAVERN) || s.top == SILENCE as i32 || is_wild(s.top) || s.hand.iter().any(|&k| is_wild(k as i32));
            if !could { for &c in s.bf.iter() { if (c & 255) as u8 == CAVERN { could = true; } } }
            if could {
                ctx.need_prot = true; let q = search(s, ctx, t); ctx.need_prot = false;
                if let Some(q) = q { p = q; }
            }
        }
        return Some(Best { plan: p, turn: t });
    }
    None
}
pub fn plan_value(r: &Best, cfg: &Cfg) -> f64 { if r.turn <= 2 { 1.0 } else { cfg.v_t3 } }
pub fn resolve_binding(steps: &[Action], i: usize) -> i32 {
    let w = steps[i].mk;
    let mut in_hand = steps[i].s.top != w;
    for a in &steps[i + 1..] {
        if a.t == Act::Draw || (a.k == KCMD as i32 && !in_hand) { in_hand = true; continue; }
        if !in_hand { continue; }
        if a.via == w { return a.k; }
        if a.t == Act::Led { return -1; }
    }
    -1
}

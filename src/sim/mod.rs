//! Goldfish simulator for Rograkh/Silas cEDH lists: how fast can the deck CAST a win attempt?
//!
//! Model summary (see README.md for the full list of assumptions):
//!  - Real mana: every unit of mana carries the set of colours it could be (U/B/R bitmask, 0 = colourless).
//!    Costs are paid exactly (BBB for Necropotence, 3BB for Ad Nauseam, ...).
//!  - Real turn structure: untap, upkeep (instant-speed top-deck tutors), draw, main, combat triggers,
//!    one land per turn, summoning sickness, Mana Vault / Grim Monolith do not untap.
//!  - Planner: exhaustive depth-first search over legal lines using ONLY known cards (future draws are
//!    unknown). Tutors fetch a "wildcard" that is bound to a real card at the point it is used.
//!  - Play: follow the planner; when no guaranteed line exists, pick the play that wins most often over
//!    sampled future draws (no peeking at the real library).
//!
//! It began as a line-for-line port of a JavaScript engine (engine/sim.js, in the git history) and for a given seed
//! plays exactly the games that engine played, which is why names, sort orders and number formatting follow JavaScript.
//! The card kinds and their tables (tables.rs) are generated from tools/kinds.js.

pub mod tables;
mod expand;
mod plan;
mod game;
mod deck;
pub mod ww;

pub use tables::*;
pub use expand::*;
pub use plan::*;
pub use game::*;
pub use deck::*;
pub use ww::{WinWeights, attempt_class_of, prot_cell, default_win_weights, line_turn, DEFAULT_WW};

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::rc::Rc;
use std::sync::LazyLock;

pub const U: u8 = 1;
pub const B: u8 = 2;
pub const R: u8 = 4;
pub const T_LAND: u16 = 1;
pub const T_ART: u16 = 2;
pub const T_CRE: u16 = 4;
pub const T_INST: u16 = 8;
pub const T_SORC: u16 = 16;
pub const T_ENCH: u16 = 32;
pub const T_PW: u16 = 64;
pub const T_LEG: u16 = 128;
pub const T_TOK: u16 = 256;

// ---------------------------------------------------------------- backup (protection for the attempt)
/// research/28_field: the protection mask is 32 bits wide (it was u16, and bits 1..32768 were all used). Bits 0..15 are the
/// pieces of before, unchanged; Flare of Duplication has bits 16 and 17.
pub type Bk = u32;
pub const P_FOW: Bk = 1;
pub const P_PACT: Bk = 2;
pub const P_FIERCE: Bk = 4;
pub const P_SWAT: Bk = 8;
pub const P_DAZE: Bk = 16;
pub const P_MISDIR: Bk = 32;
pub const P_CMDR: Bk = 64;
pub const P_MISSTEP: Bk = 128;
pub const P_CTRU: Bk = 256;
pub const P_BLAST: Bk = 512;
pub const P_FON: Bk = 1024;
/// Defense Grid on the battlefield (in hand it protects nothing)
pub const P_GRID: Bk = 2048;
/// Vexing Bauble on the battlefield, with a mana left to sacrifice it once the attempt has resolved
pub const P_BAUBLE: Bk = 4096;
/// Conqueror's Flail on one of our creatures
pub const P_FLAIL: Bk = 8192;
/// the free counterspells in hand: Vexing Bauble in play counters them as well
pub const P_HAND_FREE: Bk = P_FOW | P_PACT | P_FIERCE | P_SWAT | P_DAZE | P_MISDIR | P_CMDR | P_MISSTEP | P_SHOAL;
/// Disrupting Shoal with another blue card to exile
pub const P_SHOAL: Bk = 16384;
/// the attempt cannot be countered: Boseiju's mana paid for it, or Mistrise Village's ability was used first
pub const P_UNC: Bk = 32768;
/// research/28_field (owner's rulings, 2026-12-18): Flare of Duplication cast for free by sacrificing a nontoken red creature
/// (Rograkh) that the attempt does not need. It copies an opponent's counterspell aimed at the attempt, with the copy
/// retargeted at that counterspell (or copies our own instant or sorcery: the copy resolves if the original is countered).
/// Either way it answers one counterspell, a free counterspell of ours. Not on the lines that target Rograkh (polymorphs,
/// Proteus Staff, Lukka, Shifting Shadow): sacrificing him fizzles them.
pub const P_FLARE: Bk = 1 << 16;
/// research/28_field: Flare of Duplication hard cast ({1}{R}{R} left after the attempt), on any line; a paid counterspell
/// like Force of Negation hard cast
pub const P_FLARE_HARD: Bk = 1 << 17;
/// research/30_engine_fixes (`--splitKinds true`): the red blast that can be cast is Redirect Lightning, which also changes
/// the target of an ability (Otawara's channel, Orcish Bowmasters' trigger). Always together with P_BLAST; it adds nothing
/// to the protection cell of before (prot_cell), only to the typed bits of the result word (see optimize).
pub const P_RL: Bk = 1 << 18;
pub const PROT_FREE: Bk = P_HAND_FREE | P_GRID | P_BAUBLE | P_FLAIL | P_UNC | P_FLARE;
/// names of the bits after the sixteen of PROT_NAMES in tables.rs
pub const PROT_NAMES_X: [&str; 3] = ["Flare of Duplication (free, Rograkh sacrificed)", "Flare of Duplication (hard cast)", "(the red blast is Redirect Lightning)"];
/// The protection bits of a card in hand (PB of tables.rs, widened): Flare of Duplication has none of its own there, it is
/// decided per attempt in `backup_mask`; for the planner's "is there protection in hand" it counts as both.
#[inline]
pub fn pb(k: u8) -> Bk { if k == FLARE { P_FLARE | P_FLARE_HARD } else { PB[k as usize] as Bk } }

#[inline]
pub fn kt(k: u8) -> u16 { KT[k as usize] }
#[inline]
pub fn km(k: u8) -> u8 { KM[k as usize] }
#[inline]
pub fn is_blank(k: u8) -> bool { (k >= BLANK0 && k < NEW0) || k == REMORA || k == RHYSTIC }
pub fn bk_level(m: Bk) -> u8 { if m & PROT_FREE != 0 { 2 } else if m != 0 { 1 } else { 0 } }
pub fn prot_names(m: Bk) -> Vec<&'static str> {
    let mut v: Vec<&'static str> = (0..PROT_NAMES.len()).filter(|i| m & (1 << i) != 0).map(|i| PROT_NAMES[i]).collect();
    for (i, n) in PROT_NAMES_X.iter().enumerate() { if m & (1 << (16 + i)) != 0 { v.push(n); } }
    v
}
/// Overmaster only protects an instant or sorcery. Its bit is the red blasts' own: for any other attempt it counts for
/// nothing, unless a red blast is in hand as well.
pub fn spell_only(bk: Bk, hand: &Hand, k: u8) -> Bk {
    if bk & P_BLAST != 0 && kt(k) & (T_INST | T_SORC) == 0 && !hand.contains(&BLAST_R) && !hand.contains(&REDIRL) { bk & !(P_BLAST | P_RL) } else { bk }
}
pub fn kid(key: &str) -> Option<u8> { KN.iter().position(|&k| k == key).map(|i| i as u8) }

// ---------------------------------------------------------------- fixed-capacity vectors (states are copied, never allocated)
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct IVec<T: Copy + Default, const N: usize> {
    len: u8,
    a: [T; N],
}
impl<T: Copy + Default, const N: usize> Default for IVec<T, N> {
    fn default() -> Self { IVec { len: 0, a: [T::default(); N] } }
}
impl<T: Copy + Default + PartialEq + PartialOrd, const N: usize> IVec<T, N> {
    pub fn from_slice(s: &[T]) -> Self {
        assert!(s.len() <= N, "capacity {N} exceeded");
        let mut v = Self::default();
        v.a[..s.len()].copy_from_slice(s);
        v.len = s.len() as u8;
        v
    }
    #[inline]
    pub fn push(&mut self, x: T) {
        assert!((self.len as usize) < N, "capacity {N} exceeded");
        self.a[self.len as usize] = x;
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
    /// Insert keeping ascending order (after equal elements), as insSorted does.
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
impl<T: Copy + Default, const N: usize> std::ops::Deref for IVec<T, N> {
    type Target = [T];
    #[inline]
    fn deref(&self) -> &[T] { &self.a[..self.len as usize] }
}
impl<T: Copy + Default, const N: usize> std::ops::DerefMut for IVec<T, N> {
    #[inline]
    fn deref_mut(&mut self) -> &mut [T] { &mut self.a[..self.len as usize] }
}
impl<T: Copy + Default + std::fmt::Debug, const N: usize> std::fmt::Debug for IVec<T, N> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.debug_list().entries(self.iter()).finish() }
}

pub type Hand = IVec<u8, 48>;
pub type Bf = IVec<u16, 56>;
pub type Pool = [i32; 8];

// ---------------------------------------------------------------- state
// Permanent code: kind | tapped<<8 | summoningSick<<9 | extra<<10
//   extra: Chrome Mox = imprinted colour mask; Caverns = luck counter; Needle = depletion counters;
//          Amulet = stored colour (1=U 2=B 3=R 4=C); creature = Paradise Mantle attached; Mantle = attached flag.
pub const TAP: u16 = 256;
pub const SICK: u16 = 512;

/// One position. `dug`: Tainted Pact or Demonic Consultation has been cast as a tutor in this line. They exile an
/// unknown part of the library, so a line cannot count on finding anything else in it afterwards.
#[derive(Clone, Copy, Default, Debug)]
pub struct St {
    pub t: i32,
    pub ph: i32,
    pub hand: Hand,
    pub unk: i32,
    pub top: i32,
    pub bf: Bf,
    pub pool: Pool,
    pub land: i32,
    pub pend: i32,
    pub rog_n: i32,
    pub sil_n: i32,
    pub taken: Hand,
    pub fi: i32,
    pub dug: i32,
    /// Griselbrand is in the graveyard (Entomb, Buried Alive, a discard): the reanimation spells find him, the polymorphs do not
    pub gy: i32,
    /// Cards in our graveyard, for the natural Underworld Breach win (`breach_win` in expand.rs). Counted only when that
    /// win is on (otherwise always 0, so positions are told apart exactly as before), and only for cards known to go
    /// there: spent instants and sorceries, sacrificed Lotus Petals, fetch and other sacrificed lands, discards. Kept at
    /// no more than `Ctx::gyn_cap`, as nothing needs more.
    pub gyn: i32,
    /// Only inside move generation: the free counterspell that An Offer You Can't Refuse countered in response to the spell
    /// being cast (see `Gen::offer_riders`). Moved to `Act::offer` and cleared before the position leaves `expand`.
    pub rider: u8,
}

pub fn mk_state(hand: &[u8]) -> St {
    let mut h: Vec<u8> = hand.to_vec();
    h.sort();
    St { t: 1, ph: -1, hand: Hand::from_slice(&h), unk: 0, top: -1, bf: Bf::default(), pool: [0; 8], land: 0, pend: 0, rog_n: 0, sil_n: 0, taken: Hand::default(), fi: 0, dug: 0, gy: 0, gyn: 0, rider: 0 }
}

pub fn rm_hand(s: &mut St, k: u8) {
    match s.hand.index_of(k) {
        Some(i) => { s.hand.remove(i); }
        None => panic!("rmHand: {} not in hand", KN[k as usize]),
    }
}
#[inline]
pub fn find_perm(s: &St, k: u8) -> i32 {
    for i in 0..s.bf.len() { if (s.bf[i] & 255) as u8 == k { return i as i32; } }
    -1
}
pub fn remove_perm(s: &mut St, i: usize) {
    let c = s.bf.remove(i);
    let k = (c & 255) as u8;
    if kt(k) & T_CRE != 0 && (c >> 10) & 1 != 0 {
        let j = find_perm(s, MANTLE);
        if j >= 0 { let j = j as usize; s.bf[j] = MANTLE as u16 | (s.bf[j] & TAP); }
    }
    if kt(k) & T_CRE != 0 && (c >> 10) & 2 != 0 { // Conqueror's Flail falls off
        let j = find_perm(s, FLAIL);
        if j >= 0 { let j = j as usize; s.bf[j] = FLAIL as u16 | (s.bf[j] & TAP); }
    }
    if kt(k) & T_CRE != 0 { // Shifting Shadow goes with the creature it is on
        let j = find_perm(s, SHADOW);
        if j >= 0 { s.bf.remove(j as usize); }
    }
}
pub fn count_arts(s: &St) -> i32 { s.bf.iter().filter(|&&c| kt((c & 255) as u8) & T_ART != 0).count() as i32 }
pub fn count_cre(s: &St) -> i32 { s.bf.iter().filter(|&&c| kt((c & 255) as u8) & T_CRE != 0).count() as i32 }
pub fn legend_mask(s: &St) -> i32 {
    let mut m = 0;
    for &c in s.bf.iter() {
        let t = kt((c & 255) as u8);
        if t & T_LEG != 0 && t & (T_CRE | T_PW) != 0 { m |= km((c & 255) as u8) as i32; }
    }
    m
}
#[inline]
pub fn lib_avail(s: &St, ctx: &Ctx, k: u8) -> bool {
    let mut n = ctx.lib[k as usize] as i32;
    if n <= 0 { return false; }
    for &x in s.taken.iter() { if x == k { n -= 1; } }
    n > 0
}
/// `n` more cards in our graveyard (only counted when the natural Breach win is on, see `St::gyn`).
#[inline]
pub fn gy_add(s: &mut St, ctx: &Ctx, n: i32) {
    if ctx.breach && n > 0 { s.gyn = (s.gyn + n).min(ctx.gyn_cap); }
}
/// A card of the natural Breach line itself.
#[inline]
pub fn breach_piece(k: u8) -> bool { k == BREACH || k == LED || k == BFREEZE }

// ---------------------------------------------------------------- mana payment
// pool[m] = number of floating mana units whose possible colours are bitmask m (m=0: colourless only).
// MINTAB[c][present] = the least-flexible unit types that can pay one pip of colour c (c=0: generic, coloured units only).
const CIDX: [usize; 5] = [0, 1, 2, 0, 3];
pub static MINTAB: LazyLock<Vec<Vec<Vec<u8>>>> = LazyLock::new(|| {
    let mut t = vec![vec![Vec::new(); 128]; 4];
    for c in [0u8, 1, 2, 4] {
        for pres in 0..128usize {
            let mut res = Vec::new();
            for m in 1..8u8 {
                if pres & (1 << (m - 1)) == 0 { continue; }
                if c != 0 && m & c == 0 { continue; }
                let mut dominated = false;
                for m2 in 1..8u8 {
                    if m2 == m || pres & (1 << (m2 - 1)) == 0 { continue; }
                    if c != 0 && m2 & c == 0 { continue; }
                    if m2 & m == m2 { dominated = true; break; }
                }
                if !dominated { res.push(m); }
            }
            t[CIDX[c as usize]][pres] = res;
        }
    }
    t
});
#[inline]
pub fn mintab(c: u8, pres: usize) -> &'static [u8] { &MINTAB[CIDX[c as usize]][pres] }
#[inline]
pub fn present_bits(p: &Pool) -> usize {
    let mut b = 0;
    for m in 1..8 { if p[m] != 0 { b |= 1 << (m - 1); } }
    b
}
/// q.join('') of the JavaScript version: the pools are told apart by their decimal digits run together, so
/// [1,11,..] and [11,1,..] count as the same pool there. Kept, so the port pays exactly as the original did.
fn join_key(q: &Pool, out: &mut Vec<u8>) {
    out.clear();
    for &v in q.iter() {
        if v < 0 { out.push(b'-'); }
        let mut d = [0u8; 12];
        let mut n = 0;
        let mut x = (v as i64).abs();
        loop { d[n] = (x % 10) as u8; n += 1; x /= 10; if x == 0 { break; } }
        for i in (0..n).rev() { out.push(b'0' + d[i]); }
    }
}
fn pay_n(pools: Vec<Pool>, c: u8, n: i32) -> Vec<Pool> {
    let mut cur = pools;
    let mut key = Vec::with_capacity(32);
    for _ in 0..n {
        let mut nxt = Vec::new();
        let dedupe = cur.len() > 1;
        let mut seen: Vec<Vec<u8>> = Vec::new();
        for p in &cur {
            for &m in mintab(c, present_bits(p)) {
                let mut q = *p;
                q[m as usize] -= 1;
                if dedupe {
                    join_key(&q, &mut key);
                    if seen.iter().any(|s| *s == key) { continue; }
                    seen.push(key.clone());
                }
                nxt.push(q);
            }
        }
        cur = nxt;
        if cur.is_empty() { break; }
    }
    cur
}
fn pay_all_raw(pool: &Pool, g: i32, u: i32, b: i32, r: i32) -> Vec<Pool> {
    let mut cur = vec![*pool];
    if u > 0 { cur = pay_n(cur, U, u); if cur.is_empty() { return cur; } }
    if b > 0 { cur = pay_n(cur, B, b); if cur.is_empty() { return cur; } }
    if r > 0 { cur = pay_n(cur, R, r); if cur.is_empty() { return cur; } }
    if g > 0 {
        let mut res = Vec::new();
        let mut seen: Vec<Vec<u8>> = Vec::new();
        let mut key = Vec::with_capacity(32);
        for p in &cur {
            let use_c = g.min(p[0]);
            let mut q = *p;
            if use_c > 0 { q[0] -= use_c; }
            let rest = if g - use_c > 0 { pay_n(vec![q], 0, g - use_c) } else { vec![q] };
            for x in rest {
                join_key(&x, &mut key);
                if !seen.iter().any(|s| *s == key) { seen.push(key.clone()); res.push(x); }
            }
        }
        cur = res;
    }
    cur
}

/// FxHash, for the memo and the other integer-keyed maps.
#[derive(Default, Clone, Copy)]
pub struct Fx(u64);
impl Hasher for Fx {
    #[inline]
    fn write(&mut self, bytes: &[u8]) { for &b in bytes { self.write_u64(b as u64); } }
    #[inline]
    fn write_u64(&mut self, i: u64) { self.0 = (self.0.rotate_left(5) ^ i).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95); }
    #[inline]
    fn write_u32(&mut self, i: u32) { self.write_u64(i as u64) }
    #[inline]
    fn write_usize(&mut self, i: usize) { self.write_u64(i as u64) }
    #[inline]
    fn finish(&self) -> u64 { self.0 }
}
pub type FxMap<K, V> = HashMap<K, V, BuildHasherDefault<Fx>>;

pub type Pools = Rc<[Pool]>;

/// Memo of payments: the answer depends only on the pool and the cost, and the same few thousand combinations come up
/// millions of times.
pub struct PayMemo {
    map: FxMap<u64, Pools>,
    none: Pools,
    /// a small direct-mapped cache in front of the map: most lookups repeat one of a few recent combinations
    near_key: Vec<u64>,
    near: Vec<Option<Pools>>,
}
const NEAR_BITS: u32 = 12;
impl Default for PayMemo {
    fn default() -> Self {
        PayMemo { map: FxMap::default(), none: Rc::from(Vec::new()), near_key: vec![0; 1 << NEAR_BITS], near: vec![None; 1 << NEAR_BITS] }
    }
}
impl PayMemo {
    /// All distinct (non-dominated) pools left after paying g generic + u/b/r coloured from `pool`.
    pub fn pay(&mut self, pool: &Pool, g: i32, u: i32, b: i32, r: i32) -> Pools {
        let mut tot = 0;
        let mut key: u64 = 0;
        let mut small = g < 16 && u < 4 && b < 8 && r < 8;
        for m in 0..8 {
            let v = pool[m];
            tot += v;
            if v > 15 || v < 0 { small = false; }
            key = key.wrapping_mul(16).wrapping_add(v as u64);
        }
        if tot < g + u + b + r { return self.none.clone(); }
        if (g | u | b | r) == 0 { return Rc::from(vec![*pool]); }
        if !small { return Rc::from(pay_all_raw(pool, g, u, b, r)); }
        let key = key * 4096 + (((g << 8) | (u << 6) | (b << 3) | r) as u64);
        let ni = (key.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (64 - NEAR_BITS)) as usize;
        if self.near_key[ni] == key { if let Some(res) = &self.near[ni] { return res.clone(); } }
        let res = match self.map.get(&key) {
            Some(res) => res.clone(),
            None => {
                if self.map.len() > 300_000 { self.map.clear(); }
                let res: Pools = Rc::from(pay_all_raw(pool, g, u, b, r));
                self.map.insert(key, res.clone());
                res
            }
        };
        self.near_key[ni] = key;
        self.near[ni] = Some(res.clone());
        res
    }
}

/// Which backup pieces are usable once the attempt has been cast. rm1/rm2: cards leaving the hand for the attempt,
/// pools: possible mana pools after paying for it, cmd_on: a commander is still on the battlefield.
/// research/28_field: `flare` says what Flare of Duplication in hand can do for this attempt: 0 nothing (the list's Flare is a
/// ritual copy only, `--flareProt false`), 1 hard cast only (the attempt targets Rograkh), 2 also free by sacrificing a
/// nontoken red creature on the battlefield (the attempt does not need it). Without Flare in hand the mask is the one of before.
pub fn backup_mask(memo: &mut PayMemo, hand: &[u8], bf: &[u16], mut rm1: i32, mut rm2: i32, pools: &[Pool], cmd_on: bool, minus_shot: bool, flare: u8) -> Bk {
    let mut present: Bk = 0;
    let mut blue = 0;
    let mut has_flare = false;
    let mut has_rl = false;
    for &k in hand {
        if k as i32 == rm1 { rm1 = -1; continue; }
        if k as i32 == rm2 { rm2 = -1; continue; }
        if km(k) & U != 0 { blue += 1; }
        if k == FLARE { has_flare = true; }
        if k == REDIRL { has_rl = true; }
        present |= PB[k as usize] as Bk & !(P_GRID | P_BAUBLE | P_FLAIL | P_UNC);
    }
    let mut grid: Bk = 0;
    for &c in bf {
        let k = (c & 255) as u8;
        if k == GRID { grid |= P_GRID; } else if k == BAUBLE { grid |= P_BAUBLE; } else if k == FLAIL && (c >> 10) & 1 != 0 { grid |= P_FLAIL; }
    }
    if grid & P_BAUBLE != 0 { present &= !P_HAND_FREE; }
    let flare_on = has_flare && flare > 0;
    if present == 0 && !flare_on { return grid; }
    let mut m = grid | (present & (P_PACT | P_MISSTEP));
    if blue >= 2 { m |= present & (P_FOW | P_MISDIR | P_SHOAL); }
    if blue >= 3 { m |= present & P_CMDR; }
    if cmd_on { m |= present & (P_FIERCE | P_SWAT); }
    if present & P_DAZE != 0 {
        for &c in bf { if IS_ISLAND[(c & 255) as usize] != 0 { m |= P_DAZE; break; } }
    }
    let mut shots: i32 = if minus_shot { -1 } else { 0 };
    for &c in bf { let k = (c & 255) as u8; if k == PETAL || k == TREASURE { shots += 1; } }
    let mut can = |g: i32, u: i32, r: i32| -> bool {
        for p in pools {
            let mut q = *p;
            if shots > 0 { q[7] += shots; }
            if !memo.pay(&q, g, u, 0, r).is_empty() { return true; }
        }
        false
    };
    if present & (P_CTRU | P_BLAST | P_FON) != 0 {
        if present & P_CTRU != 0 && can(0, 1, 0) { m |= P_CTRU; }
        if present & P_BLAST != 0 && can(0, 0, 1) { m |= P_BLAST; if has_rl { m |= P_RL; } }
        if present & P_FON != 0 && can(1, 2, 0) { m |= P_FON; }
    }
    if flare_on {
        // free: a nontoken red creature to sacrifice (it is our turn); Vexing Bauble in play counters a spell cast for no mana
        let red = bf.iter().any(|&c| { let k = (c & 255) as u8; kt(k) & T_CRE != 0 && kt(k) & T_TOK == 0 && km(k) & R != 0 });
        if flare == 2 && red && grid & P_BAUBLE == 0 { m |= P_FLARE; } else if can(1, 0, 2) { m |= P_FLARE_HARD; }
    }
    m
}

/// research/30_engine_fixes (Cfg::tutor_prot): the protection of an attempt when a tutored card left in hand (W_ANY or W_IS
/// not spent on the line: not rm1 / rm2) may be fetched as protection instead. Every protection kind of the list still in the
/// library is tried in place of the wildcard; the best by the win-weights value of the attempt (class `cls`, turn `turn`) is
/// kept, the first in `Ctx::prot_kinds` on a tie (without a table: by protection level). Returns (mask, wildcard, kind); the
/// wildcard is 0 when the plain mask is as good or there is nothing to fetch.
pub fn tutor_prot_mask(ctx: &mut Ctx, s: &St, bf: &[u16], rm1: i32, rm2: i32, pools: &[Pool], cmd_on: bool, minus_shot: bool, flare: u8, cls: u32, turn: i32, base: Bk) -> (Bk, i32, i32) {
    if !ctx.tutor_prot { return (base, 0, 0); }
    let (mut r1, mut r2) = (rm1, rm2);
    let mut w: i32 = 0;
    for &k in s.hand.iter() {
        if k as i32 == r1 { r1 = -1; continue; }
        if k as i32 == r2 { r2 = -1; continue; }
        if k == W_ANY && w == 0 { w = W_ANY as i32; }
        if k == W_IS && w != W_ANY as i32 { w = W_IS as i32; }
    }
    if w == 0 { return (base, 0, 0); }
    let score = |ctx: &Ctx, bk: Bk| -> (i32, f64) {
        let lvl = bk_level(bk) as i32;
        match &ctx.ww { Some(t) => (if lvl >= ctx.need_backup.min(2) { 1 } else { 0 }, t.value(cls, false, turn, bk)), None => (lvl, (bk.count_ones() as f64)) }
    };
    let mut best = (base, 0i32, 0i32);
    let mut bs = score(ctx, base);
    let kinds = ctx.prot_kinds.clone();
    for x in kinds {
        if !lib_avail(s, ctx, x) { continue; }
        let mut h: Vec<u8> = s.hand.iter().copied().collect();
        if let Some(i) = h.iter().position(|&k| k as i32 == w) { h[i] = x; } else { continue; }
        let bk = backup_mask(&mut ctx.memo, &h, bf, rm1, rm2, pools, cmd_on, minus_shot, flare) | (base & P_UNC);
        let sc = score(ctx, bk);
        if sc.0 > bs.0 || (sc.0 == bs.0 && sc.1 > bs.1 + 1e-12) { bs = sc; best = (bk, w, x as i32); }
    }
    best
}

/// `Ctx::flare` from its fields (so it can be an argument next to `&mut ctx.memo`)
#[inline]
pub fn flare_mode(flare_prot: bool, sac_ok: bool) -> u8 { if !flare_prot { 0 } else if sac_ok { 2 } else { 1 } }

// ---------------------------------------------------------------- position keys and the visited set
/// Every field of the state packed into 16-bit units (the battlefield in sorted order, so two orders of the same
/// permanents are one position). Returns the key's length.
/// Longest possible key: 8 header units, hand and taken cards two to a unit, one unit per permanent.
pub const KEY_MAX: usize = 8 + 24 + 24 + 56;
#[inline]
pub fn key_fill(s: &St, b: &mut [u16; 512]) -> usize {
    let mut n = 0;
    let mut put = |b: &mut [u16; 512], v: i64| { b[n] = v as u16; n += 1; };
    put(b, (s.t | ((s.ph + 2) << 4) | (s.land << 6) | (s.pend << 7) | (s.rog_n << 8) | (s.sil_n << 12)) as i64);
    put(b, (s.unk | (s.fi << 8)) as i64);
    put(b, ((s.top + 1) | (s.gyn << 8) | (s.gy << 14) | (s.dug << 15)) as i64); // top + 1 < 256, gyn < 64
    let p = &s.pool;
    put(b, (p[0] | (p[1] << 8)) as i64);
    put(b, (p[2] | (p[3] << 8)) as i64);
    put(b, (p[4] | (p[5] << 8)) as i64);
    put(b, (p[6] | (p[7] << 8)) as i64);
    let nh = s.hand.len();
    let nt = s.taken.len();
    put(b, (nh | (nt << 8)) as i64);
    let mut i = 0;
    while i + 1 < nh { put(b, (s.hand[i] as i64) | ((s.hand[i + 1] as i64) << 8)); i += 2; }
    if i < nh { put(b, s.hand[i] as i64); }
    i = 0;
    while i + 1 < nt { put(b, (s.taken[i] as i64) | ((s.taken[i + 1] as i64) << 8)); i += 2; }
    if i < nt { put(b, s.taken[i] as i64); }
    let mut sb = [0u16; 64];
    let m = s.bf.len();
    for i in 0..m {
        let c = s.bf[i];
        let mut j = i;
        while j > 0 && sb[j - 1] > c { sb[j] = sb[j - 1]; j -= 1; }
        sb[j] = c;
    }
    for &c in &sb[..m] { put(b, c as i64); }
    n
}
pub fn key_of(s: &St) -> Vec<u16> {
    let mut b = [0u16; 512];
    let n = key_fill(s, &mut b);
    b[..n].to_vec()
}

/// Hash of a position key, four units at a time (the set compares whole keys, so any hash gives the same results).
#[inline]
fn key_hash(b: &[u16]) -> u32 {
    let mut h: u64 = b.len() as u64;
    let mut ch = b.chunks_exact(4);
    for c in &mut ch {
        let w = (c[0] as u64) | ((c[1] as u64) << 16) | ((c[2] as u64) << 32) | ((c[3] as u64) << 48);
        h = (h.rotate_left(5) ^ w).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
    }
    let mut w: u64 = 0;
    for (i, &x) in ch.remainder().iter().enumerate() { w |= (x as u64) << (16 * i); }
    h = (h.rotate_left(5) ^ w).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
    ((h >> 32) ^ h) as u32
}

/// Visited positions of one search: an exact set (open addressing, whole keys kept in an arena). Each entry is
/// `[length, tag, key...]` in the arena. The tag is the number of the search that visited the position: an entry counts
/// as visited when its tag is the current search's, or the base search's (see `keep_as_base`); any other entry is stale.
pub struct Seen {
    slot: Vec<u32>,
    hash: Vec<u32>,
    mask: usize,
    n: usize,
    arena: Vec<u16>,
    pub buf: [u16; 512],
    /// hash and length of the key of the last position passed to `add`/`visit` (its key is `buf[..last_n]`)
    pub last_h: u32,
    pub last_n: usize,
    /// number of the current search (from 1), and of the search whose dead ends are still trusted (0: none)
    gen: u16,
    base: u16,
}
impl Default for Seen {
    fn default() -> Self { Seen { slot: vec![0; 1 << 12], hash: vec![0; 1 << 12], mask: (1 << 12) - 1, n: 0, arena: vec![0], buf: [0; 512], last_h: 0, last_n: 0, gen: 1, base: 0 } }
}
impl Seen {
    pub fn reset(&mut self) {
        self.slot.truncate(1 << 12);
        self.hash.truncate(1 << 12);
        self.slot.iter_mut().for_each(|x| *x = 0);
        self.mask = (1 << 12) - 1;
        self.n = 0;
        self.arena.truncate(1);
        self.gen = 1;
        self.base = 0;
    }
    /// The search just finished becomes the base: the positions it visited stay visited in the searches that follow
    /// `next_search`. Only right for positions that were dead ends, so the caller must `forget` the ones on the line found.
    pub fn keep_as_base(&mut self) { self.base = self.gen; }
    /// Start another search without clearing: only the base search's positions are still visited.
    pub fn next_search(&mut self) { self.gen += 1; }
    /// Make a position unvisited again.
    pub fn forget(&mut self, s: &St) {
        let n = key_fill(s, &mut self.buf);
        let b = &self.buf[..n];
        let h = key_hash(b);
        let mut i = (h as usize) & self.mask;
        loop {
            let off = self.slot[i] as usize;
            if off == 0 { return; }
            if self.hash[i] == h && self.arena[off] as usize == n && &self.arena[off + 2..off + 2 + n] == b { self.arena[off + 1] = 0; return; }
            i = (i + 1) & self.mask;
        }
    }
    fn grow(&mut self) {
        let cap = (self.mask + 1) * 2;
        let mut slot = vec![0u32; cap];
        let mut hash = vec![0u32; cap];
        let mask = cap - 1;
        for i in 0..=self.mask {
            let off = self.slot[i];
            if off == 0 { continue; }
            let h = self.hash[i];
            let mut j = (h as usize) & mask;
            while slot[j] != 0 { j = (j + 1) & mask; }
            slot[j] = off;
            hash[j] = h;
        }
        self.slot = slot;
        self.hash = hash;
        self.mask = mask;
    }
    /// Ok(entry) for a position not visited yet (now marked as visited by this search), Err(entry) for one already visited.
    #[inline]
    pub fn visit(&mut self, s: &St) -> Result<usize, usize> {
        let n = key_fill(s, &mut self.buf);
        let b = &self.buf[..n];
        let h = key_hash(b);
        self.last_h = h;
        self.last_n = n;
        let mut i = (h as usize) & self.mask;
        loop {
            let off = self.slot[i] as usize;
            if off == 0 { break; }
            if self.hash[i] == h && self.arena[off] as usize == n && &self.arena[off + 2..off + 2 + n] == b {
                let tag = self.arena[off + 1];
                if tag == self.gen || (tag == self.base && tag != 0) { return Err(off); }
                self.arena[off + 1] = self.gen;
                return Ok(off);
            }
            i = (i + 1) & self.mask;
        }
        let off = self.arena.len();
        self.arena.push(n as u16);
        self.arena.push(self.gen);
        self.arena.extend_from_slice(b);
        self.slot[i] = off as u32;
        self.hash[i] = h;
        self.n += 1;
        if self.n * 2 > self.mask + 1 { self.grow(); }
        Ok(off)
    }
    /// True when the position was already visited.
    #[inline]
    pub fn add(&mut self, s: &St) -> bool { self.visit(s).is_err() }
}

// ---------------------------------------------------------------- configuration and context
#[derive(Clone, Debug)]
pub struct Cfg {
    pub max_turn: i32,
    pub keep_turn: i32,
    pub floor: i32,
    pub t3at: i32,
    pub keep_risk: i32,
    pub gamble_min: i32,
    pub gamble_min_play: i32,
    pub no_mull: bool,
    pub k: i32,
    pub v_t3: f64,
    pub opp_hand: i32,
    pub p_first: f64,
    pub ragavan_hits: bool,
    pub necro: bool,
    pub oracle: bool,
    pub divergent_strict: bool,
    pub use_powder: bool,
    pub prefer_backup: bool,
    pub wheel: i32,
    pub wheel_keep: i32,
    pub wheel_cf: bool,
    pub intent_led: bool,
    pub cantrips: bool,
    pub max_nodes: i64,
    /// an attempt without protection gives way to one with protection on a later turn, up to this turn (0: never wait)
    pub wait_backup: i32,
    /// mulligans: among keeps with the same line, how strongly to hold protection (0: by card priority; 1000: always)
    pub keep_prot: i32,
    /// An Offer You Can't Refuse may counter one of our own free spells for two Treasures
    pub offer_treasure: bool,
    /// Serum Powder is never used on a hand with Griselbrand in it. 1: nor on one with Underworld Breach or Brain Freeze
    /// (cards the deck needs to win after the attempt; see `Game::mulligan`). Cards put on the bottom by the mulligan are
    /// not exiled.
    pub powder_keeps: i32,
    /// what-if: cards Mystic Remora draws before our next turn (it is then let go); 0: the card is a blank
    pub remora_draws: i32,
    /// what-if: cards Rhystic Study draws in each turn cycle; 0: the card is a blank
    pub rhystic_draws: i32,
    /// what-if: which burst lands enter tapped, as the cards say. 1: Sandstone Needle, Peat Bog, Saprazzan Skerry;
    /// 2: Dwarven Ruins, Ebon Stronghold, Svyelunite Temple; 3 (the real cards): both; 0: neither
    pub tapped_lands: i32,
    /// the natural Underworld Breach win (Breach + Lion's Eye Diamond + Brain Freeze, no Griselbrand); false: the four cards
    /// of that line are the blanks they were before (see `Deck::for_cfg`)
    pub breach_win: bool,
    /// cards (other than Lion's Eye Diamond and Brain Freeze) the graveyard must hold once the Diamond is cracked. 3 by the
    /// cards (research/17_audit_fixes): Breach is cast first, so the first Brain Freeze has storm 1 or more and mills us for
    /// six, more than the Diamond's escape exiles. It was 6 before (`--breachFuel 6`).
    pub breach_fuel: i32,
    /// Demonic Consultation is cast as a tutor before the attempt only for a card whose line does not need Griselbrand
    /// afterwards: Necropotence or a piece of the natural Breach line. false: for any card, as before.
    pub consult_safe: bool,
    /// Serum Powder. false (the default, and the Comprehensive Rules of 2026-11-06): a mulligan draws seven and puts the cards
    /// for it on the bottom at once (CR 103.5); Powder is used when the player could mulligan, that is when declaring again
    /// (CR 103.5b), so it exiles the cards left in hand and draws as many. true (what research/16's card audit 2 asked for,
    /// the London procedure as first printed): Powder exiles all seven and seven are drawn, the bottoming is chosen from
    /// those. Kept as a what-if (research/17_audit_fixes).
    pub powder_london: bool,
    /// Deflecting Swat, Misdirection, Redirect Lightning and Ricochet Trap count as answers to a counterspell aimed at the
    /// attempt: they change its target to the redirect spell itself, which is legal (ruled by the owner, research/17_audit_fixes),
    /// so true is correct. false: they are blanks of their colour, counted as no protection at all (also not against removal
    /// on Rograkh; see `Deck::for_cfg`); a what-if only.
    pub redirect_stops: bool,
    /// Divergent Transformations' second target is an opponent's creature, which exists on our turn 1 / 2 / 3 with chance
    /// 30% / 70% / 90% (the guess of research/10_opponents/scenarios.py), never on turn 1 as the starting player. Drawn once
    /// a game. false: as before (always, except on turn 1 as the starting player).
    pub divergent_odds: bool,
    /// Peat Bog, Ebon Stronghold and Phyrexian Tower (sacrificing a creature) can pay for Vampiric Tutor in the upkeep.
    /// false: as before (they cannot).
    pub upkeep_lands: bool,
    /// research/25_win_weights: the value table of an attempt (see `ww`), `--winWeights <file>`; None (`--winWeights false`, the
    /// default of `Cfg::default()`; the binaries load ww::DEFAULT_WW unless given `--winWeights false`): the mulligans of before,
    /// byte for byte
    pub win_weights: Option<std::sync::Arc<WinWeights>>,
    /// with win weights: 2 (default) keeps a hand when V of its best keep is at least the expected V of mulliganing once more
    /// (optimal stopping, thresholds by simulation for the list, see `Game::mull_values`), and bottoms by V; 1 keeps by the rule
    /// of before (any sure line by keepTurn) and only bottoms by V
    pub ww_mull: i32,
    /// with win weights: the stopping thresholds per mulligan (`--mullValues v0,v1,...`, from `optimize mull`); empty: simulated
    /// when first needed
    pub mull_values: Vec<f64>,
    /// with win weights: hands per mulligan level for the simulated thresholds
    pub mull_hands: i32,
    /// research/26_verify_mull: with win weights, the mulligan does not know the game's drawn turn of the first opposing
    /// creature (Divergent Transformations' second target, `Ctx::opp_cre_turn`, a fact about the opponents' future draws): a
    /// hand with Divergent is valued as the expectation over that turn's odds (OPP_CREATURE). false (default): as before, the
    /// mulligan's planner sees the game's own draw.
    pub mull_div_blind: bool,
    /// research/26_verify_mull (a what-if): with win weights, the value of a hand with no sure line by turn 3, per hand size
    /// (`--mullNoLine v7,v6,v5,v4,v3`; measured by `optimize calib --keepN n`). Such a hand is then kept (best cards by
    /// priority) when that value is at least the value of mulliganing again. Empty (default): no sure line = mulligan, as before.
    pub mull_no_line: Vec<f64>,
    /// research/28_field: Flare of Duplication in hand protects the attempt (`backup_mask`, P_FLARE / P_FLARE_HARD), as the
    /// owner ruled. false: it only copies a ritual, the model of research/16. A list without Flare is the same either way.
    pub flare_prot: bool,
    /// research/28_field: the game log (run --trace) names every card Tainted Pact or Demonic Consultation exiles. Log only.
    pub dig_log: bool,
    /// research/30_engine_fixes (owner's ruling): with the attempt in hand, a tutor that is not needed for it may fetch
    /// protection (Force of Will, Pact of Negation, Fierce Guardianship, Deflecting Swat, ... or Defense Grid). The win checks
    /// try every protection card left in the library for a spare tutored card and keep the one worth most by the win-weights
    /// table (by protection level without one). false (default): as before, a spare tutor fetches nothing.
    pub tutor_prot: bool,
    /// research/30_engine_fixes: Redirect Lightning and Scheming Symmetry are kinds of their own (REDIRL, SYMM) instead of a red
    /// blast and Imperial Seal. The engine plays them the same; the result word can then tell Redirect Lightning from the other
    /// blasts, and an earlier Scheming Symmetry (the opponent's free tutor). false (default): the kinds of before.
    pub split_kinds: bool,
    /// research/30_engine_fixes: `optimize` writes the typed bits of the result word (bits 21..29: Deflecting Swat, Redirect
    /// Lightning, Force of Will / Pact of Negation, a library search on the attempt turn, lands, a spell cast for no mana this
    /// turn, Scheming Symmetry on an earlier turn). false (default): the word of before.
    pub word_extra: bool,
    /// 2026-12-18 (owner): not the starting player with Gemstone Caverns put in play before the game, Vampiric or Mystical
    /// Tutor is cast on an opponent's turn before our first, with the Caverns' mana: the Caverns has untapped again by our
    /// turn 1. Modelled as the turn-1 upkeep tutor paid by the Caverns without tapping it. false: as before.
    pub caverns0: bool,
}
impl Default for Cfg {
    fn default() -> Self {
        Cfg {
            max_turn: 3, keep_turn: 2, floor: 3, t3at: 0, keep_risk: 2, gamble_min: 3, gamble_min_play: 3, no_mull: false, k: 8, v_t3: 0.6,
            opp_hand: 6, p_first: 0.25, ragavan_hits: true, necro: true, oracle: true, divergent_strict: false, use_powder: true,
            prefer_backup: true, wheel: 0, wheel_keep: 0, wheel_cf: true, intent_led: true, cantrips: true, max_nodes: 150000, wait_backup: 0, keep_prot: 0, offer_treasure: true, remora_draws: 0, rhystic_draws: 0, tapped_lands: 3, powder_keeps: 0,
            breach_win: true, breach_fuel: 3, consult_safe: true, powder_london: false, redirect_stops: true, divergent_odds: true, upkeep_lands: true,
            win_weights: None, ww_mull: 2, mull_values: Vec::new(), mull_hands: 8000, mull_div_blind: false, mull_no_line: Vec::new(),
            flare_prot: true, dig_log: false, tutor_prot: false, split_kinds: false, word_extra: false, caverns0: false,
        }
    }
}
impl Cfg {
    /// research/26: the value of a hand of `keep_n` cards with no sure line (`--mullNoLine`), None when not given.
    pub fn no_line_value(&self, keep_n: usize) -> Option<f64> {
        if self.mull_no_line.is_empty() { return None; }
        let i = 7usize.saturating_sub(keep_n).min(self.mull_no_line.len() - 1);
        Some(self.mull_no_line[i])
    }
    /// The setting names (the --flags), oldest first.
    pub const KEYS: [&'static str; 50] = ["maxTurn", "keepTurn", "floor", "t3at", "keepRisk", "gambleMin", "gambleMinPlay", "noMull", "K", "vT3", "oppHand",
        "pFirst", "ragavanHits", "necro", "oracle", "divergentStrict", "usePowder", "preferBackup", "wheel", "wheelKeep", "wheelCF", "intentLED", "cantrips", "maxNodes", "waitBackup", "keepProt", "offerTreasure", "remoraDraws", "rhysticDraws", "tappedLands", "powderKeeps",
        "breachWin", "breachFuel", "consultSafe", "powderLondon", "redirectStops", "divergentOdds", "upkeepLands",
        "winWeights", "wwMull", "mullValues", "mullHands", "mullDivBlind", "mullNoLine", "flareProt", "digLog",
        "tutorProt", "splitKinds", "wordExtra", "caverns0"];
    /// `--key value` on the command line: booleans are "true" or not, numbers as JS `+value`.
    pub fn set(&mut self, key: &str, val: &str) -> bool {
        let num = || -> f64 { let v = val.trim(); if v.is_empty() { 0.0 } else { v.parse::<f64>().unwrap_or(f64::NAN) } };
        let int = || num() as i32;
        let b = val == "true";
        match key {
            "maxTurn" => self.max_turn = int(), "keepTurn" => self.keep_turn = int(), "floor" => self.floor = int(), "t3at" => self.t3at = int(),
            "keepRisk" => self.keep_risk = int(), "gambleMin" => self.gamble_min = int(), "gambleMinPlay" => self.gamble_min_play = int(),
            "noMull" => self.no_mull = b, "K" => self.k = int(), "vT3" => self.v_t3 = num(), "oppHand" => self.opp_hand = int(), "pFirst" => self.p_first = num(),
            "ragavanHits" => self.ragavan_hits = b, "necro" => self.necro = b, "oracle" => self.oracle = b, "divergentStrict" => self.divergent_strict = b,
            "usePowder" => self.use_powder = b, "preferBackup" => self.prefer_backup = b, "wheel" => self.wheel = int(), "wheelKeep" => self.wheel_keep = int(),
            "wheelCF" => self.wheel_cf = b, "intentLED" => self.intent_led = b, "cantrips" => self.cantrips = b, "maxNodes" => self.max_nodes = num() as i64, "waitBackup" => self.wait_backup = int(), "keepProt" => self.keep_prot = int(), "offerTreasure" => self.offer_treasure = b, "remoraDraws" => self.remora_draws = int(), "rhysticDraws" => self.rhystic_draws = int(), "tappedLands" => self.tapped_lands = int(), "powderKeeps" => self.powder_keeps = int(),
            "breachWin" => self.breach_win = b, "breachFuel" => self.breach_fuel = int(), "consultSafe" => self.consult_safe = b,
            "powderLondon" => self.powder_london = b, "redirectStops" => self.redirect_stops = b, "divergentOdds" => self.divergent_odds = b, "upkeepLands" => self.upkeep_lands = b,
            "winWeights" => {
                self.win_weights = if val == "false" || val.trim().is_empty() { None } else {
                    let p = if std::path::Path::new(val).exists() { std::path::PathBuf::from(val) } else { repo_root().join(val) };
                    Some(std::sync::Arc::new(WinWeights::load(&p.to_string_lossy()).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(1) })))
                };
            }
            "wwMull" => self.ww_mull = int(), "mullHands" => self.mull_hands = int(), "mullDivBlind" => self.mull_div_blind = b, "flareProt" => self.flare_prot = b, "digLog" => self.dig_log = b,
            "tutorProt" => self.tutor_prot = b, "splitKinds" => self.split_kinds = b, "wordExtra" => self.word_extra = b, "caverns0" => self.caverns0 = b,
            "mullNoLine" => self.mull_no_line = val.split(',').filter(|x| !x.trim().is_empty()).map(|x| x.trim().parse::<f64>().unwrap_or(f64::NAN)).collect(),
            "mullValues" => self.mull_values = val.split(',').filter(|x| !x.trim().is_empty()).map(|x| x.trim().parse::<f64>().unwrap_or(f64::NAN)).collect(),
            _ => return false,
        }
        true
    }
}

/// Everything the planner reads besides the position: the library's contents, what the deck can win with, and the
/// switches the game flips while it plays. Also owns the planner's scratch space (visited set, payment memo).
pub struct Ctx {
    pub lib: [i16; NK],
    pub is_win: [u8; NK],
    pub need_cre: [u8; NK],
    pub win_kinds: Vec<u8>,
    /// Tutor wildcards: what W_ANY, W_IS and W_SO can stand for, in the order they are tried.
    pub wt_any: Vec<u8>,
    pub wt_is: Vec<u8>,
    pub wt_so: Vec<u8>,
    /// what the card Demonic Consultation names can be under --consultSafe (W_CS): Necropotence, the Breach pieces
    pub wt_cs: Vec<u8>,
    /// the natural Breach win is on and the list has its pieces (Breach, Lion's Eye Diamond, Brain Freeze, a finisher)
    pub breach: bool,
    pub breach_fuel: i32,
    /// most cards `St::gyn` counts
    pub gyn_cap: i32,
    /// see Cfg::consult_safe
    pub consult_safe: bool,
    pub poly_deck: bool,
    pub has: [u8; NK],
    pub opp_hand: i32,
    pub ragavan_hits: bool,
    pub gamble_min: i32,
    pub last_turn: i32,
    pub max_nodes: i64,
    pub not_first: bool,
    /// the first of our turns on which an opponent has a creature (Divergent Transformations' second target; see
    /// Cfg::divergent_odds); set once a game by Game::new
    pub opp_cre_turn: i32,
    /// see Cfg::upkeep_lands
    pub upkeep_lands: bool,
    /// see Cfg::caverns0
    pub caverns0: bool,
    pub risk: i32,
    pub max_risk: i32,
    pub fut: Option<Vec<u8>>,
    pub budget_hit: bool,
    pub nodes: i64,
    pub no_necro: bool,
    pub oracle: bool,
    pub need_backup: i32,
    pub want_backup: bool,
    pub wait_backup: i32,
    /// the list has An Offer You Can't Refuse and the setting lets it make Treasures
    pub offer_on: bool,
    /// the what-if setting tappedLands
    pub tapped_lands: i32,
    pub has_necro_goal: bool,
    pub has_other_goal: bool,
    pub gris_only: bool,
    /// the list has Griselbrand and a reanimation spell
    pub rean: bool,
    pub pact_risk: bool,
    pub has_wheel: bool,
    pub wheel_on: bool,
    pub intent_led: bool,
    pub gris_gone: bool,
    pub has_cantrip: bool,
    pub wheel_goal: bool,
    /// see Cfg::flare_prot
    pub flare_prot: bool,
    /// research/30_engine_fixes, see Cfg::tutor_prot: the protection kinds of the list a spare tutored card may be, in the order
    /// tried (ties keep the first), and the value table that chooses among them
    pub tutor_prot: bool,
    pub prot_kinds: Vec<u8>,
    pub ww: Option<std::sync::Arc<WinWeights>>,
    pub memo: PayMemo,
    pub seen: Seen,
    pub vbuf: Vec<Vec<Act>>,
}
impl Ctx {
    pub fn wt(&self, w: u8) -> &[u8] {
        if w == W_ANY { &self.wt_any } else if w == W_IS { &self.wt_is } else if w == W_CS { &self.wt_cs } else { &self.wt_so }
    }
    /// Creatures of ours the win card `k` needs. Divergent Transformations exiles two target creatures: the second is an
    /// opponent's from turn `opp_cre_turn` on (never on turn 1 as the starting player, when no opponent can have one yet);
    /// before that both must be ours.
    pub fn cre_needed(&self, k: u8, s: &St) -> i32 {
        let n = self.need_cre[k as usize] as i32;
        if k == DIVERGENT && n == 1 && (s.t < self.opp_cre_turn || (!self.not_first && s.t <= 1)) { 2 } else { n }
    }
    /// research/28_field: what Flare of Duplication can do for an attempt (`backup_mask`'s `flare`): `sac_ok`, the attempt does
    /// not need our creature (it is not a polymorph, Proteus Staff, Lukka or Shifting Shadow aimed at Rograkh)
    #[inline]
    pub fn flare(&self, sac_ok: bool) -> u8 { flare_mode(self.flare_prot, sac_ok) }
    /// Silas (1UB) is only worth a branch when a second body / legendary / artifact does something
    pub fn silas_useful(&self, s: &St) -> bool {
        for &c in s.bf.iter() {
            let k = (c & 255) as u8;
            if k == AMBER || k == OPAL || k == DRUM || k == TOWER || k == MANTLE || k == RELIC || k == MOONSNARE { return true; }
        }
        for &k in s.hand.iter() {
            if k == CULLING || k == PLUNGE || k == INTENT || k == W_ANY || k == W_IS || k == W_SO { return true; }
            if k == DIVERGENT && self.cre_needed(DIVERGENT, s) >= 2 { return true; } // he is the second target
        }
        if self.poly_deck {
            for &c in s.bf.iter() { if (c & 255) as u8 == ROG { return false; } }
            return true;
        }
        false
    }
}

pub fn make_ctx(deck: &Deck, cfg: &Cfg) -> Ctx {
    let mut has = [0u8; NK];
    for &k in &deck.cards { has[k as usize] = 1; }
    let h = |k: u8| has[k as usize] != 0;
    let mut is_win = [0u8; NK];
    let mut need_cre = [0u8; NK];
    let win_order = [NECRO, POLY, TRANSMOG, DIVERGENT, SCRAMBLE, ADN, CHAOS, LUKKA, REANIMATE, ANIMATE, GORYO, EXHUME, SHALLOW, NECROMANCY];
    let rean = h(GRISEL) && REANIMATORS.iter().any(|&k| h(k)); // reanimation spells are blanks in a list without Griselbrand
    let poly_deck = h(POLY) || h(TRANSMOG) || h(SCRAMBLE) || h(SHADOW) || h(PSTAFF);
    let mut win_kinds = Vec::new();
    for k in win_order {
        if !h(k) { continue; }
        if k == NECRO && !cfg.necro { continue; }
        if NEED_GY[k as usize] != 0 && !rean { continue; }
        is_win[k as usize] = 1;
        win_kinds.push(k);
        if k != NECRO && k != ADN && NEED_GY[k as usize] == 0 { need_cre[k as usize] = if k == DIVERGENT && cfg.divergent_strict { 2 } else { 1 }; }
    }
    let oracle = cfg.oracle && h(ORACLE) && (h(CONSULT) || h(PACT));
    let slow_poly: Vec<u8> = [SHADOW, PSTAFF].into_iter().filter(|&k| h(k)).collect();
    for &k in &slow_poly { need_cre[k as usize] = 1; }
    let polyish = win_kinds.iter().any(|&k| need_cre[k as usize] != 0) || !slow_poly.is_empty();
    // the natural Breach win: its three pieces, and Mnemonic Betrayal or Praetor's Grasp to finish with an opposing Oracle
    let breach = cfg.breach_win && h(BREACH) && h(BFREEZE) && h(LED) && (h(BETRAYAL) || h(GRASP));
    let mut wt_any = win_kinds.clone();
    if oracle { wt_any.push(ORACLE); }
    wt_any.extend(slow_poly.iter().copied());
    if breach { wt_any.extend([BREACH, BFREEZE]); } // Lion's Eye Diamond is in WANY_ORDER already
    wt_any.extend(WANY_ORDER.iter().copied().filter(|&k| h(k)));
    // research/30_engine_fixes: a tutored card may be protection. Defense Grid as the tutored card is cast like any rock, and
    // only while the search wants protection (see expand); the counterspells are taken in the win checks (tutor_prot_mask).
    let prot_kinds: Vec<u8> = if cfg.tutor_prot {
        [PACTNEG, FOW, SWAT, FIERCE, MISDIR, DAZE, SHOAL, COMMANDEER, MISSTEP, FON, REDIRL, BLAST_R, CTR_U, OFFER, FLARE].into_iter()
            .filter(|&k| h(k) && (k != FLARE || cfg.flare_prot)).collect()
    } else { Vec::new() };
    if cfg.tutor_prot && h(GRID) { wt_any.push(GRID); }
    let mut wt_is: Vec<u8> = win_kinds.iter().copied().filter(|&k| kt(k) & (T_INST | T_SORC) != 0).collect();
    if breach { wt_is.push(BFREEZE); }
    wt_is.extend(WIS_ORDER.iter().copied().filter(|&k| h(k)));
    let wt_so: Vec<u8> = wt_is.iter().copied().filter(|&k| kt(k) & T_SORC != 0).collect();
    let mut wt_cs: Vec<u8> = Vec::new();
    if is_win[NECRO as usize] != 0 { wt_cs.push(NECRO); }
    if breach { wt_cs.extend([BREACH, LED, BFREEZE]); }
    let has_other_goal = oracle || breach || !slow_poly.is_empty() || win_kinds.iter().any(|&k| k != NECRO);
    Ctx {
        lib: [0; NK], is_win, need_cre, win_kinds, wt_any, wt_is, wt_so, wt_cs, breach, breach_fuel: cfg.breach_fuel, gyn_cap: (cfg.breach_fuel + 2).clamp(0, 63),
        consult_safe: cfg.consult_safe, poly_deck, has,
        opp_hand: cfg.opp_hand, ragavan_hits: cfg.ragavan_hits, gamble_min: cfg.gamble_min_play, last_turn: cfg.max_turn, max_nodes: cfg.max_nodes,
        not_first: true, opp_cre_turn: 1, upkeep_lands: cfg.upkeep_lands, caverns0: cfg.caverns0, risk: 2, max_risk: 2, fut: None, budget_hit: false, nodes: 0, no_necro: false, oracle, need_backup: 0, want_backup: false, wait_backup: cfg.wait_backup, offer_on: cfg.offer_treasure && h(OFFER), tapped_lands: cfg.tapped_lands,
        has_necro_goal: is_win[NECRO as usize] != 0, has_other_goal,
        // Griselbrand is the only way the list wins (polymorphs, no Ad Nauseam, no Oracle combo): once he is exiled only Necropotence is left
        gris_only: h(GRISEL) && (polyish || rean) && is_win[ADN as usize] == 0 && !oracle, rean,
        // In such a list Tainted Pact as a tutor can exile him: lines without it are preferred
        pact_risk: h(PACT) && h(GRISEL) && (polyish || rean) && is_win[ADN as usize] == 0 && !oracle,
        has_wheel: h(WHEEL) || h(WINDFALL) || h(TWISTER), wheel_on: cfg.wheel > 0, intent_led: cfg.intent_led,
        gris_gone: false, has_cantrip: false, wheel_goal: false, flare_prot: cfg.flare_prot,
        tutor_prot: cfg.tutor_prot && !prot_kinds.is_empty(), prot_kinds, ww: if cfg.tutor_prot { cfg.win_weights.clone() } else { None },
        memo: PayMemo::default(), seen: Seen::default(), vbuf: Vec::new(),
    }
}

// ---------------------------------------------------------------- turn structure
/// Tap every permanent whose mana is free to float (lands, moxen, Sol Ring...). One-shot sources stay explicit.
pub fn normalize(s: &mut St, ctx: &Ctx) {
    if s.ph != 1 { return; }
    let mut changed = true;
    while changed {
        changed = false;
        for i in 0..s.bf.len() {
            let c = s.bf[i];
            if c & TAP != 0 { continue; }
            let k = (c & 255) as u8;
            let mut add: i32 = -1;
            let mut n = 1;
            let x = (c >> 10) as i32;
            match k {
                RAINBOW | SIGNET | DIAMOND => add = 7,
                // assumed to always have a U/B/R land to copy, except on turn 1 as the starting player: no opponent has a land yet
                ORCHARD | FELLWAR => { if ctx.not_first || s.t > 1 { add = 7; } }
                DUAL_BR => add = 6,
                DUAL_UB => add = 3,
                DUAL_UR => add = 5,
                LAND_U => add = 1,
                TOMB | CITY | SOLRING => { add = 0; n = 2; }
                CAVERNS => add = if x != 0 { 7 } else { 0 },
                POWDER => add = 0,
                CHROME => { if x != 0 { add = x; } }
                OPAL => { if count_arts(s) >= 3 { add = 7; } }
                SPIRE => { if count_arts(s) >= 1 { add = 7; } } // without an artifact it only makes colourless: an explicit play, see expand
                AMBER => { let m = legend_mask(s); if m != 0 { add = m; } }
                DRUM | MOONSNARE | ENCAMP => { // Holdout Settlement: a land that does the same (without a creature: colourless, an explicit play)
                    if s.pend == 0 { // Moonsnare Prototype: the same, for colourless
                        let mut j: i32 = -1;
                        for q in 0..s.bf.len() {
                            let cc = s.bf[q];
                            if kt((cc & 255) as u8) & T_CRE == 0 || cc & TAP != 0 { continue; }
                            if (cc >> 10) & 1 != 0 && cc & SICK == 0 { if j < 0 { j = q as i32; } } else { j = q as i32; break; }
                        }
                        if j >= 0 { s.bf[j as usize] |= TAP; add = if k == MOONSNARE { 0 } else { 7 }; }
                    }
                }
                _ => {
                    if kt(k) & T_CRE != 0 {
                        // Paradise Mantle, or Relic of Legends tapping a legendary creature
                        if s.pend == 0 && (((c >> 10) & 1 != 0 && c & SICK == 0) || (kt(k) & T_LEG != 0 && ctx.has[RELIC as usize] != 0 && find_perm(s, RELIC) >= 0)) { add = 7; }
                    } else if AUTO_MASK[k as usize] >= 0 { add = AUTO_MASK[k as usize] as i32; n = AUTO_N[k as usize] as i32; }
                }
            }
            if add >= 0 { s.bf[i] |= TAP; s.pool[add as usize] += n; changed = true; }
        }
    }
}

/// Declare attackers: Curse of Opulence (Gold), Guild Artisan (2 Treasures per commander), Ragavan (Treasure).
pub fn do_combat(s: &mut St, ctx: &Ctx) {
    s.pend = 0;
    let (mut curse, mut artisan) = (false, false);
    for &c in s.bf.iter() { let k = (c & 255) as u8; if k == CURSE { curse = true; } else if k == ARTISAN { artisan = true; } }
    let mut any = false;
    let mut tokens = 0;
    for i in 0..s.bf.len() {
        let c = s.bf[i];
        let k = (c & 255) as u8;
        if c & (TAP | SICK) != 0 || kt(k) & T_CRE == 0 { continue; }
        if (k == ROG || k == SILAS) && (curse || artisan) { s.bf[i] |= TAP; any = true; if artisan { tokens += 2; } }
        else if k == RAGAVAN && (ctx.ragavan_hits || curse) { s.bf[i] |= TAP; any = true; if ctx.ragavan_hits { tokens += 1; } }
    }
    if any && curse { tokens += 1; }
    for _ in 0..tokens { s.bf.push(TREASURE as u16); }
}
pub fn start_main(s: &mut St, ctx: &Ctx) {
    s.ph = 1;
    let mut cmd_atk = false;
    let mut payoff_hand = false;
    for &c in s.bf.iter() { let k = (c & 255) as u8; if (k == ROG || k == SILAS) && c & (TAP | SICK) == 0 { cmd_atk = true; } }
    if cmd_atk { for &k in s.hand.iter() { if k == CURSE || k == ARTISAN { payoff_hand = true; } } }
    if cmd_atk && payoff_hand { s.pend = 1; } // may cast the payoff precombat first
    else { do_combat(s, ctx); }
    normalize(s, ctx);
}
pub fn end_turn(s: &St) -> St {
    let mut ns = *s;
    ns.pool = [0; 8];
    ns.t += 1;
    ns.ph = 0;
    ns.land = 0;
    ns.pend = 0;
    for i in 0..ns.bf.len() {
        let c = ns.bf[i];
        let k = (c & 255) as u8;
        ns.bf[i] = if k == VAULT || k == MONOLITH || k == BASALT { c & !SICK } else if k == WORKSHOP { WORKSHOP as u16 } else { c & !(TAP | SICK) };
    }
    // "At the beginning of the end step, if you control no artifacts, sacrifice Glimmervoid."
    let gi = find_perm(&ns, GLIMMER);
    if gi >= 0 {
        let art = ns.bf.iter().any(|&c| kt((c & 255) as u8) & T_ART != 0);
        if !art { ns.bf.remove(gi as usize); }
    }
    // "At the beginning of your end step, if you control no creatures, sacrifice Thran Quarry."
    let qi = find_perm(&ns, QUARRY);
    if qi >= 0 && count_cre(&ns) == 0 { ns.bf.remove(qi as usize); }
    ns
}
/// card >= 0: a specific card is drawn. card == -1: planner draw (known top, sampled future, or unknown).
pub fn apply_draw(s: &St, ctx: &Ctx, card: i32) -> St {
    let mut ns = *s;
    if ns.top != -1 { ns.hand.ins_sorted(ns.top as u8); ns.top = -1; }
    else if card >= 0 { ns.hand.ins_sorted(card as u8); }
    else if let Some(f) = ctx.fut.as_ref().filter(|f| (ns.fi as usize) < f.len()) { ns.hand.ins_sorted(f[ns.fi as usize]); ns.fi += 1; }
    else { ns.unk += 1; }
    start_main(&mut ns, ctx);
    ns
}

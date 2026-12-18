//! Move generation: every legal play from a position, in the order the planner tries them.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AT { Caverns, Start, Win, Draw, Tutor, Cast, Land, Exile, Mana, Led, Charge, Equip, Filter, Untap, Combat, Pass, Wheel, Entomb, Loot }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cls { None, Free, FreeX, Land, Rock, Rit, Mana, Tut, Pass, Combat, Draw, Wheel }

/// "undefined" for the optional numeric fields of a play
pub const NONE: i32 = i32::MIN;

/// One play. Field names follow the JavaScript objects: k the card, via the tutor wildcard it was taken through,
/// x the choice made (land fetched, card imprinted, colour...), s the position afterwards.
#[derive(Clone, Copy, Debug)]
pub struct Act {
    pub t: AT,
    pub cls: Cls,
    pub k: i32,
    pub via: i32,
    pub x: i32,
    pub k2: i32,
    pub via2: i32,
    pub mk: i32,
    pub lib: bool,
    pub win: bool,
    pub bk: Bk,
    pub rk: i32,
    pub up: bool,
    /// colour of Lion's Eye Diamond cracked in response to a tutor; for a wheel, 1 when LED was cracked
    pub led: i32,
    pub flare: bool,
    /// a reanimation spell cast with Griselbrand in hand: Lion's Eye Diamond discards him with the spell on the stack
    pub led_gy: bool,
    pub pre: bool,
    /// the free counterspell of ours that An Offer You Can't Refuse countered in response to this spell (0: none)
    pub offer: i32,
    /// the natural Breach win: the wildcard its Lion's Eye Diamond was taken through (0: the card itself), and the cards
    /// the graveyard holds for escape once the Diamond is cracked (besides the Diamond and Brain Freeze)
    pub via3: i32,
    pub fuel: i32,
    pub score: i32,
    /// research/30_engine_fixes (Cfg::tutor_prot): on a win, the spare tutored card (W_ANY / W_IS, 0: none) that is fetched as
    /// protection, and the protection kind it is
    pub pv: i32,
    pub pk: i32,
    pub s: St,
}
impl Act {
    #[inline]
    pub fn new(t: AT, cls: Cls, k: i32, s: St) -> Act {
        Act { t, cls, k, via: 0, x: NONE, k2: NONE, via2: 0, mk: 0, lib: false, win: false, bk: 0, rk: 0, up: false, led: 0, flare: false, led_gy: false, pre: false, offer: 0, via3: 0, fuel: 0, score: 0, pv: 0, pk: 0, s }
    }
    pub fn win(k: i32, via: i32, bk: Bk) -> Act {
        let mut a = Act::new(AT::Win, Cls::None, k, St::default());
        a.via = via; a.win = true; a.bk = bk;
        a
    }
    #[inline] fn via(mut self, v: i32) -> Act { self.via = v; self }
    #[inline] fn x(mut self, v: i32) -> Act { self.x = v; self }
    #[inline] fn lib(mut self, v: bool) -> Act { self.lib = v; self }
}

pub fn expand(s: &St, ctx: &mut Ctx, target: i32) -> Vec<Act> {
    if s.ph == 1 { expand_main(s, ctx, target) } else if s.ph == 0 { expand_upkeep(s, ctx) } else { expand_pregame(s, ctx) }
}

fn expand_pregame(s: &St, ctx: &mut Ctx) -> Vec<Act> {
    let mut out = Vec::new();
    if ctx.not_first && s.hand.contains(&CAVERNS) {
        let mut kinds: Vec<u8> = Vec::new();
        for &k in s.hand.iter() { if !kinds.contains(&k) { kinds.push(k); } }
        kinds.retain(|&k| k != CAVERNS);
        kinds.sort_by_key(|&k| KEEP_PRI[k as usize]);
        for x in kinds {
            let mut ns = *s;
            rm_hand(&mut ns, CAVERNS); rm_hand(&mut ns, x); ns.bf.push(CAVERNS as u16 | (1 << 10)); ns.ph = 0;
            out.push(Act::new(AT::Caverns, if KEEP_PRI[x as usize] <= 10 { Cls::Free } else { Cls::FreeX }, CAVERNS as i32, ns).x(x as i32));
        }
    }
    let mut ns = *s; ns.ph = 0;
    out.push(Act::new(AT::Start, Cls::Pass, NONE, ns));
    out
}

fn upkeep_source_mask(s: &St, c: u16) -> i32 {
    let x = (c >> 10) as i32;
    match (c & 255) as u8 {
        ORCHARD | FELLWAR => 7,
        RAINBOW | DIAMOND | SIGNET | PETAL | TREASURE => 7,
        DUAL_BR => 6, DUAL_UB => 3, DUAL_UR => 5, LAND_U | VILLAGE => 1,
        CAVERNS => if x != 0 { 7 } else { 0 },
        CHROME => x,
        OPAL => if count_arts(s) >= 3 { 7 } else { 0 },
        SPIRE => if count_arts(s) >= 1 { 7 } else { 0 },
        AMULET => [0, 1, 2, 4, 0][x as usize], // the stored colour
        AMBER => legend_mask(s),
        k => { let m = AUTO_MASK[k as usize]; if m > 0 { m as i32 } else { 0 } }
    }
}
fn expand_upkeep(s: &St, ctx: &mut Ctx) -> Vec<Act> {
    if !ctx.gris_gone && !(s.gy != 0 && ctx.gris_only) && find_perm(s, SHADOW) >= 0 && count_cre(s) > 0 { // Shifting Shadow's trigger: this is the polymorph
        let cmd = find_perm(s, ROG) >= 0 || find_perm(s, SILAS) >= 0;
        let bk = backup_mask(&mut ctx.memo, &s.hand, &s.bf, -1, -1, &[s.pool], cmd, false, flare_mode(ctx.flare_prot, false));
        return if bk_level(bk) as i32 >= ctx.need_backup { vec![Act::win(SHADOW as i32, 0, bk)] } else { vec![] };
    }
    let mut out = vec![Act::new(AT::Draw, Cls::Draw, NONE, apply_draw(s, ctx, -1))];
    if s.top == -1 && s.dug == 0 {
        for k in [VAMP, MYSTICAL] {
            if !s.hand.contains(&k) { continue; }
            let col = if k == VAMP { B } else { U } as i32;
            let mut seen: Vec<u16> = Vec::new();
            for i in 0..s.bf.len() {
                let c = s.bf[i];
                if c & TAP != 0 || seen.contains(&c) { continue; }
                let pk = (c & 255) as u8;
                let mut pays: Vec<St> = Vec::new();
                if upkeep_source_mask(s, c) & col != 0 {
                    let mut ns = *s;
                    if pk == PETAL || pk == TREASURE { ns.bf.remove(i); } else if pk == AMULET { ns.bf[i] = AMULET as u16 | TAP; }
                    // --caverns0: the tutor was cast with the Caverns' mana on an opponent's turn before ours; it has untapped since
                    else if pk == CAVERNS && ctx.caverns0 && s.t == 1 {} else { ns.bf[i] |= TAP; }
                    pays.push(ns);
                } else if ctx.upkeep_lands {
                    // --upkeepLands: Peat Bog (a depletion counter for two, one is lost), Ebon Stronghold (tapped for one) and
                    // Phyrexian Tower (a creature sacrificed for two; Rograkh then has to be recast) pay in the upkeep too
                    let x = (c >> 10) as i32;
                    if DEPL_COL[pk as usize] as i32 & col != 0 && x > 0 {
                        let mut ns = *s;
                        if x == 1 { ns.bf.remove(i); gy_add(&mut ns, ctx, 1); } else { ns.bf[i] = pk as u16 | TAP | (((x - 1) as u16) << 10); }
                        pays.push(ns);
                    } else if SACL_COL[pk as usize] as i32 & col != 0 {
                        let mut ns = *s; ns.bf[i] |= TAP; pays.push(ns);
                    } else if pk == TOWER && col == B as i32 {
                        let mut seen_k: Vec<u8> = Vec::new();
                        for j in 0..s.bf.len() {
                            let kk = (s.bf[j] & 255) as u8;
                            if kt(kk) & T_CRE == 0 || seen_k.contains(&kk) { continue; }
                            seen_k.push(kk);
                            let mut n2 = *s; n2.bf[i] |= TAP; remove_perm(&mut n2, j);
                            pays.push(n2);
                        }
                    }
                }
                if pays.is_empty() { continue; }
                seen.push(c);
                for mut ns in pays {
                    rm_hand(&mut ns, k);
                    ns.top = if k == VAMP { W_ANY } else { W_IS } as i32;
                    let mut a = Act::new(AT::Tutor, Cls::Tut, k as i32, ns);
                    a.mk = ns.top; a.up = true; a.lib = true;
                    out.push(a);
                }
            }
        }
        // Lim-Dûl's Vault ({U}{B}, an instant): like Vampiric Tutor, cast before our draw with two untapped sources, one for
        // each colour (life is not tracked)
        if s.hand.contains(&LDVAULT) {
            let n = s.bf.len();
            let mut seen: Vec<(u16, u16)> = Vec::new();
            for i in 0..n {
                for j in 0..n {
                    let (ci, cj) = (s.bf[i], s.bf[j]);
                    if i == j || ci & TAP != 0 || cj & TAP != 0 || seen.contains(&(ci, cj)) { continue; }
                    if upkeep_source_mask(s, ci) & U as i32 == 0 || upkeep_source_mask(s, cj) & B as i32 == 0 { continue; }
                    seen.push((ci, cj));
                    let mut ns = *s;
                    for idx in if i > j { [i, j] } else { [j, i] } { // the higher index first, so the lower one stays valid
                        let pk = (ns.bf[idx] & 255) as u8;
                        if pk == PETAL || pk == TREASURE { ns.bf.remove(idx); } else if pk == AMULET { ns.bf[idx] = AMULET as u16 | TAP; } else { ns.bf[idx] |= TAP; }
                    }
                    rm_hand(&mut ns, LDVAULT);
                    ns.top = W_ANY as i32;
                    let mut a = Act::new(AT::Tutor, Cls::Tut, LDVAULT as i32, ns);
                    a.mk = ns.top; a.up = true; a.lib = true;
                    out.push(a);
                }
            }
        }
    }
    out
}

/// Mana a tapped permanent gives again once it is untapped (Hidden Strings, Twiddle); 0 when untapping it is pointless.
pub fn untap_yield(c: u16) -> i32 {
    if c & TAP == 0 { return 0; }
    let k = (c & 255) as u8;
    if k == VAULT || k == MONOLITH || k == BASALT || k == GILDED { return 3; }
    if k == TOMB || k == CITY || k == SOLRING || k == SAURON { return 2; }
    if DEPL_COL[k as usize] != 0 { return if (c >> 10) > 0 { 2 } else { 0 }; }
    if k == AMULET { return if (c >> 10) > 0 { 1 } else { 0 }; }
    if k == WORKSHOP || k == LAND_NIL || kt(k) & T_TOK != 0 { return 0; }
    if kt(k) & (T_LAND | T_ART) != 0 && k != PSTAFF && k != KEY && k != POWDER && k != VART2 && k != GRID && k != BAUBLE && k != FLAIL && k != BLANK_ART && k != ART0 && k != WISHCLAW && k != MANTLE && k != DRUM { 1 } else { 0 }
}
/// research/32_chain_of_vapor: mana a permanent of ours nets when Chain of Vapor returns it to hand and it is cast again
/// untapped (its mana once more, less its cost); 0 when that gains nothing. Mana Vault and Grim Monolith never untap by
/// themselves, so a tapped one is the best target. The zero-cost moxen need their condition (Mox Opal metalcraft, Mox Amber a
/// legend, Chrome Mox a new card to imprint, Mox Diamond a land card to discard), and are countered while Vexing Bauble is in
/// play. Rograkh is not a target: recast from hand (no tax) he is summoning sick, so Paradise Mantle gives nothing, and
/// Springleaf Drum has tapped itself already.
pub fn chain_yield(s: &St, c: u16, bauble_on: bool) -> i32 {
    if c & TAP == 0 { return 0; }
    let k = (c & 255) as u8;
    match k {
        VAULT => 2,
        MONOLITH | SOLRING => 1,
        OPAL if !bauble_on && count_arts(s) >= 3 => 1,
        AMBER if !bauble_on && legend_mask(s) != 0 => 1,
        CHROME if !bauble_on && s.hand.iter().any(|&x| x != CHROME && x != W_ANY && x != W_IS && x != W_SO && x != W_CS && x != CHAIN && km(x) != 0 && kt(x) & (T_LAND | T_ART) == 0) => 1,
        DIAMOND if !bauble_on && s.hand.iter().any(|&x| kt(x) & T_LAND != 0) => 1,
        _ => 0,
    }
}
/// research/32_chain_of_vapor: how much a land of ours is worth keeping, lowest first, for the lands Chain of Vapor's copies
/// sacrifice (only tapped ones: this turn's mana is already in the pool, the loss is next turn's)
fn chain_land_worth(c: u16) -> i32 {
    let k = (c & 255) as u8;
    let x = (c >> 10) as i32;
    match k {
        LAND_NIL => 0,
        LAND_C | VEIN | TOWER | WORKSHOP | GATES => 10,
        LAND_U | LAND_B | LAND_R | VILLAGE | BOSEIJU => 11,
        DUAL_BR | DUAL_UB | DUAL_UR | LANDG_UB | LANDG_UR | LANDG_BR | ISLT_UB | ISLT_UR | FLAND_UB | FLAND_BR => 12,
        RAINBOW | ORCHARD | GLIMMER | QUARRY | SPIRE | ENCAMP => 13,
        CAVERNS => if x != 0 { 13 } else { 10 },
        SACL_U | SACL_B | SACL_R => 15,
        TOMB | CITY => 20,
        _ if DEPL_COL[k as usize] != 0 => if x > 0 { 20 } else { 0 },
        _ if k >= LANDT0 && k < LANDT0 + 8 => 10 + (k - LANDT0).count_ones() as i32,
        _ => 11,
    }
}
fn rit_out(a: &mut St, k: u8, mult: i32, ctx: &Ctx) {
    match k {
        DARKRIT | CABAL => a.pool[2] += 3 * mult,
        CULLING => a.pool[2] += 4 * mult,
        RITE => a.pool[4] += 2 * mult,
        PLUNGE | RIT3R => a.pool[4] += 3 * mult,
        SEETHING => a.pool[4] += 5 * mult,
        JESKA => a.pool[4] += ctx.opp_hand * mult,
        STRIKE => { for _ in 0..mult { a.bf.push(TREASURE as u16); } }
        RAIN => {
            let mut n = 0;
            let mut i = a.bf.len();
            while i > 0 { i -= 1; if kt((a.bf[i] & 255) as u8) & T_LAND != 0 { a.bf.remove(i); n += 1; } }
            a.pool[2] += n;
            gy_add(a, ctx, n);
        }
        _ => {}
    }
}
fn sac_variants(base: &St) -> Vec<St> {
    let mut res = Vec::new();
    let mut seen: Vec<u8> = Vec::new();
    for i in 0..base.bf.len() {
        let kk = (base.bf[i] & 255) as u8;
        if kt(kk) & T_CRE == 0 || seen.contains(&kk) { continue; }
        seen.push(kk);
        let mut ns = *base; remove_perm(&mut ns, i); res.push(ns);
    }
    res
}

/// The plays of a main phase, built up in the lists the JavaScript version used, then put in order.
struct Gen<'a> {
    s: &'a St,
    has_geist: bool,
    has_birgi: bool,
    has_city: bool,
    has_led: bool,
    has_opal: bool,
    rog_on: bool,
    cmd_on: bool,
    /// Vexing Bauble is in play: nothing can be cast for free
    bauble_on: bool,
    shop_idx: usize,
    shop_left: i32,
    flare_in_hand: bool,
    a_land: Vec<Act>,
    a_free: Vec<Act>,
    a_rock: Vec<Act>,
    a_rit: Vec<Act>,
    a_mana: Vec<Act>,
    a_tut: Vec<Act>,
    a_charge: Vec<Act>,
}
impl<'a> Gen<'a> {
    fn red(&self, k: u8) -> i32 {
        let c = KC[k as usize][0] as i32;
        if self.has_geist && c > 0 && kt(k) & T_CRE == 0 { c - 1 } else { c }
    }
    fn take(&self, ns: &mut St, k: u8, via: i32) {
        rm_hand(ns, if via != 0 { via as u8 } else { k });
        if via != 0 { ns.taken.ins_sorted(k); }
    }
    fn cast_base(&self, ctx: &mut Ctx, k: u8, via: i32, g: i32, u: i32, b: i32, r: i32) -> Vec<St> {
        let pools = ctx.memo.pay(&self.s.pool, g, u, b, r);
        let mut res = Vec::with_capacity(pools.len());
        for p in pools.iter() {
            let mut ns = *self.s;
            ns.pool = *p;
            self.take(&mut ns, k, via);
            if kt(k) & (T_INST | T_SORC) != 0 { gy_add(&mut ns, ctx, 1); } // a spent instant or sorcery
            if self.has_birgi { ns.pool[4] += 1; }
            res.push(ns);
        }
        for i in 0..res.len() { let b = res[i]; self.offer_riders(ctx, &b, k, &mut res); }
        res
    }
    /// An Offer You Can't Refuse on a free counterspell of ours that targets the spell `k` we are casting (its cost is
    /// paid in `ns`, it has not resolved yet): one blue mana and both cards for two Treasures, and `k` resolves as usual.
    /// The counterspell given up: Mental Misstep if `k` costs one, else Fierce Guardianship (a commander in play, `k` not
    /// a creature), else Pact of Negation (never resolves, so nothing is owed in the upkeep).
    fn offer_riders(&self, ctx: &mut Ctx, ns: &St, k: u8, res: &mut Vec<St>) {
        if !ctx.offer_on || self.bauble_on || !ns.hand.contains(&OFFER) { return; }
        let f = if KV[k as usize] as i32 == 1 && ns.hand.contains(&MISSTEP) { MISSTEP }
            else if self.cmd_on && kt(k) & T_CRE == 0 && ns.hand.contains(&FIERCE) { FIERCE }
            else if ns.hand.contains(&PACTNEG) { PACTNEG } else { return };
        let pools = ctx.memo.pay(&ns.pool, 0, 1, 0, 0);
        for p in pools.iter() {
            let mut a = *ns;
            a.pool = *p;
            rm_hand(&mut a, OFFER); rm_hand(&mut a, f);
            gy_add(&mut a, ctx, 2);
            a.bf.push(TREASURE as u16); a.bf.push(TREASURE as u16);
            if self.has_birgi { a.pool[4] += 2; }
            a.rider = f;
            res.push(a);
        }
    }
    /// An Offer You Can't Refuse on our own free spell `k`, which never resolves: one blue mana and both cards for two Treasures.
    fn offer_own(&mut self, ctx: &mut Ctx, k: u8) {
        let s = self.s;
        if !ctx.offer_on || self.bauble_on || !s.hand.contains(&OFFER) { return; }
        let pools = ctx.memo.pay(&s.pool, 0, 1, 0, 0);
        for p in pools.iter() {
            let mut a = *s;
            a.pool = *p;
            rm_hand(&mut a, OFFER); rm_hand(&mut a, k);
            gy_add(&mut a, ctx, 2);
            a.bf.push(TREASURE as u16); a.bf.push(TREASURE as u16);
            if self.has_birgi { a.pool[4] += 2; }
            normalize(&mut a, ctx);
            self.a_rit.push(Act::new(AT::Cast, Cls::Rit, OFFER as i32, a).x(k as i32));
        }
    }
    fn cast_k(&self, ctx: &mut Ctx, k: u8, via: i32) -> Vec<St> {
        let c = KC[k as usize];
        self.cast_base(ctx, k, via, self.red(k), c[1] as i32, c[2] as i32, c[3] as i32)
    }
    fn gen_land(&mut self, ctx: &Ctx, k: u8, via: i32) {
        let s = self.s;
        if s.land != 0 { return; }
        let ft = FETCH_TARGETS[k as usize];
        if !ft.is_empty() {
            if s.top != -1 { return; } // cracking would shuffle away the tutored card
            for &d in ft {
                if !lib_avail(s, ctx, d) { continue; }
                let mut ns = *s;
                self.take(&mut ns, k, via);
                ns.taken.ins_sorted(d);
                gy_add(&mut ns, ctx, 1); // the fetch land
                if self.has_city { let i = find_perm(&ns, CITY); remove_perm(&mut ns, i as usize); gy_add(&mut ns, ctx, 1); }
                ns.bf.push(d as u16); ns.land = 1; normalize(&mut ns, ctx);
                self.a_land.push(Act::new(AT::Land, Cls::Land, k as i32, ns).via(via).x(d as i32).lib(true));
            }
            return;
        }
        let mut ns = *s;
        self.take(&mut ns, k, via);
        if self.has_city { let i = find_perm(&ns, CITY); remove_perm(&mut ns, i as usize); gy_add(&mut ns, ctx, 1); }
        let code = if DEPL_COL[k as usize] != 0 { k as u16 | (2 << 10) | if ctx.tapped_lands & 1 != 0 { TAP } else { 0 } }
            else if ENTERS_TAPPED[k as usize] != 0 && (SACL_COL[k as usize] == 0 || ctx.tapped_lands & 2 != 0) { k as u16 | TAP }
            // Mistrise Village enters tapped unless we control a Mountain
            else if k == VILLAGE && !s.bf.iter().any(|&c| { let x = (c & 255) as u8; x == DUAL_BR || x == DUAL_UR || x == ISLT_UR }) { k as u16 | TAP } else { k as u16 };
        ns.bf.push(code); ns.land = 1; normalize(&mut ns, ctx);
        self.a_land.push(Act::new(AT::Land, Cls::Land, k as i32, ns).via(via).lib(via != 0));
    }
    fn gen_free_choice(&mut self, ctx: &Ctx, k: u8, via: i32) { let s0 = *self.s; self.gen_free_choice_from(ctx, k, via, &s0); }
    /// The same from the position `s`: the one we are in, or that with the Offer's Treasures already made in response.
    fn gen_free_choice_from(&mut self, ctx: &Ctx, k: u8, via: i32, s: &St) {
        let hand = &s.hand;
        if k == DIAMOND {
            let n_lands = hand.iter().filter(|&&x| kt(x) & T_LAND != 0).count();
            let mut last: i32 = -1;
            for &x in hand.iter() {
                if x as i32 == last || kt(x) & T_LAND == 0 { continue; }
                last = x as i32;
                let mut ns = *s;
                self.take(&mut ns, k, via);
                rm_hand(&mut ns, x); ns.bf.push(DIAMOND as u16);
                gy_add(&mut ns, ctx, 1); // the land discarded
                if self.has_birgi { ns.pool[4] += 1; }
                normalize(&mut ns, ctx);
                self.a_free.push(Act::new(AT::Cast, if n_lands >= 2 { Cls::Free } else { Cls::FreeX }, k as i32, ns).via(via).x(x as i32).lib(via != 0));
            }
        } else if k == CHROME {
            let mut last: i32 = -1;
            let mut opts: Vec<u8> = Vec::new();
            for &x in hand.iter() {
                if x as i32 == last { continue; }
                last = x as i32;
                if x == CHROME || x == W_ANY || x == W_IS || x == W_SO || km(x) == 0 || kt(x) & (T_LAND | T_ART) != 0 { continue; }
                opts.push(x);
            }
            opts.sort_by(|&a, &b| KEEP_PRI[a as usize].cmp(&KEEP_PRI[b as usize]).then(a.cmp(&b))); // imprint the least useful card first
            for x in opts {
                let mut ns = *s;
                self.take(&mut ns, k, via);
                rm_hand(&mut ns, x); ns.bf.push(CHROME as u16 | ((km(x) as u16) << 10));
                if self.has_birgi { ns.pool[4] += 1; }
                normalize(&mut ns, ctx);
                let cls = if is_blank(x) || (IS_WHEEL[x as usize] != 0 && !ctx.wheel_on) { Cls::Free } else { Cls::FreeX };
                self.a_free.push(Act::new(AT::Cast, cls, k as i32, ns).via(via).x(x as i32).lib(via != 0));
            }
            if self.has_opal || hand.contains(&OPAL) {
                let mut ns = *s;
                self.take(&mut ns, k, via);
                ns.bf.push(CHROME as u16);
                if self.has_birgi { ns.pool[4] += 1; }
                normalize(&mut ns, ctx);
                self.a_free.push(Act::new(AT::Cast, Cls::FreeX, k as i32, ns).via(via).lib(via != 0));
            }
        }
    }
    fn push_rit(&mut self, ctx: &Ctx, base: &St, k: u8, via: i32) {
        let mut a = *base;
        rit_out(&mut a, k, 1, ctx);
        normalize(&mut a, ctx);
        self.a_rit.push(Act::new(AT::Cast, Cls::Rit, k as i32, a).via(via).lib(via != 0));
        if self.flare_in_hand { // Flare of Duplication for free: sacrifice a nontoken red creature, copy the ritual
            let mut seen: Vec<u8> = Vec::new();
            for i in 0..base.bf.len() {
                let kk = (base.bf[i] & 255) as u8;
                if kt(kk) & T_CRE == 0 || km(kk) & R == 0 || seen.contains(&kk) { continue; }
                seen.push(kk);
                let mut b2 = *base;
                rm_hand(&mut b2, FLARE); remove_perm(&mut b2, i);
                gy_add(&mut b2, ctx, 1);
                if self.has_birgi && kk != BIRGI { b2.pool[4] += 1; }
                rit_out(&mut b2, k, 2, ctx); normalize(&mut b2, ctx);
                let mut act = Act::new(AT::Cast, Cls::Rit, k as i32, b2).via(via).lib(via != 0);
                act.flare = true;
                self.a_rit.push(act);
            }
        }
    }
    fn push_tutor(&mut self, ctx: &Ctx, base: &mut St, k: u8, via: i32, hellbent: bool) {
        if k == PACT || k == CONSULT { base.dug = 1; }
        let rk = if k == PACT && ctx.pact_risk { 1 } else { 0 };
        // --consultSafe: the card Demonic Consultation names can only be Necropotence or a piece of the natural Breach line
        let w = if k == CONSULT && ctx.consult_safe { W_CS } else { W_ANY };
        if !hellbent || (base.hand.is_empty() && base.unk == 0) {
            let mut a = *base;
            a.hand.ins_sorted(w);
            normalize(&mut a, ctx);
            let mut act = Act::new(AT::Tutor, Cls::Tut, k as i32, a).via(via).lib(true);
            act.mk = w as i32; act.rk = rk;
            self.a_tut.push(act);
        }
        if self.has_led && k != GAMBLE && (k != INTENT || ctx.intent_led) { // hold priority, crack LED in response, tutor resolves into an empty hand
            let li = find_perm(base, LED);
            if li >= 0 {
                for c in [B, U, R] {
                    let mut a2 = *base;
                    a2.bf.remove(li as usize);
                    if ctx.rean && a2.hand.contains(&GRISEL) { a2.gy = 1; }
                    let n = 1 + a2.hand.len() as i32 + a2.unk; gy_add(&mut a2, ctx, n); // the Diamond and the hand it discards
                    a2.hand = Hand::from_slice(&[w]); a2.unk = 0; a2.pool[c as usize] += 3;
                    normalize(&mut a2, ctx);
                    let mut act = Act::new(AT::Tutor, Cls::Tut, k as i32, a2).via(via).lib(true);
                    act.mk = w as i32; act.led = c as i32; act.rk = rk;
                    self.a_tut.push(act);
                }
            }
        }
    }
    /// Permanents that are simply paid for. Workshop mana is spent first: it can pay for nothing else.
    fn gen_rock(&mut self, ctx: &mut Ctx, k: u8, via: i32, g: i32) {
        let c = KC[k as usize];
        let w = if self.shop_left > 0 && kt(k) & T_ART != 0 { g.min(self.shop_left) } else { 0 };
        for mut ns in self.cast_base(ctx, k, via, g - w, c[1] as i32, c[2] as i32, c[3] as i32) {
            if w != 0 { ns.bf[self.shop_idx] += (w << 10) as u16; }
            ns.bf.push(if kt(k) & T_CRE != 0 { k as u16 | SICK } else { k as u16 });
            normalize(&mut ns, ctx);
            self.a_rock.push(Act::new(AT::Cast, if k == VART2 || k == GRID || k == BAUBLE || k == FLAIL { Cls::FreeX } else { Cls::Rock }, k as i32, ns).via(via).lib(via != 0));
        }
    }
    /// The natural Underworld Breach win, which needs no Griselbrand. From this position (main phase): cast Underworld
    /// Breach ({1}{R}; or Beseech the Mirror, bargained, casts it for free), cast Lion's Eye Diamond if it is not on the
    /// battlefield yet, and once Breach has resolved crack the Diamond: the hand is discarded and UUU floats. Brain Freeze,
    /// in hand until then, is cast from the graveyard with that mana, and from there the Diamond and Brain Freeze are cast
    /// again and again by escape (each time with three other graveyard cards exiled): the loop nets mana and mills the
    /// library, and Mnemonic Betrayal or Praetor's Grasp casts an opposing Thassa's Oracle. The attempt is the Breach spell.
    /// Needs, once the Diamond is cracked: `breach_fuel` (6) graveyard cards besides the Diamond and Brain Freeze (St::gyn
    /// plus the discarded hand), and a finisher still in the library or in hand (a finisher in hand is discarded with the
    /// rest but kept for the end, so it is not counted as fuel when none is left in the library).
    fn breach_win(&self, ctx: &mut Ctx) -> Option<Act> {
        let s = self.s;
        let hand = &s.hand;
        let cnt = |k: u8| hand.iter().filter(|&&x| x == k).count() as i32;
        let (n_any, n_is, n_cs) = (cnt(W_ANY), cnt(W_IS), cnt(W_CS));
        let fin_lib = lib_avail(s, ctx, BETRAYAL) || lib_avail(s, ctx, GRASP);
        if !fin_lib && cnt(BETRAYAL) + cnt(GRASP) == 0 { return None; }
        let (av_breach, av_led, av_bf, av_bes) = (lib_avail(s, ctx, BREACH), lib_avail(s, ctx, LED), lib_avail(s, ctx, BFREEZE), lib_avail(s, ctx, BESEECH));
        // Breach: (the card itself (0) or the wildcard it was taken through, cast by Beseech the Mirror?)
        let mut b_src: Vec<(i32, bool)> = Vec::new();
        if hand.contains(&BREACH) { b_src.push((0, false)); }
        if av_breach && n_any > 0 { b_src.push((W_ANY as i32, false)); }
        if av_breach && n_cs > 0 { b_src.push((W_CS as i32, false)); }
        if av_breach && s.dug == 0 { // Beseech the Mirror bargained finds Breach (mana value 2) and casts it for free
            if hand.contains(&BESEECH) { b_src.push((0, true)); }
            if av_bes && n_is > 0 { b_src.push((W_IS as i32, true)); }
            if av_bes && n_any > 0 { b_src.push((W_ANY as i32, true)); }
        }
        // Lion's Eye Diamond: on the battlefield (-1), in hand (0), or a wildcard
        let mut l_src: Vec<i32> = Vec::new();
        if find_perm(s, LED) >= 0 { l_src.push(-1); }
        if hand.contains(&LED) { l_src.push(0); }
        if av_led && n_any > 0 { l_src.push(W_ANY as i32); }
        if av_led && n_cs > 0 { l_src.push(W_CS as i32); }
        // Brain Freeze: in hand (0), or a wildcard
        let mut f_src: Vec<i32> = Vec::new();
        if hand.contains(&BFREEZE) { f_src.push(0); }
        if av_bf && n_is > 0 { f_src.push(W_IS as i32); }
        if av_bf && n_any > 0 { f_src.push(W_ANY as i32); }
        if av_bf && n_cs > 0 { f_src.push(W_CS as i32); }
        if b_src.is_empty() || l_src.is_empty() || f_src.is_empty() { return None; }
        let rog_on = self.rog_on;
        for &(bv, bes) in &b_src {
            for &lv in &l_src {
                for &fv in &f_src {
                    let used = |w: u8| [bv, lv, fv].iter().filter(|&&v| v == w as i32).count() as i32; // one card per wildcard
                    if used(W_ANY) > n_any || used(W_IS) > n_is || used(W_CS) > n_cs { continue; }
                    // every card left in hand is discarded by the Diamond; the ones that leave it for the line are Breach (or
                    // Beseech), Brain Freeze, and the Diamond unless it is on the battlefield. Beseech itself goes to the graveyard.
                    let mut fuel = s.gyn + hand.len() as i32 + s.unk - 2 - if lv >= 0 { 1 } else { 0 } + if bes { 1 } else { 0 };
                    if !fin_lib { fuel -= 1; }
                    if fuel < ctx.breach_fuel { continue; }
                    let rm1 = if bv != 0 { bv } else if bes { BESEECH as i32 } else { BREACH as i32 };
                    let rm2 = if fv != 0 { fv } else { BFREEZE as i32 };
                    let mut unc: Bk = 0;
                    let mut bk: Bk;
                    if bes {
                        // something to bargain other than the Diamond: Vexing Bauble when it is in play (else it counters the
                        // free Breach), then a permanent we lose nothing by, then a Petal / Treasure (one mana less for a paid
                        // counter), Defense Grid, and last Silas (a commander less for Fierce Guardianship)
                        let wp = ctx.memo.pay(&s.pool, self.red(BESEECH), 0, 3, 0);
                        if wp.is_empty() { continue; }
                        let (mut keep, mut shot, mut grid, mut cre) = (false, false, false, false);
                        for &c in s.bf.iter() {
                            let kk = (c & 255) as u8;
                            let t = kt(kk);
                            if t & (T_ART | T_ENCH | T_TOK) == 0 || kk == LED { continue; }
                            if t & T_CRE != 0 { cre = true; } else if kk == PETAL || kk == TREASURE { shot = true; } else if kk == GRID { grid = true; } else { keep = true; }
                        }
                        if self.bauble_on {
                            let mut b2 = s.bf;
                            b2.remove(find_perm(s, BAUBLE) as usize);
                            bk = backup_mask(&mut ctx.memo, hand, &b2, rm1, rm2, &wp, self.cmd_on, false, flare_mode(ctx.flare_prot, true));
                        } else if keep || shot || grid {
                            bk = backup_mask(&mut ctx.memo, hand, &s.bf, rm1, rm2, &wp, self.cmd_on, !keep && shot, flare_mode(ctx.flare_prot, true));
                            if !keep && !shot { bk &= !P_GRID; }
                        } else if cre {
                            bk = backup_mask(&mut ctx.memo, hand, &s.bf, rm1, rm2, &wp, rog_on, false, flare_mode(ctx.flare_prot, true));
                        } else { continue; }
                    } else {
                        // with Vexing Bauble in play a mana is kept to sacrifice it once Breach has resolved: the Diamond is
                        // cast for no mana, and so is its escape
                        let gen = self.red(BREACH) + if self.bauble_on { 1 } else { 0 };
                        let mut wp = ctx.memo.pay(&s.pool, gen, 0, 0, 1);
                        if wp.is_empty() { continue; }
                        // Mistrise Village ({U}, T: the next spell cannot be countered); Boseiju only covers instants and sorceries
                        if ctx.has[VILLAGE as usize] != 0 && s.bf.iter().any(|&p| (p & 255) as u8 == VILLAGE && p & TAP == 0) {
                            let p = ctx.memo.pay(&s.pool, gen, 1, 0, 1);
                            if !p.is_empty() { wp = p; unc = P_UNC; }
                        }
                        bk = backup_mask(&mut ctx.memo, hand, &s.bf, rm1, rm2, &wp, self.cmd_on, false, flare_mode(ctx.flare_prot, true));
                    }
                    bk = spell_only(bk, hand, BREACH); // Overmaster only covers instants and sorceries
                    // Force of Will, Misdirection and Disrupting Shoal exile a blue card to be cast, Commandeer two: cards that
                    // would have been fuel. They only count as backup when the line still has enough without them.
                    if fuel < ctx.breach_fuel + 1 { bk &= !(P_FOW | P_MISDIR | P_SHOAL); }
                    if fuel < ctx.breach_fuel + 2 { bk &= !P_CMDR; }
                    bk |= unc;
                    if (bk_level(bk) as i32 >= ctx.need_backup && ctx.need_backup < 3) || (ctx.need_backup == 3 && unc != 0) {
                        let mut a = Act::win(if bes { BESEECH } else { BREACH } as i32, bv, bk);
                        if bes { a.x = BREACH as i32; }
                        a.k2 = BFREEZE as i32; a.via2 = fv; a.via3 = lv; a.fuel = fuel;
                        return Some(a);
                    }
                }
            }
        }
        None
    }
}

fn expand_main(s: &St, ctx: &mut Ctx, target: i32) -> Vec<Act> {
    let bf = &s.bf;
    let hand = &s.hand;
    let (mut has_geist, mut has_birgi, mut rog_on, mut sil_on, mut has_city, mut has_led, mut has_opal) = (false, false, false, false, false, false, false);
    let mut n_cre = 0;
    let poly_dead = ctx.gris_gone || (s.gy != 0 && ctx.gris_only); // the polymorphs find nothing: Griselbrand is not in the library
    let mut shop_idx = 0usize;
    let mut shop_left = 0; // Mishra's Workshop: three mana a turn for artifact spells only; the amount used so far sits in its extra bits
    for i in 0..bf.len() {
        let k = (bf[i] & 255) as u8;
        if k == GEIST { has_geist = true; } else if k == BIRGI { has_birgi = true; } else if k == ROG { rog_on = true; } else if k == SILAS { sil_on = true; }
        else if k == CITY { has_city = true; } else if k == LED { has_led = true; } else if k == OPAL { has_opal = true; }
        else if k == WORKSHOP && (bf[i] >> 10) < 3 { shop_idx = i; shop_left = 3 - (bf[i] >> 10) as i32; }
        if kt(k) & T_CRE != 0 { n_cre += 1; }
    }
    // Vexing Bauble counters every spell cast without mana, ours too: no free permanents, no free counterspells, no free copies
    let bauble_on = find_perm(s, BAUBLE) >= 0;
    // ---- forced plays: free permanents with no choice attached are always right
    if !rog_on && s.rog_n == 0 && !bauble_on {
        let mut ns = *s;
        ns.rog_n = 1; ns.bf.push(ROG as u16 | SICK);
        if has_birgi { ns.pool[4] += 1; }
        normalize(&mut ns, ctx);
        return vec![Act::new(AT::Cast, Cls::Free, ROG as i32, ns)];
    }
    // With the Offer in hand a free artifact may be worth more as the spell it counters (or the spell its counterspell targets)
    if !hand.contains(&GAMBLE) && !(ctx.offer_on && hand.contains(&OFFER)) && !bauble_on {
        for &k in hand.iter() {
            if FORCED_FREE[k as usize] != 0 {
                let mut ns = *s;
                rm_hand(&mut ns, k); ns.bf.push(k as u16);
                if has_birgi { ns.pool[4] += 1; }
                normalize(&mut ns, ctx);
                return vec![Act::new(AT::Cast, Cls::Free, k as i32, ns)];
            }
        }
    }
    let mut out: Vec<Act> = vtake(ctx);
    let mut g = Gen {
        s, has_geist, has_birgi, has_city, has_led, has_opal, rog_on, cmd_on: rog_on || sil_on, bauble_on, shop_idx, shop_left, flare_in_hand: hand.contains(&FLARE) && !bauble_on,
        a_land: vtake(ctx), a_free: vtake(ctx), a_rock: vtake(ctx), a_rit: vtake(ctx), a_mana: vtake(ctx), a_tut: vtake(ctx), a_charge: vtake(ctx),
    };

    // ---- combat still pending: only precombat-legal development, then attack
    if s.pend != 0 {
        let mut last: i32 = -1;
        for &k in hand.iter() {
            if k as i32 == last { continue; }
            last = k as i32;
            if kt(k) & T_LAND != 0 { g.gen_land(ctx, k, 0); } else if (k == DIAMOND || k == CHROME) && !bauble_on { g.gen_free_choice(ctx, k, 0); }
        }
        g.a_land.sort_by_key(|a| LAND_RANK[a.k as usize]);
        out.append(&mut g.a_land);
        out.append(&mut g.a_free);
        for e in [ARTISAN, CURSE] {
            if !hand.contains(&e) { continue; }
            let pools = ctx.memo.pay(&s.pool, g.red(e), 0, 0, 1);
            for p in pools.iter() {
                let mut ns = *s;
                ns.pool = *p;
                // a colourless unit from a two-mana source: the second unit is lost when the phase ends
                if ns.pool[0] < s.pool[0] && ns.pool[0] > 0 { ns.pool[0] -= 1; }
                rm_hand(&mut ns, e); ns.bf.push(e as u16);
                if has_birgi { ns.pool[4] += 1; }
                normalize(&mut ns, ctx);
                let mut a = Act::new(AT::Cast, Cls::Rock, e as i32, ns);
                a.pre = true;
                out.push(a);
            }
        }
        let mut ns = *s;
        do_combat(&mut ns, ctx); normalize(&mut ns, ctx);
        out.push(Act::new(AT::Combat, Cls::Combat, NONE, ns));
        return out;
    }

    // ---- candidate cards: real hand cards plus every card a tutor wildcard could be
    let mut cands: Vec<(u8, i32)> = Vec::new();
    let mut last: i32 = -1;
    for &k in hand.iter() {
        if k as i32 == last { continue; }
        last = k as i32;
        if k == W_ANY || k == W_IS || k == W_SO { for &x in ctx.wt(k) { if lib_avail(s, ctx, x) { cands.push((x, k as i32)); } } }
        // the card Demonic Consultation named under --consultSafe: only Necropotence as the attempt itself here (the Breach
        // pieces are taken in breach_win); it is never anything else, so the line cannot use it for a polymorph
        else if k == W_CS { if ctx.is_win[NECRO as usize] != 0 && lib_avail(s, ctx, NECRO) { cands.push((NECRO, k as i32)); } }
        else { cands.push((k, 0)); }
    }
    let cmd_on = rog_on || sil_on;
    // ---- win checks first: the natural Breach win (it needs no Griselbrand, so it is taken first), then the others
    if ctx.breach {
        if let Some(a) = g.breach_win(ctx) { return vec![a]; }
    }
    for &(k, via) in &cands {
        if ctx.is_win[k as usize] != 0 {
            if k == NECRO && ctx.no_necro { continue; }
            if poly_dead && ctx.need_cre[k as usize] != 0 { continue; }
            if n_cre < ctx.cre_needed(k, s) { continue; }
            // a reanimation spell: Griselbrand is in the graveyard, or he is in hand and Lion's Eye Diamond discards him with the spell on the stack
            let led_gy = NEED_GY[k as usize] != 0 && s.gy == 0;
            if led_gy && !(NEED_GY[k as usize] == 2 && has_led && hand.contains(&GRISEL)) { continue; }
            let c = KC[k as usize];
            // with Vexing Bauble in play a mana has to be left to sacrifice it once Griselbrand is there, or the free spells
            // that win from him are countered (Necropotence does not need them this turn)
            let sac = if bauble_on && k != NECRO { 1 } else { 0 };
            let gen = g.red(k) + sac;
            let mut wp = ctx.memo.pay(&s.pool, gen, c[1] as i32, c[2] as i32, c[3] as i32);
            // The attempt cannot be countered when Boseiju's own mana pays part of an instant or sorcery (it is still untapped:
            // one generic less from the pool), or when Mistrise Village is untapped with {U} to spare for its ability.
            let mut unc: Bk = 0;
            if ctx.has[BOSEIJU as usize] != 0 || ctx.has[VILLAGE as usize] != 0 {
                let open = |x: u8| bf.iter().any(|&p| (p & 255) as u8 == x && p & TAP == 0);
                if kt(k) & (T_INST | T_SORC) != 0 && gen >= 1 && open(BOSEIJU) {
                    let p = ctx.memo.pay(&s.pool, gen - 1, c[1] as i32, c[2] as i32, c[3] as i32);
                    if !p.is_empty() { wp = p; unc = P_UNC; }
                }
                if unc == 0 && open(VILLAGE) {
                    let p = ctx.memo.pay(&s.pool, gen, c[1] as i32 + 1, c[2] as i32, c[3] as i32);
                    if !p.is_empty() { wp = p; unc = P_UNC; }
                }
            }
            if !wp.is_empty() {
                let (mut pv, mut pk) = (0, 0);
                let bk = unc | if led_gy { 0 } else {
                    let rm = if via != 0 { via } else { k as i32 };
                    let fm = flare_mode(ctx.flare_prot, ctx.need_cre[k as usize] == 0);
                    let b0 = backup_mask(&mut ctx.memo, &s.hand, &s.bf, rm, -1, &wp, cmd_on, false, fm);
                    let b0 = if ctx.tutor_prot { let r = tutor_prot_mask(ctx, s, &s.bf, rm, -1, &wp, cmd_on, false, fm, attempt_class_of(k as i32, false, false, false), s.t, b0); pv = r.1; pk = r.2; r.0 } else { b0 };
                    spell_only(b0, &s.hand, k)
                };
                // need_backup 3: only a line whose attempt cannot be countered will do (see find_best)
                if (bk_level(bk) as i32 >= ctx.need_backup && ctx.need_backup < 3) || (ctx.need_backup == 3 && unc != 0) { let mut a = Act::win(k as i32, via, bk); a.led_gy = led_gy; a.pv = pv; a.pk = pk; return vec![a]; }
            }
        } else if ctx.wheel_goal && IS_WHEEL[k as usize] != 0 && via == 0 { // only while asking "can this hand cast a wheel?" (mulligan option)
            let c = KC[k as usize];
            if !ctx.memo.pay(&s.pool, g.red(k), c[1] as i32, c[2] as i32, c[3] as i32).is_empty() { return vec![Act::win(k as i32, via, 0)]; }
        } else if k == BESEECH {
            if s.dug != 0 { continue; }
            let wp = ctx.memo.pay(&s.pool, g.red(k), 0, 3, 0);
            if wp.is_empty() { continue; }
            let (mut fodder_non_cre, mut fodder_cre, mut fodder_keep, mut fodder_not_grid) = (false, false, false, false);
            for &c in bf.iter() {
                let kk = (c & 255) as u8;
                let tt = kt(kk);
                if tt & (T_ART | T_ENCH | T_TOK) != 0 {
                    if kk != GRID { fodder_not_grid = true; }
                    // Defense Grid is the last thing to bargain away: a Petal goes first, and the Grid only when there is nothing else
                    if tt & T_CRE != 0 { fodder_cre = true; } else { fodder_non_cre = true; if kk != PETAL && kk != TREASURE && kk != GRID { fodder_keep = true; } }
                }
            }
            if !fodder_non_cre && !fodder_cre { continue; }
            let cre_left = if fodder_non_cre || bauble_on { n_cre } else { n_cre - 1 };
            for i in 0..ctx.win_kinds.len() {
                let x = ctx.win_kinds[i];
                if KV[x as usize] > 4 || (x == NECRO && ctx.no_necro) || (poly_dead && ctx.need_cre[x as usize] != 0) || (NEED_GY[x as usize] != 0 && s.gy == 0) || !lib_avail(s, ctx, x) || cre_left < ctx.cre_needed(x, s) { continue; }
                let mut bk = backup_mask(&mut ctx.memo, &s.hand, &s.bf, if via != 0 { via } else { BESEECH as i32 }, -1, &wp, rog_on || (sil_on && fodder_non_cre), !fodder_keep && !fodder_cre && fodder_not_grid, flare_mode(ctx.flare_prot, ctx.need_cre[x as usize] == 0));
                if !fodder_not_grid { bk &= !P_GRID; }
                if bauble_on { // the spell Beseech finds is cast for free: the Bauble has to be what is bargained away
                    let mut b2 = s.bf;
                    b2.remove(find_perm(s, BAUBLE) as usize);
                    bk = backup_mask(&mut ctx.memo, &s.hand, &b2, if via != 0 { via } else { BESEECH as i32 }, -1, &wp, cmd_on, false, flare_mode(ctx.flare_prot, ctx.need_cre[x as usize] == 0));
                }
                let (mut pv, mut pk) = (0, 0);
                if ctx.tutor_prot {
                    let cmd = if bauble_on { cmd_on } else { rog_on || (sil_on && fodder_non_cre) };
                    let mut b2 = s.bf;
                    if bauble_on { b2.remove(find_perm(s, BAUBLE) as usize); }
                    let r = tutor_prot_mask(ctx, s, &b2, if via != 0 { via } else { BESEECH as i32 }, -1, &wp, cmd, !bauble_on && !fodder_keep && !fodder_cre && fodder_not_grid,
                        flare_mode(ctx.flare_prot, ctx.need_cre[x as usize] == 0), attempt_class_of(x as i32, true, false, false), s.t, bk);
                    bk = r.0; pv = r.1; pk = r.2;
                    if !fodder_not_grid { bk &= !P_GRID; }
                }
                bk = spell_only(bk, &s.hand, NECRO); // Overmaster would cover Beseech the Mirror, not the spell it casts
                if (bk_level(bk) as i32) < ctx.need_backup { break; }
                let mut a = Act::win(BESEECH as i32, via, bk);
                a.x = x as i32; a.pv = pv; a.pk = pk;
                return vec![a];
            }
        }
    }
    // Thassa's Oracle (UU) with Demonic Consultation (B) or Tainted Pact (1B) cast in response to its trigger
    if ctx.oracle {
        let mut o_via: i32 = -1;
        let (mut n_any, mut n_is) = (0, 0);
        for &k in hand.iter() { if k == W_ANY { n_any += 1; } else if k == W_IS { n_is += 1; } }
        if hand.contains(&ORACLE) { o_via = 0; } else if n_any > 0 && lib_avail(s, ctx, ORACLE) { o_via = W_ANY as i32; }
        if o_via >= 0 {
            for pk in [CONSULT, PACT] {
                let mut p_via: i32 = -1;
                if hand.contains(&pk) { p_via = 0; }
                else if lib_avail(s, ctx, pk) { if n_is > 0 { p_via = W_IS as i32; } else if n_any >= (if o_via == W_ANY as i32 { 2 } else { 1 }) { p_via = W_ANY as i32; } }
                if p_via < 0 { continue; }
                let gg = if pk == PACT { if has_geist { 0 } else { 1 } } else { 0 };
                let wp = ctx.memo.pay(&s.pool, gg, 2, 1, 0);
                if wp.is_empty() { continue; }
                let bk = backup_mask(&mut ctx.memo, &s.hand, &s.bf, if o_via != 0 { o_via } else { ORACLE as i32 }, if p_via != 0 { p_via } else { pk as i32 }, &wp, cmd_on, false, flare_mode(ctx.flare_prot, true));
                if bk_level(bk) as i32 >= ctx.need_backup {
                    let mut a = Act::win(ORACLE as i32, o_via, bk);
                    a.k2 = pk as i32; a.via2 = p_via;
                    return vec![a];
                }
            }
        }
    }

    let mut real_land_playable = false;
    for &(k, via) in &cands {
        if via == W_CS as i32 { continue; } // Consultation's card is only ever the attempt
        let red = g.red(k);
        if kt(k) & T_LAND != 0 {
            let before = g.a_land.len();
            g.gen_land(ctx, k, via);
            if via == 0 && g.a_land.len() > before { real_land_playable = true; }
            continue;
        }
        match k {
            DIAMOND | CHROME | PETAL | LED | OPAL | AMBER | AMULET | MANTLE | ART0 | ROLLICK if bauble_on => {}
            DIAMOND | CHROME => {
                g.gen_free_choice(ctx, k, via);
                if ctx.offer_on && hand.contains(&OFFER) {
                    let mut riders: Vec<St> = Vec::new();
                    g.offer_riders(ctx, s, k, &mut riders);
                    for b in riders { g.gen_free_choice_from(ctx, k, via, &b); }
                    if via == 0 { g.offer_own(ctx, k); }
                }
            }
            PETAL | LED | OPAL | AMBER | AMULET | MANTLE | ART0 => { // only reached via wildcard, or with Gamble or the Offer in hand
                let mut ns = *s;
                g.take(&mut ns, k, via);
                if has_birgi { ns.pool[4] += 1; }
                let mut bases = vec![ns];
                g.offer_riders(ctx, &ns, k, &mut bases);
                for mut b in bases {
                    b.bf.push(k as u16);
                    normalize(&mut b, ctx);
                    g.a_free.push(Act::new(AT::Cast, Cls::Free, k as i32, b).via(via).lib(via != 0));
                }
                if via == 0 { g.offer_own(ctx, k); }
            }
            ROLLICK => { // free with a commander in play, and a creature of ours to point it at: the Offer counters it
                if via == 0 && cmd_on && n_cre > 0 { g.offer_own(ctx, k); }
            }
            VART2 => { // only worth casting as metalcraft / bargain fodder
                if has_opal || hand.contains(&OPAL) || hand.contains(&BESEECH) { g.gen_rock(ctx, k, via, red); }
            }
            GRID | FLAIL => { // the same, and as protection when the search is for a line that has some (see backup_mask)
                if ctx.need_backup != 0 || has_opal || hand.contains(&OPAL) || hand.contains(&BESEECH) { g.gen_rock(ctx, k, via, red); }
            }
            BAUBLE => { // the same; one is enough
                if !bauble_on && (ctx.need_backup != 0 || has_opal || hand.contains(&OPAL) || hand.contains(&BESEECH)) { g.gen_rock(ctx, k, via, red); }
            }
            SOLRING | VAULT | MONOLITH | SIGNET | FELLWAR | DRUM | POWDER | WISHCLAW | CURSE | ARTISAN | RAGAVAN | BIRGI | GEIST => g.gen_rock(ctx, k, via, red),
            DARKRIT | CABAL | RITE | RIT3R | JESKA | STRIKE | RAIN | SEETHING => {
                for base in g.cast_k(ctx, k, via) { g.push_rit(ctx, &base, k, via); }
            }
            CULLING | PLUNGE => {
                if n_cre > 0 { for base in g.cast_k(ctx, k, via) { for b2 in sac_variants(&base) { g.push_rit(ctx, &b2, k, via); } } }
            }
            REVERSAL => { // untap all nonland permanents
                let any = bf.iter().any(|&cc| kt((cc & 255) as u8) & T_LAND == 0 && untap_yield(cc) != 0);
                if any {
                    for mut ns in g.cast_k(ctx, k, via) {
                        for j in 0..ns.bf.len() { if kt((ns.bf[j] & 255) as u8) & T_LAND == 0 { ns.bf[j] &= !TAP; } }
                        normalize(&mut ns, ctx);
                        g.a_rit.push(Act::new(AT::Cast, Cls::Rit, k as i32, ns).via(via).lib(via != 0));
                    }
                }
            }
            STRINGS | TWIDDLE | SNAP => { // untap two permanents / one artifact or land / two lands: the ones that give the most mana back
                if k == SNAP && n_cre == 0 { continue; }
                let mut tg: Vec<(i32, usize)> = Vec::new();
                let mut seen_c: Vec<u16> = Vec::new();
                for j in 0..bf.len() {
                    if k == SNAP && kt((bf[j] & 255) as u8) & T_LAND == 0 { continue; }
                    let y = untap_yield(bf[j]);
                    if y != 0 && !seen_c.contains(&bf[j]) { seen_c.push(bf[j]); tg.push((y, j)); }
                }
                if tg.is_empty() { continue; }
                tg.sort_by(|a, b| b.0.cmp(&a.0));
                tg.truncate(4);
                let mut sets: Vec<Vec<usize>> = Vec::new();
                if k == TWIDDLE || tg.len() == 1 { for t in &tg { sets.push(vec![t.1]); } }
                else { for a in 0..tg.len() { for b in a + 1..tg.len() { sets.push(vec![tg[a].1, tg[b].1]); } } }
                for base in g.cast_k(ctx, k, via) {
                    for set in &sets {
                        let mut ns = base;
                        for &j in set { ns.bf[j] &= !TAP; }
                        normalize(&mut ns, ctx);
                        g.a_rit.push(Act::new(AT::Cast, Cls::Rit, k as i32, ns).via(via).x((bf[set[0]] & 255) as i32).lib(via != 0));
                    }
                }
            }
            CHAIN => { // research/32: Chain of Vapor on our own tapped rocks; each copy after the first costs a tapped land
                let mut tg: Vec<(i32, usize)> = Vec::new();
                for j in 0..bf.len() { let y = chain_yield(s, bf[j], bauble_on); if y > 0 { tg.push((y, j)); } }
                if tg.is_empty() { continue; }
                tg.sort_by(|a, b| b.0.cmp(&a.0)); // stable: the first of equal targets first
                tg.truncate(4);
                let mut lands: Vec<(i32, usize)> = (0..bf.len()).filter(|&j| bf[j] & TAP != 0 && kt((bf[j] & 255) as u8) & T_LAND != 0).map(|j| (chain_land_worth(bf[j]), j)).collect();
                lands.sort_by(|a, b| a.0.cmp(&b.0));
                let max_n = tg.len().min(1 + lands.len());
                for base in g.cast_k(ctx, k, via) {
                    let mut net = -1; // Chain's own {U}
                    for n in 1..=max_n {
                        net += tg[n - 1].0;
                        if net <= 0 { continue; } // nothing gained: not worth a card (and a land)
                        let mut ns = base;
                        let mut gone: Vec<usize> = tg[..n].iter().map(|t| t.1).chain(lands[..n - 1].iter().map(|l| l.1)).collect();
                        gone.sort_unstable_by(|a, b| b.cmp(a));
                        for &j in &gone {
                            let c = ns.bf.remove(j);
                            let kk = (c & 255) as u8;
                            if kt(kk) & T_LAND != 0 { gy_add(&mut ns, ctx, 1); } else { ns.hand.ins_sorted(kk); }
                        }
                        normalize(&mut ns, ctx);
                        let mut a = Act::new(AT::Cast, Cls::Rit, k as i32, ns).via(via).x((bf[tg[0].1] & 255) as i32).lib(via != 0);
                        a.fuel = net; // the mana the bounce nets once the cards are recast (for the game log)
                        g.a_rit.push(a);
                    }
                }
            }
            SHADOW => { // Shifting Shadow on a creature of ours: Griselbrand arrives in the next upkeep
                if n_cre == 0 || poly_dead || find_perm(s, SHADOW) >= 0 { continue; }
                for mut ns in g.cast_k(ctx, k, via) {
                    ns.bf.push(SHADOW as u16); normalize(&mut ns, ctx);
                    g.a_rock.push(Act::new(AT::Cast, Cls::Rock, k as i32, ns).via(via).lib(via != 0));
                }
            }
            SSG => {
                let mut ns = *s;
                g.take(&mut ns, k, via);
                ns.pool[4] += 1;
                g.a_mana.push(Act::new(AT::Exile, Cls::Mana, k as i32, ns).via(via).lib(via != 0));
            }
            ENTOMB | BURIED => { // Griselbrand from the library to the graveyard; the library is shuffled
                if !ctx.rean || s.gy != 0 || s.top != -1 || s.dug != 0 || !lib_avail(s, ctx, GRISEL) { continue; }
                for mut ns in g.cast_k(ctx, k, via) {
                    ns.taken.ins_sorted(GRISEL); ns.gy = 1; gy_add(&mut ns, ctx, 1); normalize(&mut ns, ctx);
                    g.a_rit.push(Act::new(AT::Entomb, Cls::Rit, k as i32, ns).via(via).lib(true));
                }
            }
            LOOTING | STUDY => { // with Griselbrand in hand: draw two, discard him and one more card (to the planner, one of the two it drew)
                if !ctx.rean || via != 0 || !hand.contains(&GRISEL) { continue; }
                for mut ns in g.cast_k(ctx, k, via) {
                    rm_hand(&mut ns, GRISEL); ns.gy = 1; ns.unk += 1; gy_add(&mut ns, ctx, 2); normalize(&mut ns, ctx);
                    g.a_rit.push(Act::new(AT::Loot, Cls::Rit, k as i32, ns).lib(true));
                }
            }
            PERSONAL => { // a sorcery to the top of the library, at sorcery speed
                if s.top != -1 || s.dug != 0 { continue; }
                for mut ns in g.cast_k(ctx, k, via) {
                    ns.top = W_SO as i32;
                    let mut a = Act::new(AT::Tutor, Cls::Tut, k as i32, ns).via(via).lib(true);
                    a.mk = W_SO as i32;
                    g.a_tut.push(a);
                }
            }
            VAMP | MYSTICAL | SEAL | SYMM | LDVAULT => {
                if s.top != -1 || s.dug != 0 { continue; }
                for mut ns in g.cast_k(ctx, k, via) {
                    ns.top = if k == MYSTICAL { W_IS } else { W_ANY } as i32;
                    let mut a = Act::new(AT::Tutor, Cls::Tut, k as i32, ns).via(via).lib(true);
                    a.mk = ns.top;
                    g.a_tut.push(a);
                }
            }
            PROBE => { // Gitaxian Probe (2 life): draws the card a top-deck tutor put on top, this turn. Otherwise a blank to the
                // planner (still cast with spare mana as a cantrip, see Game::try_cantrip)
                if via != 0 || s.top == -1 || s.dug != 0 { continue; }
                for mut ns in g.cast_k(ctx, k, via) {
                    let t = ns.top; ns.top = -1; ns.hand.ins_sorted(t as u8); normalize(&mut ns, ctx);
                    g.a_tut.push(Act::new(AT::Cast, Cls::Tut, k as i32, ns));
                }
            }
            INFERNAL => { // only with an empty hand (hellbent), which Lion's Eye Diamond in response also gives
                if s.top != -1 || s.dug != 0 { continue; }
                for mut base in g.cast_k(ctx, k, via) { g.push_tutor(ctx, &mut base, k, via, true); }
            }
            CONSULT | DT | PACT | GRIMTUT => {
                if k == CONSULT && ctx.risk < 1 { continue; }
                // --consultSafe: only for a card whose line does not need Griselbrand afterwards, and one is still in the library
                if k == CONSULT && ctx.consult_safe && !ctx.wt_cs.iter().any(|&x| lib_avail(s, ctx, x)) { continue; }
                if s.top != -1 || s.dug != 0 { continue; }
                if k == PACT && ctx.pact_risk && ctx.risk < 1 { continue; } // it may exile Griselbrand on the way down, which loses the game
                for mut base in g.cast_k(ctx, k, via) { g.push_tutor(ctx, &mut base, k, via, false); }
            }
            GAMBLE => {
                let need = if s.t >= ctx.last_turn { 2 } else { ctx.gamble_min };
                if s.top != -1 || s.dug != 0 || ctx.risk < 2 || (hand.len() as i32) + s.unk < need { continue; }
                for mut base in g.cast_k(ctx, k, via) { g.push_tutor(ctx, &mut base, k, via, false); }
            }
            INTENT => {
                if s.top != -1 || s.dug != 0 || n_cre == 0 { continue; }
                for base in g.cast_k(ctx, k, via) { for mut b2 in sac_variants(&base) { g.push_tutor(ctx, &mut b2, k, via, false); } }
            }
            BESEECH => { // no free win available (checked above): plain tutor to hand
                if s.top != -1 || s.dug != 0 { continue; }
                for mut base in g.cast_k(ctx, k, via) { g.push_tutor(ctx, &mut base, k, via, false); }
            }
            _ => { if IS_ROCK[k as usize] != 0 { g.gen_rock(ctx, k, via, red); } } // otherwise blanks, Flare (handled with rituals), win cards not payable yet
        }
    }
    // ---- commanders
    if !rog_on && s.rog_n > 0 {
        let pools = ctx.memo.pay(&s.pool, 2 * s.rog_n, 0, 0, 0);
        for p in pools.iter() {
            let mut ns = *s;
            ns.pool = *p; ns.rog_n += 1; ns.bf.push(ROG as u16 | SICK);
            if has_birgi { ns.pool[4] += 1; }
            normalize(&mut ns, ctx);
            g.a_rock.push(Act::new(AT::Cast, Cls::Rock, ROG as i32, ns));
        }
    }
    if !sil_on && ctx.silas_useful(s) {
        let sg = 1 + 2 * s.sil_n;
        let sw = sg.min(shop_left); // Silas is an artifact: Workshop mana pays his generic cost
        let pools = ctx.memo.pay(&s.pool, sg - sw, 1, 1, 0);
        for p in pools.iter() {
            let mut ns = *s;
            ns.pool = *p; ns.sil_n += 1;
            if sw != 0 { ns.bf[shop_idx] += (sw << 10) as u16; }
            ns.bf.push(SILAS as u16 | SICK);
            if has_birgi { ns.pool[4] += 1; }
            normalize(&mut ns, ctx);
            g.a_rock.push(Act::new(AT::Cast, Cls::FreeX, SILAS as i32, ns));
        }
    }
    let mut a_late: Vec<Act> = Vec::new();
    // ---- permanents with explicit (one-shot or modal) abilities
    for i in 0..bf.len() {
        let c = bf[i];
        if bf[..i].contains(&c) { continue; } // identical permanents: one copy's abilities is enough
        let k = (c & 255) as u8;
        let tapped = c & TAP != 0;
        let x = (c >> 10) as i32;
        match k {
            PETAL | TREASURE => {
                let mut ns = *s; ns.bf.remove(i); ns.pool[7] += 1; if k == PETAL { gy_add(&mut ns, ctx, 1); } normalize(&mut ns, ctx);
                g.a_mana.push(Act::new(AT::Mana, Cls::Mana, k as i32, ns));
            }
            VAULT | MONOLITH | BASALT => {
                if !tapped { let mut ns = *s; ns.bf[i] |= TAP; ns.pool[0] += 3; g.a_mana.push(Act::new(AT::Mana, Cls::Mana, k as i32, ns)); }
            }
            TOWER => {
                if !tapped {
                    let mut ns = *s; ns.bf[i] |= TAP; ns.pool[0] += 1;
                    g.a_mana.push(Act::new(AT::Mana, Cls::Mana, k as i32, ns));
                    let mut seen_k: Vec<u8> = Vec::new();
                    for j in 0..bf.len() {
                        let kk = (bf[j] & 255) as u8;
                        if kt(kk) & T_CRE == 0 || seen_k.contains(&kk) { continue; }
                        seen_k.push(kk);
                        let mut n2 = *s; n2.bf[i] |= TAP; n2.pool[2] += 2; remove_perm(&mut n2, j); normalize(&mut n2, ctx);
                        g.a_mana.push(Act::new(AT::Mana, Cls::Mana, k as i32, n2).x(kk as i32));
                    }
                }
            }
            SPIRE | ENCAMP => { // still untapped: we control no artifact (Holdout Settlement: no untapped creature), so it makes colourless only
                if !tapped { let mut ns = *s; ns.bf[i] |= TAP; ns.pool[0] += 1; g.a_mana.push(Act::new(AT::Mana, Cls::Mana, k as i32, ns)); }
            }
            // Tapped for plain mana only as a last resort: left untapped they make the attempt uncounterable (see the win checks)
            BOSEIJU | VILLAGE => {
                if !tapped { let mut ns = *s; ns.bf[i] |= TAP; ns.pool[if k == VILLAGE { 1 } else { 0 }] += 1; a_late.push(Act::new(AT::Mana, Cls::Mana, k as i32, ns)); }
            }
            VEIN => {
                if !tapped {
                    let mut ns = *s; ns.bf[i] |= TAP; ns.pool[0] += 1;
                    g.a_mana.push(Act::new(AT::Mana, Cls::Mana, k as i32, ns));
                    let mut n2 = *s; n2.bf.remove(i); n2.pool[0] += 2; gy_add(&mut n2, ctx, 1);
                    g.a_mana.push(Act::new(AT::Mana, Cls::Mana, k as i32, n2).x(1));
                }
            }
            SACL_U | SACL_B | SACL_R => {
                if !tapped {
                    let col = SACL_COL[k as usize] as usize;
                    let mut ns = *s; ns.bf[i] |= TAP; ns.pool[col] += 1;
                    g.a_mana.push(Act::new(AT::Mana, Cls::Mana, k as i32, ns));
                    let mut n2 = *s; n2.bf.remove(i); n2.pool[col] += 2; gy_add(&mut n2, ctx, 1);
                    g.a_mana.push(Act::new(AT::Mana, Cls::Mana, k as i32, n2).x(1));
                }
            }
            PSTAFF => { // {2}{U},{T}: the creature goes to the bottom, Griselbrand comes off the top
                if !tapped && n_cre > 0 && !poly_dead {
                    let wp = ctx.memo.pay(&s.pool, if bauble_on { 3 } else { 2 }, 1, 0, 0);
                    if !wp.is_empty() {
                        let bk = backup_mask(&mut ctx.memo, &s.hand, &s.bf, -1, -1, &wp, cmd_on, false, flare_mode(ctx.flare_prot, false));
                        let (bk, pv, pk) = tutor_prot_mask(ctx, s, &s.bf, -1, -1, &wp, cmd_on, false, flare_mode(ctx.flare_prot, false), 11, s.t, bk);
                        if bk_level(bk) as i32 >= ctx.need_backup { let mut a = Act::win(PSTAFF as i32, 0, bk); a.pv = pv; a.pk = pk; return vec![a]; }
                    }
                }
            }
            NEEDLE | DEPL_B | DEPL_U => {
                if !tapped && x > 0 {
                    let mut ns = *s; ns.pool[DEPL_COL[k as usize] as usize] += 2;
                    if x == 1 { ns.bf.remove(i); gy_add(&mut ns, ctx, 1); } else { ns.bf[i] = k as u16 | TAP | (((x - 1) as u16) << 10); }
                    g.a_mana.push(Act::new(AT::Mana, Cls::Mana, k as i32, ns));
                }
            }
            AMULET => {
                if !tapped {
                    if x > 0 {
                        let mut ns = *s; ns.bf[i] = AMULET as u16 | TAP; ns.pool[[0usize, 1, 2, 4, 0][x as usize]] += 1;
                        g.a_mana.push(Act::new(AT::Mana, Cls::Mana, k as i32, ns));
                    } else {
                        let pres = present_bits(&s.pool);
                        let cols = if ctx.poly_deck { [R, U, B] } else { [B, U, R] };
                        for col in cols {
                            for &m in mintab(col, pres) {
                                let mut ns = *s; ns.pool[m as usize] -= 1;
                                ns.bf[i] = AMULET as u16 | TAP | ((if col == U { 1 } else if col == B { 2 } else { 3 }) << 10);
                                g.a_charge.push(Act::new(AT::Charge, Cls::Rock, k as i32, ns).x(col as i32));
                            }
                        }
                        if s.pool[0] != 0 {
                            let mut ns = *s; ns.pool[0] -= 1; ns.bf[i] = AMULET as u16 | TAP | (4 << 10);
                            g.a_charge.push(Act::new(AT::Charge, Cls::Rock, k as i32, ns).x(0));
                        }
                    }
                }
            }
            LED => {
                for col in [B, U, R] {
                    let mut ns = *s; ns.bf.remove(i);
                    if ctx.rean && hand.contains(&GRISEL) { ns.gy = 1; }
                    gy_add(&mut ns, ctx, 1 + hand.len() as i32 + s.unk); // the Diamond and the hand it discards
                    ns.hand.clear(); ns.unk = 0; ns.pool[col as usize] += 3; normalize(&mut ns, ctx);
                    g.a_mana.push(Act::new(AT::Led, Cls::Mana, k as i32, ns).x(col as i32));
                }
            }
            FLAIL => { // equip {2}, when the search is for a line with protection
                if x == 0 && n_cre > 0 && ctx.need_backup != 0 {
                    let j = (0..bf.len()).find(|&q| kt((bf[q] & 255) as u8) & T_CRE != 0).unwrap();
                    let pools = ctx.memo.pay(&s.pool, 2, 0, 0, 0);
                    for p in pools.iter() {
                        let mut ns = *s; ns.pool = *p; ns.bf[i] = c | (1 << 10); ns.bf[j] |= 2 << 10; normalize(&mut ns, ctx);
                        g.a_rock.push(Act::new(AT::Equip, Cls::FreeX, k as i32, ns));
                    }
                }
            }
            MANTLE => { // equip {1}: prefer a creature that can tap right away
                if x == 0 && n_cre > 0 {
                    let mut j: i32 = -1;
                    for q in 0..bf.len() {
                        let cc = bf[q];
                        if kt((cc & 255) as u8) & T_CRE == 0 { continue; }
                        if cc & (TAP | SICK) == 0 { j = q as i32; break; }
                        if j < 0 { j = q as i32; }
                    }
                    let pools = ctx.memo.pay(&s.pool, 1, 0, 0, 0);
                    for p in pools.iter() {
                        let mut ns = *s; ns.pool = *p; ns.bf[i] = c | (1 << 10); ns.bf[j as usize] |= 1 << 10; normalize(&mut ns, ctx);
                        g.a_rock.push(Act::new(AT::Equip, Cls::Rock, k as i32, ns));
                    }
                }
            }
            WISHCLAW => { // {1},T: tutor to hand, sorcery timing on your own turn
                if !tapped && s.top == -1 && s.dug == 0 {
                    let pools = ctx.memo.pay(&s.pool, 1, 0, 0, 0);
                    for p in pools.iter() {
                        let mut base = *s; base.pool = *p; base.bf.remove(i);
                        g.push_tutor(ctx, &mut base, WISHCLAW, 0, false);
                    }
                }
            }
            GATES => { // {T}: C, or {1},{T}: one mana of any colour
                if !tapped {
                    let mut ns = *s; ns.bf[i] |= TAP; ns.pool[0] += 1;
                    g.a_mana.push(Act::new(AT::Mana, Cls::Mana, k as i32, ns));
                    let pools = ctx.memo.pay(&s.pool, 1, 0, 0, 0);
                    for p in pools.iter() {
                        let mut n2 = *s; n2.pool = *p; n2.bf[i] |= TAP; n2.pool[7] += 1;
                        g.a_mana.push(Act::new(AT::Filter, Cls::Mana, k as i32, n2));
                    }
                }
            }
            FLAND_UB | FLAND_BR | SIG_UB | SIG_UR | SIG_BR => {
                if !tapped {
                    let o = FILTER_OUT[k as usize];
                    let pools = ctx.memo.pay(&s.pool, 1, 0, 0, 0);
                    for p in pools.iter() {
                        let mut ns = *s; ns.pool = *p; ns.bf[i] |= TAP; ns.pool[o[0] as usize] += 1; ns.pool[o[1] as usize] += 1;
                        g.a_mana.push(Act::new(AT::Filter, Cls::Mana, k as i32, ns));
                    }
                }
            }
            STAR => { // {1},{T}, sacrifice: one mana of any colour (the card it draws is not modelled)
                let pools = ctx.memo.pay(&s.pool, 1, 0, 0, 0);
                for p in pools.iter() {
                    let mut ns = *s; ns.pool = *p; ns.bf.remove(i); ns.pool[7] += 1; gy_add(&mut ns, ctx, 1);
                    g.a_mana.push(Act::new(AT::Filter, Cls::Mana, k as i32, ns));
                }
            }
            GILDED => {
                if !tapped {
                    for col in [B, U, R] {
                        let mut ns = *s; ns.bf[i] |= TAP; ns.pool[col as usize] += 3;
                        g.a_mana.push(Act::new(AT::Filter, Cls::Mana, k as i32, ns));
                    }
                }
            }
            KEY => { // {1},{T}: untap an artifact. Mana Vault and Grim Monolith stay tapped between turns, so this also works a turn later.
                if !tapped {
                    let mut seen_t: Vec<u8> = Vec::new();
                    for j in 0..bf.len() {
                        let cj = bf[j];
                        let kj = (cj & 255) as u8;
                        if cj & TAP == 0 || seen_t.contains(&kj) || !(kj == VAULT || kj == MONOLITH || kj == BASALT || kj == SOLRING || kj == SAURON || kj == GILDED) { continue; }
                        seen_t.push(kj);
                        let pools = ctx.memo.pay(&s.pool, 1, 0, 0, 0);
                        for p in pools.iter() {
                            let mut ns = *s; ns.pool = *p; ns.bf[i] |= TAP; ns.bf[j] &= !TAP; normalize(&mut ns, ctx);
                            g.a_mana.push(Act::new(AT::Untap, Cls::Mana, k as i32, ns).x(kj as i32));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if g.a_land.len() > 1 { g.a_land.sort_by_key(|a| LAND_RANK[a.k as usize]); }
    // Gamble discards at random, so it is cast as soon as it can be paid for, while the hand is at its fullest
    let mut n_gam = 0;
    for a in &g.a_tut { if a.k == GAMBLE as i32 && a.via == 0 { out.push(*a); n_gam += 1; } }
    out.append(&mut g.a_land);
    out.append(&mut g.a_free);
    out.append(&mut g.a_rock);
    out.append(&mut g.a_charge); // storing spare mana in Jeweled Amulet comes after every other development
    if s.t < target && !(real_land_playable && !has_city) { out.push(Act::new(AT::Pass, Cls::Pass, NONE, end_turn(s))); }
    out.append(&mut g.a_rit);
    out.append(&mut g.a_mana);
    for a in &g.a_tut { if n_gam == 0 || a.k != GAMBLE as i32 || a.via != 0 { out.push(*a); } }
    out.append(&mut a_late);
    for v in [g.a_land, g.a_free, g.a_rock, g.a_rit, g.a_mana, g.a_tut, g.a_charge] { vgive(ctx, v); }
    if ctx.offer_on { for a in out.iter_mut() { if a.s.rider != 0 { a.offer = a.s.rider as i32; a.s.rider = 0; } } }
    out
}

/// Move lists are reused instead of allocated for every position.
#[inline]
pub fn vtake(ctx: &mut Ctx) -> Vec<Act> { ctx.vbuf.pop().unwrap_or_else(|| Vec::with_capacity(32)) }
#[inline]
pub fn vgive(ctx: &mut Ctx, mut v: Vec<Act>) { v.clear(); if ctx.vbuf.len() < 256 { ctx.vbuf.push(v); } }

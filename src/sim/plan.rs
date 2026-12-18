//! The planner: depth-first search for a line that needs no unknown card, and the choice between lines.
use super::*;

/// A line the planner found: its plays, the turn of the attempt, how risky it is and whether it is Necropotence.
#[derive(Clone, Debug)]
pub struct Line {
    pub plan: Vec<Act>,
    pub turn: i32,
    pub risk: i32,
    pub necro: bool,
}
impl Line {
    pub fn last(&self) -> &Act { self.plan.last().unwrap() }
}

pub fn possible(s: &St, ctx: &Ctx, nn: bool) -> bool {
    let ok = |k: u8| IS_TUTOR[k as usize] != 0 || (ctx.is_win[k as usize] != 0 && !(nn && k == NECRO)) || (k == ORACLE && ctx.oracle) || k == SHADOW || k == PSTAFF
        || (k == BREACH && ctx.breach);
    for &k in s.hand.iter() { if ok(k) { return true; } }
    if s.top != -1 && ok(s.top as u8) { return true; }
    for &c in s.bf.iter() { let k = (c & 255) as u8; if k == WISHCLAW || k == SHADOW || k == PSTAFF { return true; } }
    if let Some(f) = &ctx.fut { for &k in f.iter().skip(s.fi as usize) { if ok(k) { return true; } } }
    false
}

fn dfs(s: &St, ctx: &mut Ctx, target: i32, nodes: &mut i64) -> Option<Vec<Act>> {
    if ctx.seen.add(s) { return None; }
    *nodes += 1;
    if *nodes > ctx.max_nodes { ctx.budget_hit = true; return None; }
    let acts = expand(s, ctx, target);
    for a in &acts { if a.win { return Some(vec![*a]); } }
    for a in &acts {
        if let Some(mut r) = dfs(&a.s, ctx, target, nodes) { r.push(*a); return Some(r); }
    }
    vgive(ctx, acts);
    None
}
pub fn search(s0: &St, ctx: &mut Ctx, target: i32) -> Option<Vec<Act>> { search_in(s0, ctx, target, true) }
/// `fresh` false: the dead ends of the base search (see `find_best`) are not walked again.
fn search_in(s0: &St, ctx: &mut Ctx, target: i32, fresh: bool) -> Option<Vec<Act>> {
    let mut nodes = 0;
    if fresh { ctx.seen.reset(); } else { ctx.seen.next_search(); }
    // Griselbrand in hand: a polymorph would find nothing, so only the lines that do not need him count (Necropotence)
    let gone0 = ctx.gris_gone;
    if ctx.gris_only && s0.hand.contains(&GRISEL) { ctx.gris_gone = true; }
    let r = dfs(s0, ctx, target, &mut nodes);
    ctx.nodes += nodes;
    ctx.gris_gone = gone0;
    r.map(|mut r| { r.reverse(); r })
}

/// Worth of a found line when comparing plays: turn-2 full value, turn 3 discounted, weighted by its odds.
pub fn plan_value(r: &Line, cfg: &Cfg) -> f64 {
    let mut v = (if r.turn <= 2 { 1.0 } else { cfg.v_t3 }) * (if r.necro { 0.9 } else { 1.0 });
    for a in &r.plan {
        if a.t != AT::Tutor { continue; }
        if a.k == CONSULT as i32 { v *= 0.93; }
        else if a.rk != 0 { v *= 0.75; }
        else if a.k == GAMBLE as i32 { let h = (a.s.hand.len() as i32 + a.s.unk) as f64; v *= (h - 1.0) / h; }
    }
    v
}
pub fn plan_risk(plan: &[Act]) -> i32 {
    let mut r = 0;
    for a in plan {
        if a.k == GAMBLE as i32 && a.t == AT::Tutor { r = 2; }
        else if (a.k == CONSULT as i32 || a.rk != 0) && a.t == AT::Tutor && r < 1 { r = 1; }
    }
    r
}
pub fn plan_necro(plan: &[Act]) -> bool {
    let a = plan.last().unwrap();
    a.k == NECRO as i32 || (a.k == BESEECH as i32 && a.x == NECRO as i32)
}
fn mk(q: Vec<Act>, t: i32) -> Line {
    let risk = plan_risk(&q);
    let necro = plan_necro(&q);
    Line { plan: q, turn: t, risk, necro }
}

/// Best line that needs no unknown card, or None.
/// Preference among lines landing by `safe_by` (turn 2):
///   1. least risky (0 = deterministic, 1 = Demonic Consultation as a tutor, or Tainted Pact in a polymorph list, 2 = Gamble)
///   2. a real win (Ad Nauseam, polymorph, Oracle combo) before Necropotence
///   3. earliest turn
/// After that, later turns in order with the same tie-breaks.
pub fn find_best(s: &St, ctx: &mut Ctx, max_turn: i32, safe_by: i32) -> Option<Line> {
    if !possible(s, ctx, false) { return None; }
    let max_risk = ctx.max_risk;
    let tiers: &[bool] = if ctx.has_necro_goal && ctx.has_other_goal && possible(s, ctx, true) { &[true, false] } else { &[false] };
    let win = max_turn.min(safe_by.max(s.t));
    let try_window = |ctx: &mut Ctx, lo: i32, hi: i32| -> Option<Line> {
        ctx.risk = max_risk; ctx.no_necro = false;
        let p = search(s, ctx, hi)?;
        // Every position that search visited, other than the ones on the line it found, was a dead end: no line from it by
        // turn `hi` with every play allowed, so none with fewer plays allowed (less risk, no Necropotence)
        // or by an earlier turn either. The searches below do not walk them again.
        ctx.seen.keep_as_base();
        ctx.seen.forget(s);
        for a in &p { ctx.seen.forget(&a.s); }
        if lo == hi && plan_risk(&p) == 0 && (tiers.len() == 1 || !plan_necro(&p)) { return Some(mk(p, hi)); }
        // `p` is the first line the depth-first search meets with every play allowed. A search with fewer plays allowed (less
        // risk, no Necropotence) for the same turn walks the same tree in the same order with some branches missing, and
        // every branch before `p` was a dead end. So when `p` itself keeps to the limits, that search would return `p`.
        let (p_risk, p_necro) = (plan_risk(&p), plan_necro(&p));
        for risk in 0..=max_risk {
            for &nn in tiers {
                for t in lo..=hi {
                    let q = if t == hi && p_risk <= risk && !(nn && p_necro) { Some(p.clone()) } else { ctx.risk = risk; ctx.no_necro = nn; search_in(s, ctx, t, false) };
                    if let Some(q) = q { return Some(mk(q, t)); }
                }
            }
        }
        Some(mk(p, hi))
    };
    let mut r = try_window(ctx, s.t, win);
    let mut t = win + 1;
    while r.is_none() && t <= max_turn { r = try_window(ctx, t, t); t += 1; }
    // Last tie-break: same risk, same kind of attempt, same turn, but with backup still in hand (free backup first).
    if let (Some(rr), true) = (&r, ctx.want_backup) {
        let mut have: Bk = 0;
        // research/28_field: Flare of Duplication counts as protection in hand only when it protects attempts (`pb`)
        let pbk = |k: u8| -> Bk { if k == FLARE && !ctx.flare_prot { 0 } else { pb(k) } };
        for &k in s.hand.iter() { have |= pbk(k); }
        if let Some(f) = &ctx.fut { for &k in f.iter().skip(s.fi as usize) { have |= pbk(k); } }
        // protection that works from the battlefield: Conqueror's Flail may still need equipping
        for &c in s.bf.iter() { have |= PB[(c & 255) as usize] as Bk & (P_GRID | P_BAUBLE | P_FLAIL | P_UNC); }
        // research/30_engine_fixes: a tutor (or a tutored card, or Wishclaw Talisman in play) may fetch protection
        if ctx.tutor_prot && (s.hand.iter().any(|&k| IS_TUTOR[k as usize] != 0) || s.bf.iter().any(|&c| (c & 255) as u8 == WISHCLAW)) {
            for i in 0..ctx.prot_kinds.len() { let k = ctx.prot_kinds[i]; if lib_avail(s, ctx, k) { have |= pbk(k); } }
            if ctx.has[GRID as usize] != 0 && lib_avail(s, ctx, GRID) { have |= P_GRID; }
        }
        let cur = bk_level(rr.last().bk) as i32;
        let (r_risk, r_necro, r_turn) = (rr.risk, rr.necro, rr.turn);
        let multi = tiers.len() > 1;
        let want = |ctx: &mut Ctx, l: i32| -> Option<Vec<Act>> {
            ctx.risk = r_risk; ctx.no_necro = multi && !r_necro; ctx.need_backup = l;
            let q = search(s, ctx, r_turn);
            ctx.need_backup = 0;
            q
        };
        // Boseiju or Mistrise Village is there (or in hand, or about to be drawn) and the line found does not use it: a line of
        // the same kind and turn whose attempt cannot be countered comes first, whatever else the first line holds.
        let mut unc_found = false;
        if have & P_UNC != 0 && rr.last().bk & P_UNC == 0 {
            let hit = ctx.budget_hit;
            if let Some(q) = want(ctx, 3) {
                if plan_risk(&q) == r_risk && plan_necro(&q) == r_necro { r = Some(mk(q, r_turn)); unc_found = true; }
            }
            ctx.budget_hit = hit;
        }
        let cur = if unc_found { 2 } else { cur };
        // Both levels would be tried (free backup, then any backup). A line with free backup is also a line with backup,
        // so if the search for any backup finds nothing (within budget) the search for free backup cannot either.
        let mut any: Option<Option<Vec<Act>>> = None; // None: not searched (undefined)
        let mut skip = false;
        if cur == 0 && have & PROT_FREE != 0 {
            let hit = ctx.budget_hit;
            ctx.budget_hit = false;
            let a = want(ctx, 1);
            let ran_out = ctx.budget_hit;
            ctx.budget_hit = hit;
            if ran_out { any = None; } else if a.is_none() { skip = true; any = Some(None); } else { any = Some(a); }
        }
        if !skip {
            let mut l = 2;
            while l > cur {
                let cond = if l == 2 { have & PROT_FREE != 0 } else { have != 0 };
                if cond {
                    let q = if l == 1 && any.is_some() { any.take().unwrap() } else { want(ctx, l) };
                    if let Some(q) = q {
                        if plan_risk(&q) == r_risk && plan_necro(&q) == r_necro { r = Some(mk(q, r_turn)); break; }
                    }
                }
                l -= 1;
            }
        }
        // waitBackup: still no protection this turn. A line of the same kind that has it on a later turn (free first), no
        // later than turn `waitBackup`, is taken instead.
        if ctx.wait_backup != 0 && have != 0 && r.as_ref().is_some_and(|x| bk_level(x.last().bk) == 0) {
            let till = max_turn.min(ctx.wait_backup.max(s.t));
            'wait: for t in r_turn + 1..=till {
                for l in [2, 1] {
                    if !(if l == 2 { have & PROT_FREE != 0 } else { have != 0 }) { continue; }
                    ctx.risk = r_risk; ctx.no_necro = multi && !r_necro; ctx.need_backup = l;
                    let q = search(s, ctx, t);
                    ctx.need_backup = 0;
                    if let Some(q) = q {
                        if plan_risk(&q) == r_risk && plan_necro(&q) == r_necro { r = Some(mk(q, t)); break 'wait; }
                    }
                }
            }
        }
    }
    ctx.no_necro = false;
    ctx.risk = max_risk;
    r
}

/// Which real card did the wildcard created at plan step i turn out to be?
pub fn resolve_binding(steps: &[Act], i: usize) -> i32 {
    let w = steps[i].mk;
    let mut in_hand = steps[i].s.top != w;
    for a in &steps[i + 1..] {
        if a.t == AT::Draw { in_hand = true; continue; }
        if !in_hand { continue; }
        if a.via == w { return a.k; }
        if a.via2 == w { return a.k2; }
        if a.via3 == w { return LED as i32; } // the natural Breach win: the Lion's Eye Diamond it casts
        if a.win && a.pv == w { return a.pk; } // research/30: a spare tutored card fetched as protection
        if a.t == AT::Led || a.led != 0 { return -1; }
    }
    -1
}

// ---------------------------------------------------------------- wheels
/// Ways to cast a wheel from this position: the position once the wheel is paid for (its hand is still the old one;
/// it is replaced when the wheel resolves). Lion's Eye Diamond is cracked in response, since the hand is going anyway.
/// The score is what the new seven will have to work with: floating mana first, then lands kept for later turns.
pub fn wheel_acts(s: &St, ctx: &mut Ctx) -> Vec<Act> {
    let mut out = Vec::new();
    if s.ph != 1 || s.pend != 0 { return out; }
    let (mut has_geist, mut has_birgi, mut led, mut lands) = (false, false, -1i32, 0);
    for i in 0..s.bf.len() {
        let k = (s.bf[i] & 255) as u8;
        if k == GEIST { has_geist = true; } else if k == BIRGI { has_birgi = true; } else if k == LED { led = i as i32; }
        if kt(k) & T_LAND != 0 { lands += 1; }
    }
    let mut last: i32 = -1;
    for &k in s.hand.iter() {
        if k as i32 == last || IS_WHEEL[k as usize] == 0 { continue; }
        last = k as i32;
        let c = KC[k as usize];
        let g = if has_geist { c[0] as i32 - 1 } else { c[0] as i32 };
        let pools = ctx.memo.pay(&s.pool, g, c[1] as i32, c[2] as i32, c[3] as i32);
        for p in pools.iter() {
            let mut ns = *s;
            ns.pool = *p;
            rm_hand(&mut ns, k);
            if has_birgi { ns.pool[4] += 1; }
            if led >= 0 { ns.bf.remove(led as usize); ns.pool[if ctx.poly_deck { 4 } else { 2 }] += 3; }
            let mut score = (if s.t < ctx.last_turn { 12 * lands } else { 0 }) + (if ns.top != -1 && k != TWISTER { 25 } else { 0 }) + (if ns.land != 0 { 0 } else { 3 });
            for m in 0..8 { score += ns.pool[m] * (if m != 0 { 11 } else { 10 }); }
            let mut a = Act::new(AT::Wheel, Cls::Wheel, k as i32, ns);
            a.led = if led >= 0 { 1 } else { 0 };
            a.score = score;
            out.push(a);
        }
    }
    out
}
/// The line for this turn that ends by casting a wheel with the most left to work with, or None when no wheel can be cast this turn.
pub fn best_wheel(s0: &St, ctx: &mut Ctx) -> Option<Vec<Act>> {
    let (risk, no_n, nb) = (ctx.risk, ctx.no_necro, ctx.need_backup);
    ctx.risk = 0; ctx.no_necro = false; ctx.need_backup = 0; // no Consultation or Gamble on the way to a wheel
    let mut best: Option<Vec<Act>> = None;
    let mut best_score = -1;
    let mut nodes: i64 = 0;
    let mut line: Vec<Act> = Vec::new();
    ctx.seen.reset();
    fn go(s: &St, s0t: i32, ctx: &mut Ctx, nodes: &mut i64, line: &mut Vec<Act>, best: &mut Option<Vec<Act>>, best_score: &mut i32) {
        if ctx.seen.add(s) { return; }
        *nodes += 1;
        if *nodes > 30000 { return; }
        for a in wheel_acts(s, ctx) {
            if a.score > *best_score {
                *best_score = a.score;
                let mut b = line.clone();
                b.push(a);
                *best = Some(b);
            }
        }
        for a in expand(s, ctx, s0t) {
            if a.win || a.s.ph != 1 { continue; }
            line.push(a);
            go(&a.s, s0t, ctx, nodes, line, best, best_score);
            line.pop();
        }
    }
    go(s0, s0.t, ctx, &mut nodes, &mut line, &mut best, &mut best_score);
    ctx.risk = risk; ctx.no_necro = no_n; ctx.need_backup = nb; ctx.nodes += nodes;
    best
}

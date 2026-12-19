//! What is a resolved Necropotence worth: necro_model.py, with the requested number of samples per game
//! (the Python asks for N but its executed head resets N to 1 unless conv.py patches it; here N is N).
use crate::rng::Rng;
use crate::rules::*;
use crate::trace::*;
use rayon::prelude::*;
use serde_json::{json, Map, Value};

pub const KEY_NOENABLER: &str = "no Borne Upon a Wind or Final Fortune";
pub const KEY_NOMANA: &str = "enabler found, not two mana for it";
pub const KEY_WINS: &str = "wins";
pub const KEY_NOWIN: &str = "enabler cast, no win (mana or pieces)";
pub const KEY_CTR: &str = "wins holding a free counterspell";

/// `loss`: life paid before the draws without Imperial Seal and the lands (those are known per sample: which SEAL card was
/// cast, which land of a kind is in play); `seal`: Imperial Seal / Scheming Symmetry tutors logged; `pact_bk`: Pact of
/// Negation was among the backup for the Necropotence attempt.
pub struct NecroGame { pub hand0: Vec<usize>, pub bf0: Vec<usize>, pub lib0: Vec<usize>, pub rog: bool, pub loss: i32, pub turn: i32, pub first_played: i32, pub seal: i32, pub pact_bk: bool }

/// the games with a `state:` line and a `CAST NECRO` line, as necro_model.py selects them
pub fn necro_games(w: &World) -> Vec<NecroGame> {
    let mut v = vec![];
    for g in &w.trace.games {
        let Some(st) = g.lines.iter().map(|l| l.trim()).find(|l| l.starts_with("state:")) else { continue };
        if !g.lines.iter().any(|l| l.contains("CAST NECRO")) { continue; }
        let Some(m) = parse_state(st) else { continue };
        let mut hand0 = split_ids(m.hand);
        let bf0: Vec<String> = split_ids(m.bf).into_iter().map(|x| x.trim_end_matches('*').to_string()).collect();
        let lib0 = split_ids(m.lib);
        if let Some(i) = hand0.iter().position(|x| x == "NECRO") { hand0.remove(i); }
        let played = played_lands(&g.lines);
        let fetches = played.iter().filter(|(_, n)| w.rules.fetch_names.iter().any(|f| n.contains(f.as_str()))).count() as i32;
        let vamp: usize = g.lines.iter().map(|l| l.matches("tutor with Vampiric").count()).sum();
        let seal: usize = g.lines.iter().map(|l| l.matches("tutor with Imperial Seal").count()).sum();
        let loss = life_loss(fetches, vamp as i32, 0);
        let rog = bf0.iter().any(|x| x == "ROG");
        let ks = |v: &Vec<String>| -> Vec<usize> { v.iter().filter_map(|s| w.kind(s)).collect() };
        let first_played = played.iter().map(|x| x.0).min().unwrap_or(g.turn);
        let pact_bk = g.lines.iter().any(|l| l.contains("backup in hand:") && l.contains("Pact of Negation"));
        v.push(NecroGame { rog, loss, hand0: ks(&hand0), bf0: ks(&bf0), lib0: ks(&lib0), turn: g.turn, first_played, seal: seal as i32, pact_bk });
    }
    v
}

/// Life paid before the Necropotence draws: one per fetch land, 2 per Vampiric Tutor, Imperial Seal (the card says 2; the Python
/// counted 1 although its docstring said 2), and 3 for the cast itself.
pub fn life_loss(fetches: i32, vamp: i32, seal: i32) -> i32 { fetches + 2 * vamp + 2 * seal + 3 }

/// research/21_exploration: our counterspells by the optimiser's classes (src/bin/optimize.rs: strong = P_FOW | P_PACT | P_FIERCE |
/// P_SWAT | P_MISDIR | P_CMDR | P_FON | P_SHOAL, cheap = P_CTRU | P_BLAST; tools/kinds.js names the cards of each kind)
/// research/28_field: Flare of Duplication counts too (copying an opponent's counterspell; free by sacrificing Rograkh on our
/// turn, or hard cast with the big turn's mana, which is not checked here, as for Force of Negation). A list without it is
/// unchanged.
pub const PROT_STRONG: [&str; 8] = ["Force of Will", "Pact of Negation", "Fierce Guardianship", "Deflecting Swat", "Misdirection", "Force of Negation", "Disrupting Shoal", "Flare of Duplication"];
pub const PROT_CHEAP: [&str; 11] = ["Flusterstorm", "Swan Song", "An Offer You Can't Refuse", "Mystical Dispute", "Dispel", "Spell Pierce", "Miscast", "Pyroblast",
    "Red Elemental Blast", "Redirect Lightning", "Ricochet Trap"];
pub const DEFAULT_KEEP: &str = "enabler,mana,counter,piece,tutor,land";
/// The chance that a Pact of Negation held as backup for the Necropotence attempt was cast (an opponent had a counterspell
/// for it to answer); its {3}{U}{U} is then due in the upkeep of Final Fortune's extra turn. The opponents' model's own
/// guess for the same question about their Pact (research/10_opponents/scenarios.py, PACT_USED).
pub const PACT_CAST: f64 = 0.5;

impl Rules {
    fn cat(&self, c: Id) -> &'static str {
        let k = &self.k;
        if c == k.borne || c == k.fortune { "enabler" }
        else if c == k.breach || c == k.freeze { "piece" }
        else if self.hand_tutor.iter().any(|x| x.0 == c) || self.top_tutor.contains(&c) { "tutor" }
        else if self.net[c as usize].is_some() || [k.petal, k.chrome, k.diamond, k.amber, k.opal, k.led, k.rain, k.burnt].contains(&c) { "mana" }
        else if self.free_ctr.has(c) { "counter" }
        else if self.land.has(c) { "land" }
        else { "other" }
    }

    /// The extra turn of Final Fortune. Final Fortune ({R}{R}) and the tutor that found it (`extra`) are paid on the first turn,
    /// from the lands and permanents plus as few rituals as will do (the Python paid nothing, and let the extra turn use the
    /// same rituals again). Rituals still in hand are used in the extra turn, the ones spent are gone; every set of rituals
    /// that pays for the first turn is tried and the best extra turn counts.
    /// Mana Vault and Grim Monolith are treated like rituals: they do not untap in the extra turn's untap step, so each makes
    /// its mana in one of the two turns only. Sol Ring stays in play and untaps, so it counts in both.
    ///
    /// research/17_audit_fixes: Lotus Petal and Rain of Filth are one-shot too. A Petal that paid is gone; Rain of Filth that
    /// paid sacrificed as few lands as it needed, and those lands are gone in the extra turn (their mana and Rain's). Culling
    /// the Weak that paid sacrificed the creature. Everything in the extra turn is cast with Necropotence still in play (a
    /// discard is exiled).
    /// research/18_overnight: `debt` is mana already paid in the big turn's upkeep (a Pact of Negation that protected
    /// Necropotence on the turn it was cast asks {3}{U}{U} at the beginning of the NEXT upkeep, which is the big turn's, not
    /// the extra turn's). It comes out of the big turn's mana; the extra turn untaps as usual. The rituals that paid it are
    /// among the spent ones (every subset is tried).
    /// research/18_overnight: maximum hand size (Necropotence 7, Necrodominance 5)
    pub(crate) fn hand_max(&self) -> usize { if self.cfg.dominance { 5 } else { 7 } }
    /// research/18_overnight: the cards that enter Final Fortune's extra turn. The big turn's cards come at the beginning of
    /// its end step; Final Fortune is cast then, and the cleanup step discards down to the maximum hand size (the discards
    /// are exiled). The mana artifacts and Lion's Eye Diamond among the cards kept on the Necropotence turn (`early`) were
    /// put into play in the big turn's main phase and are not in hand. The hand kept: Underworld Breach, Brain Freeze, one
    /// finisher, Lion's Eye Diamond, then the rituals (most net mana first), tutors, one land, free counterspells; or with
    /// `tutors_first` the tutors before the rituals (the better of the two hands is played).
    pub(crate) fn cap_hand(&self, p2: &Set, early: &Set, tutors_first: bool) -> Set {
        let k = &self.k;
        let bf = [k.sol, k.vault, k.monolith, k.chrome, k.diamond, k.amber, k.opal, k.petal, k.led];
        let mut out = Set::new();
        let mut hand: Vec<Id> = vec![];
        for c in p2.iter() { if early.has(c) && bf.contains(&c) { out.add(c); } else { hand.push(c); } }
        let rank = |c: Id| -> (i32, i32) {
            if c == k.breach { (0, 0) } else if c == k.freeze { (1, 0) } else if c == k.betrayal { (2, 0) } else if c == k.grasp { (3, 0) }
            else if c == k.led { (4, 0) }
            else if self.hand_tutor.iter().any(|x| x.0 == c) || self.top_tutor.contains(&c) { (if tutors_first { 5 } else { 7 }, 0) }
            else if let Some((a, _)) = self.net[c as usize] { (6, -a) }
            else if [k.petal, k.chrome, k.diamond, k.amber, k.opal, k.rain, k.burnt].contains(&c) { (6, 0) }
            else if self.land.has(c) { (8, 0) }
            else if self.free_ctr.has(c) { (9, 0) }
            else { (10, 0) }
        };
        hand.sort_by_key(|&c| (rank(c), c));
        let mut n = 0; let mut land = false; let mut fin = false;
        for c in hand {
            if n >= self.hand_max() { break; }
            if c == k.betrayal || c == k.grasp { if fin { continue; } fin = true; }
            if self.land.has(c) { if land { continue; } land = true; }
            out.add(c); n += 1;
        }
        out
    }
    fn fortune_turn(&self, pool: &Set, rest: &Set, lands_out: i32, perm: i32, extra: i32, bodies: i32, debt: i32, early: &Set) -> f64 {
        let k = &self.k;
        let rit: Vec<Id> = pool.iter().filter(|&c| (self.net[c as usize].is_some() && c != k.sol) || c == k.petal || c == k.rain).collect();
        let mut best = 0.0f64;
        let none = Set::new();
        for mask in 0u32..(1u32 << rit.len()) {
            let mut first = *pool;           // the cards of the first turn: everything but the one-shot cards not spent
            let mut spent = Set::new();
            for (i, &c) in rit.iter().enumerate() { if mask >> i & 1 == 1 { spent.add(c); } else { first.del(c); } }
            // lands Rain of Filth sacrifices: the fewest that pay (it needs two to be worth casting)
            let mut sac = 0;
            if spent.has(k.rain) {
                match (2..=lands_out).find(|&n| self.mana_b(&first, false, n, false, perm, 0, bodies).0 - extra - debt >= 2) { Some(n) => sac = n, None => continue }
            } else if self.mana_b(&first, false, lands_out, false, perm, 0, bodies).0 - extra - debt < 2 { continue; }
            let mut p2 = *pool; let mut stage1 = *pool;
            p2.del(k.fortune);
            for &c in rit.iter() { if spent.has(c) { p2.del(c); stage1.del(c); } }
            let caps: Vec<Set> = if self.cfg.necro_cap { vec![self.cap_hand(&p2, early, false), self.cap_hand(&p2, early, true)] } else { vec![p2] };
            let bodies2 = if spent.has(k.culling) && bodies > 0 { bodies - 1 } else { bodies };
            for p3 in caps { let st = stage1.and(&p3);
                best = best.max(self.wins_x(&p3, &st, rest, true, lands_out - sac, 0, true, perm - sac, &none, 0, bodies2, true).0); }
        }
        best
    }

    /// One Necropotence game sample, from the drawn cards: returns the increments of the Python `tot` counter, in order
    /// (the sample itself, `n += 1`, is always counted by the caller).
    /// Order dependence of the Python resolved deterministically: the land kept first is the first land by name; among
    /// tutors of equal cost the first by name is the one used to find the enabler.
    pub fn necro_core(&self, keep: &[String], rog: bool, loss: i32, lib: &[Id], hand: &[Id], out: &[Id]) -> Vec<(&'static str, f64)> {
        self.necro_core_x(keep, rog, loss, lib, hand, out, false)
    }
    /// `necro_core` with `pact_bk` (Pact of Negation was backup for the attempt; see `fortune_turn`).
    /// research/17_audit_fixes: the creature to sacrifice is Rograkh, if he is in play (Culling the Weak, Diabolic Intent,
    /// Burnt Offering compete for him); discards are exiled (Lion's Eye Diamond); the burst lands' next-turn mana (PERM;
    /// Phyrexian Tower two with Rograkh to sacrifice).
    pub fn necro_core_x(&self, keep: &[String], rog: bool, loss: i32, lib: &[Id], hand: &[Id], out: &[Id], pact_bk: bool) -> Vec<(&'static str, f64)> {
        self.necro_core_c(keep, rog, loss, lib, hand, out, pact_bk).0
    }
    /// research/21_exploration: our protection on the big turn, in the optimiser's backup encoding: free counterspells (up to
    /// three; Pact of Negation not in Final Fortune's line), one-mana counterspells and red blasts (up to three), Mental
    /// Misstep (16), Daze (32), Defense Grid among the cards kept on the Necropotence turn (128: cast in the big turn's main
    /// phase). The cards are those of the line: the seven kept and the big turn's draws.
    pub fn prot_cell(&self, pool: &Set, early: &Set, fortune: bool) -> u8 {
        let has = |n: &str, s: &Set| self.id(n).map_or(false, |i| s.has(i));
        let strong = PROT_STRONG.iter().filter(|n| !(fortune && **n == "Pact of Negation")).filter(|n| has(n, pool)).count().min(3) as u8;
        let cheap = PROT_CHEAP.iter().filter(|n| has(n, pool)).count().min(3) as u8;
        strong | (cheap << 2) | if has("Mental Misstep", pool) { 16 } else { 0 } | if has("Daze", pool) { 32 } else { 0 } | if has("Defense Grid", early) { 128 } else { 0 }
    }
    /// `necro_core_x` with the protection cell of the line (`prot_cell`); 255 when there is no line (no enabler, no mana).
    pub fn necro_core_c(&self, keep: &[String], rog: bool, loss: i32, lib: &[Id], hand: &[Id], out: &[Id], pact_bk: bool) -> (Vec<(&'static str, f64)>, u8) {
        let k = &self.k;
        let bodies = rog as i32;
        let mut perm: i32 = out.iter().map(|&c| self.perm[c as usize].unwrap_or(if self.land.has(c) { 1 } else { 0 })).sum();
        if (out.contains(&k.drum) || out.contains(&k.mantle)) && rog { perm += 1; }
        if out.contains(&k.tower) && rog { perm += 1; }
        let ne = self.cfg.necro_early;   // research/20_adversarial: 8 in the research/18 model
        let lib_head: Vec<Id> = lib.iter().take(ne).copied().collect();
        let early_all = Set::from_ids(hand).or(&Set::from_ids(&lib_head));
        let first_land = early_all.iter().find(|&c| self.land.has(c));
        let mut order: Vec<&str> = keep.iter().map(|s| s.as_str()).collect(); order.push("other");
        let has_land_in_order = keep.iter().any(|s| s == "land");
        let rank = |c: Id| -> i32 {
            if Some(c) == first_land && has_land_in_order { -1 } else { let ct = self.cat(c); order.iter().position(|&o| o == ct).map_or(9, |i| i as i32) }
        };
        let mut v: Vec<Id> = early_all.iter().collect();
        v.sort_by_key(|&c| (rank(c), c));
        let v_all = v.clone();   // research/30: before the discard to hand size (a Griselbrand route keeps its own cards)
        let hand_max = self.hand_max();
        v.truncate(hand_max);
        let early = Set::from_ids(&v);
        let big = 0.max(40 - loss - ne as i32 - 1) as usize;
        let n = lib.len();
        let mut pool = early.or(&Set::from_ids(&lib[ne.min(n)..(ne + big).min(n)]));
        let rest = Set::from_ids(&lib[(ne + big).min(n)..]);
        let lib_main = Set::from_ids(&lib[ne.min(n)..]);   // the library in the big turn's main phase
        let perm_upkeep = perm;   // the big turn's upkeep: before its land drop
        if early.iter().any(|c| self.land.has(c)) { perm += 1; }
        let mut extra = 0;
        let mut en: Vec<Id> = [k.borne, k.fortune].into_iter().filter(|&e| pool.has(e)).collect();
        if en.is_empty() {
            let cost = |t: Id| -> i32 { self.hand_tutor.iter().find(|x| x.0 == t).map_or(1, |x| x.1) };
            let mut cands: Vec<Id> = self.hand_tutor.iter().map(|x| x.0).chain(self.top_tutor.iter().copied()).collect();
            cands.sort();
            let mut best: Option<Id> = None;
            for t in cands {
                if !early.has(t) || t == k.consult || t == k.pact { continue; }
                // Personal Tutor finds a sorcery; Borne Upon a Wind and Final Fortune are instants (data/cards.json)
                if t == k.personal { continue; }
                if t == k.intent && bodies == 0 { continue; }   // Diabolic Intent needs a creature to sacrifice
                if best.map_or(true, |b| cost(t) < cost(b)) { best = Some(t); }
            }
            if let Some(t) = best {
                en = vec![if rest.has(k.borne) { k.borne } else { k.fortune }];
                extra = cost(t);
                pool.del(t);
            }
        }
        // Rain of Filth: one black per land we control, not per permanent (the Python passed every permanent)
        let lands_out = out.iter().filter(|&&c| self.land.has(c)).count() as i32;
        let none = Set::new();
        // research/20_adversarial (--necro-main): the big turn's main phase, before any life is paid for its end step: the seven
        // cards kept, the land drop, the permanents, tutors from the library (a discard is exiled: Necropotence is in play)
        let main_win = |debt: i32| -> f64 {
            if !self.cfg.necro_main { return 0.0; }
            self.wins_x(&early, &early, &lib_main, true, lands_out, 0, true, perm_upkeep - debt, &none, 0, bodies, true).0
        };
        // research/30_engine_fixes (--necro-gris): Griselbrand in the big turn's main phase (see Config::necro_gris)
        let life0 = 40 - loss - ne as i32;
        let gris_win = |debt: i32| -> f64 {
            if !self.cfg.necro_gris || !rog_or_entomb(self, &early_all, rog) { return 0.0; }
            let mut best = 0.0f64;
            for (cards, cost, life, bodies_after) in self.gris_routes(&early_all, rog) {
                // the seven kept at the Necropotence turn's cleanup: the route's cards, then the best of the others
                let mut keep: Vec<Id> = cards.clone();
                for &c in &v_all { if keep.len() >= hand_max { break; } if !cards.contains(&c) { keep.push(c); } }
                let early = Set::from_ids(&keep);
                let m = self.mana_b(&early, true, lands_out, false, perm_upkeep - debt, 0, bodies).0;
                if m < cost { continue; }
                let acts = 5.min((life0 - life - 1).div_euclid(7));
                if acts < 1 { continue; }
                let mut stage1 = early; for &c in &cards { stage1.del(c); }
                let lm: Vec<Id> = lib[ne.min(n)..].to_vec();
                let drawn = Set::from_ids(&lm[..(7 * acts as usize).min(lm.len())]);
                let rest = Set::from_ids(&lm[(7 * acts as usize).min(lm.len())..]);
                let pool = stage1.or(&drawn);
                best = best.max(self.wins_x(&pool, &stage1, &rest, true, lands_out, 0, true, perm_upkeep - debt - cost, &none, 0, bodies_after, true).0);
                if best >= 1.0 { break; }
            }
            best
        };
        if en.is_empty() {
            if self.cfg.necro_gris {
                let wg = if pact_bk { (1.0 - PACT_CAST) * gris_win(0).max(main_win(0)) + PACT_CAST * gris_win(5).max(main_win(5)) } else { gris_win(0).max(main_win(0)) };
                if wg > 0.0 { return (vec![(KEY_WINS, wg), (KEY_NOENABLER, 1.0 - wg)], self.prot_cell(&lib_main.or(&early), &early, false)); }
            }
            if self.cfg.necro_main {
                let wm = if pact_bk { (1.0 - PACT_CAST) * main_win(0) + PACT_CAST * main_win(5) } else { main_win(0) };
                if wm > 0.0 { return (vec![(KEY_WINS, wm), (KEY_NOENABLER, 1.0 - wm)], self.prot_cell(&lib_main.or(&early), &early, false)); }
            }
            return (vec![(KEY_NOENABLER, 1.0)], 255);
        }
        // research/18_overnight: a Pact of Negation that protected Necropotence (cast, with chance PACT_CAST) asks {3}{U}{U} at
        // the beginning of our next upkeep, the big turn's (the line wins at that turn's end step or in Final Fortune's extra
        // turn), so it costs both lines five of the big turn's mana; with less than five in that upkeep (the lands in play and
        // the seven cards kept) the game is lost. Colours are not checked, as elsewhere in this model.
        // returns (no mana for the enabler, win chance, win chance holding a free counterspell)
        let eval = |debt: i32| -> (f64, f64, f64, bool) {
            if debt > 0 && self.mana_b(&early, false, lands_out, false, perm_upkeep, 0, bodies).0 < debt { return (0.0, 0.0, 0.0, false); }
            if self.mana_b(&pool, false, lands_out, false, perm, 0, bodies).0 - extra - debt < 2 { return (1.0, 0.0, 0.0, false); }
            let mut wb = 0.0f64;
            if en.contains(&k.borne) {
                let mut p2 = pool; p2.del(k.borne);
                wb = self.wins_x(&p2, &pool, &rest, false, lands_out, 0, true, perm - extra - 2 - debt, &none, 0, bodies, true).0;
            }
            let wf = if en.contains(&k.fortune) && wb < 1.0 { self.fortune_turn(&pool, &rest, lands_out, perm, extra, bodies, debt, &early) } else { 0.0 };
            let w = wb.max(wf).max(main_win(debt)).max(gris_win(debt));
            // a free counterspell held for the win; Pact of Negation is not free in Final Fortune's line (cast in the big
            // turn, its {3}{U}{U} is due in the extra turn's upkeep)
            let mut ctr = pool.and(&self.free_ctr);
            if wf > wb { ctr.del(k.pact_neg); }
            (0.0, w, if ctr.any() { w } else { 0.0 }, wf > wb)
        };
        let (nm, w, wc, fl) = if pact_bk {
            let (a0, w0, c0, f0) = eval(0); let (a1, w1, c1, _) = eval(5);
            ((1.0 - PACT_CAST) * a0 + PACT_CAST * a1, (1.0 - PACT_CAST) * w0 + PACT_CAST * w1, (1.0 - PACT_CAST) * c0 + PACT_CAST * c1, f0)
        } else { eval(0) };
        let cell = self.prot_cell(&pool, &early, fl);
        if nm >= 1.0 { return (vec![(KEY_NOMANA, 1.0)], 255); }
        let mut res = vec![];
        if nm > 0.0 { res.push((KEY_NOMANA, nm)); }
        res.push((KEY_WINS, w)); res.push((KEY_NOWIN, 1.0 - nm - w));
        if wc > 0.0 { res.push((KEY_CTR, wc)); }
        (res, cell)
    }
}

fn rog_or_entomb(r: &Rules, early: &Set, rog: bool) -> bool { rog || r.id("Entomb").is_some_and(|e| early.has(e)) }
impl Rules {
    /// research/30_engine_fixes: the Griselbrand routes among the cards `early` (polymorphs need Rograkh in play): (the cards
    /// spent, their mana, the life they cost (Reanimate: 8), our creatures afterwards)
    fn gris_routes(&self, early: &Set, rog: bool) -> Vec<(Vec<Id>, i32, i32, i32)> {
        let mut v = vec![];
        let bodies = rog as i32;
        if rog {
            for (n, cost) in [("Polymorph", 4), ("Transmogrify", 4), ("Reality Scramble", 4), ("Chaos Mutation", 5), ("Divergent Transformations", 4)] {
                if let Some(c) = self.id(n) { if early.has(c) { v.push((vec![c], cost, 0, bodies)); } }
            }
        }
        if let Some(e) = self.id("Entomb") {
            if early.has(e) {
                for (n, cost, life) in [("Reanimate", 1, 8), ("Animate Dead", 2, 0), ("Exhume", 2, 0), ("Shallow Grave", 2, 0), ("Goryo's Vengeance", 2, 0), ("Necromancy", 3, 0)] {
                    if let Some(c) = self.id(n) { if early.has(c) { v.push((vec![e, c], 1 + cost, life, bodies + 1)); } }
                }
            }
        }
        v
    }
}

/// research/21_exploration: `cyc[(turn, cell)]` the wins of the samples whose Necropotence was cast on that turn, by the
/// protection cell of the line (`prot_cell`); `cycn[turn]` the samples of that turn
pub struct NecroResult { pub n: u64, pub tot: Vec<(String, f64)>, pub games: usize, pub samples: usize, pub game_wins: Vec<f64>,
    pub cyc: std::collections::BTreeMap<(i32, u8), f64>, pub cycn: [f64; 5] }

pub fn necro(w: &World, samples: usize, seed: u64, keep: &[String]) -> NecroResult {
    let games = necro_games(w);
    let r = &w.rules;
    let per: Vec<(Vec<(&'static str, f64)>, Vec<u8>)> = games.par_iter().enumerate().map(|(gi, g)| {
        let mut acc = vec![]; let mut cells = vec![];
        for s in 0..samples {
            let mut rng = Rng::new(seed ^ 0x6E65_6372_6F, gi as u64, s as u64);
            let mut d = Draw::new(w, &mut rng);
            let mut lib = d.take(&g.lib0); let hand = d.take(&g.hand0); let out = d.take(&g.bf0);
            drop(d);
            rng.shuffle(&mut lib);
            // research/17_audit_fixes: the lands' life (as the Griselbrand model counts it) and Imperial Seal's, per sample
            let drawn: Vec<Id> = lib.iter().chain(hand.iter()).chain(out.iter()).copied().collect();
            let seal = imperial_seals(w, g.seal, &drawn, &mut rng);
            let lands: i32 = out.iter().filter(|&&c| r.land.has(c)).map(|&c| r.land_life(Some(c), c == r.k.tomb, g.turn, g.first_played)).sum();
            let loss = g.loss + 2 * seal + lands;
            let (res, cell) = r.necro_core_c(keep, g.rog, loss, &lib, &hand, &out, g.pact_bk);
            acc.extend(res);
            acc.push(("n", 1.0));
            cells.push(cell);
        }
        (acc, cells)
    }).collect();
    let mut tot: Vec<(String, f64)> = vec![]; let mut n = 0u64; let mut game_wins = vec![];
    let mut cyc = std::collections::BTreeMap::new(); let mut cycn = [0.0f64; 5];
    for (gi, (acc, cells)) in per.into_iter().enumerate() {
        let mut gw = 0.0;
        let turn = games[gi].turn.clamp(0, 4);
        let mut si = 0usize;
        for (k, v) in acc {
            if k == "n" { n += 1; cycn[turn as usize] += 1.0; si += 1; continue; }
            if k == KEY_WINS { gw += v; *cyc.entry((turn, cells[si])).or_insert(0.0) += v; }
            match tot.iter_mut().find(|x| x.0 == k) { Some(x) => x.1 += v, None => tot.push((k.to_string(), v)) }
        }
        game_wins.push(gw / samples.max(1) as f64);
    }
    // Counter.most_common order is not part of the file; keys stay in first-use order
    NecroResult { n, tot, games: games.len(), samples, game_wins, cyc, cycn }
}

impl NecroResult {
    pub fn to_json(&self) -> Value {
        let mut m = Map::new();
        m.insert("n".into(), json!(self.n));
        for (k, v) in &self.tot { m.insert(k.clone(), json!(v)); }
        let (mean, se) = {
            let k = self.game_wins.len() as f64;
            if k < 2.0 { (0.0, 0.0) } else {
                let mean = self.game_wins.iter().sum::<f64>() / k;
                let v = self.game_wins.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (k - 1.0);
                (mean, (v / k).sqrt())
            }
        };
        let mut c = Map::new();
        for t in 0..5usize {
            if self.cycn[t] == 0.0 { continue; }
            let mut cells = Map::new();
            for ((tt, cell), w) in &self.cyc { if *tt as usize == t { cells.insert(cell.to_string(), json!(w)); } }
            c.insert(t.to_string(), json!({"n": self.cycn[t], "wins": Value::Object(cells)}));
        }
        json!({"necro": Value::Object(m), "necro_games": self.games, "necro_samples": self.samples, "necro_win_mean": mean, "necro_win_se": se, "necro_cycle": Value::Object(c)})
    }
}

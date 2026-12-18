//! research/34_ad_nauseam (`convert --adn-life`): Ad Nauseam paid in life card by card.
//! The position of an Ad Nauseam attempt (the spell resolved, its five mana paid): reveal the top card of the (shuffled)
//! library, put it in hand, lose life equal to its mana value; repeat. Life starts at 40 minus what the turn and the turns
//! before cost (the Griselbrand model's `loss`: fetches, Vampiric Tutor 2, Imperial Seal 2, shock / pain lands, Ancient Tomb).
//! Stopping rule (a cautious player, the central case): stop as soon as the hand wins (`wins_xc`, the after model's check:
//! Breach + Lion's Eye Diamond + Brain Freeze with a finisher, or Grasp on an opponent's Oracle + Consultation / Pact, with
//! the mana left after Ad Nauseam and what the revealed cards make), or when life <= the highest mana value still in the
//! library + margin (the next card could take us that low; Griselbrand, 8, usually stays in the library), or when the
//! library is empty. No Griselbrand, no Necropotence, no Borne Upon a Wind / Final Fortune. Top-of-library tutors
//! (Vampiric, Imperial Seal, Mystical, ...) cast after Ad Nauseam put a card on top that cannot be drawn this turn: no use
//! (`tops` = 0). Opposing Orcish Bowmasters does not matter (no card is drawn).
use crate::rules::*;

/// what one Ad Nauseam sample did: the chance it wins this turn, whether the pieces were there, cards revealed, life left,
/// why it stopped (0 won, 1 life, 2 library empty)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AdnOut { pub win: f64, pub pieces: bool, pub cards: i32, pub life: i32, pub stop: u8,
    /// the chance by `wins_xc` alone (without the Lion's Eye Diamond escape loop below)
    pub plain: f64 }

/// mana value of every card id of `rules` (data/cards.json, or $ROGSIM_CARDS; unknown names 0)
pub fn mana_values(rules: &Rules) -> Vec<i32> {
    let path = std::env::var("ROGSIM_CARDS").ok().unwrap_or_else(|| if std::path::Path::new("data/cards.json").exists() { "data/cards.json".into() } else { "../data/cards.json".into() });
    let raw = std::fs::read(&path).unwrap_or_else(|e| panic!("--adn-life needs the card data: {}: {}", path, e));
    let db: serde_json::Value = serde_json::from_slice(&raw).unwrap_or_else(|e| panic!("{}: {}", path, e));
    rules.names.iter().map(|n| db.get(n).and_then(|c| c["cmc"].as_f64()).map_or(0, |x| x as i32)).collect()
}

impl Rules {
    /// one Ad Nauseam sample: `lib` the shuffled library (top first), `hand_in` the hand after Ad Nauseam is cast, `out` the
    /// battlefield cards, `rog` Rograkh in play (the one body to sacrifice), `mv` mana values by id
    pub fn adn_core(&self, mv: &[i32], p: &PositionCore, rog: bool, lib: &[Id], hand_in: &[Id], out: &[Option<Id>], oracle: bool) -> AdnOut {
        let k = &self.k;
        // life already paid: as sample_core counts it
        let mut loss = 8 * p.reanimate as i32 + 2 * p.vamp + 2 * p.seal + p.fetches;
        let mut lands_out = 0;
        for (i, n) in out.iter().enumerate() {
            if !p.bf_land[i] { continue; }
            lands_out += 1;
            loss += self.land_life(*n, p.bf_tomb[i], p.turn, p.first_played);
        }
        let bodies = rog as i32;
        let art_bf = out.iter().filter(|n| n.map_or(false, |n| self.arts.has(n) && n != k.opal)).count() as i32;
        let mut pool = Set::from_ids(hand_in);
        if p.wishclaw { pool.add(k.wishstar); }
        let mut life = 40 - loss;
        let (mut best, mut pieces, mut plain) = (0.0f64, false, 0.0f64);
        let mut i = 0usize;
        let stop;
        loop {
            let rest = Set::from_ids(&lib[i..]);
            let (w, pc) = self.wins_xc(&pool, &pool, &rest, p.land_drop, lands_out, 0, oracle, p.left, &Set::new(), art_bf, bodies, false, p.chain);
            plain = plain.max(w);
            let wl = if w < 1.0 && pool.has(k.led) {
                let a0 = self.mana_c(&pool, p.land_drop, lands_out, false, p.left, art_bf, bodies, p.chain).0;
                self.led_loop(&pool, &rest, a0, bodies)
            } else { 0.0 };
            best = best.max(w).max(wl); pieces = pieces || pc;
            if best >= 1.0 { stop = 0; break; }
            if i >= lib.len() { stop = 2; break; }
            let top = lib[i..].iter().map(|&c| mv[c as usize]).max().unwrap_or(0);
            if life <= top + self.cfg.adn_margin { stop = 1; break; }
            life -= mv[lib[i] as usize];
            pool.add(lib[i]);
            i += 1;
        }
        AdnOut { win: best, pieces, cards: i as i32, life, stop, plain }
    }

    /// The owner's rule of thumb ("if the hand can cast Breach, Lion's Eye Diamond is there too, and we have any other tutor,
    /// we just win"): Underworld Breach cast with the mana before the Diamond (`a0`), then the Diamond cracked (3) and escaped
    /// again for three other graveyard cards each time (3 more): Ad Nauseam's hand, discarded by the Diamond, is the fuel.
    /// Brain Freeze by any way to hand (a tutor discarded with the hand is escaped: its cost, three cards of fuel), a finisher
    /// (Mnemonic Betrayal or Praetor's Grasp) in hand or library. `wins_xc` counts one crack only (a1 = a0 + 3), which is
    /// right without Breach in play and too strict with it. Returns the best chance (Demonic Consultation < 1).
    pub fn led_loop(&self, pool: &Set, rest: &Set, a0: i32, bodies: i32) -> f64 {
        let k = &self.k;
        if !pool.has(k.led) { return 0.0; }
        if !(pool.has(k.betrayal) || pool.has(k.grasp) || rest.has(k.betrayal) || rest.has(k.grasp)) { return 0.0; }
        let fuel = pool.len() as i32 - 2;   // the cards the Diamond discards (Breach and the Diamond are not fuel)
        let mut best = 0.0f64;
        for wb in self.ways(k.breach, pool, rest, 0, pool, &Used::none(), false, &Set::new()) {
            if wb.cost > a0 { continue; }
            for wf in self.ways(k.freeze, pool, rest, 0, pool, &wb.used, true, &Set::new()) {
                if bodies <= 0 && (wb.used.has(k.intent) || wf.used.has(k.intent)) { continue; }
                if self.cfg.grasp == 1 && (wb.used.has(k.grasp) || wf.used.has(k.grasp)) && !(pool.has(k.betrayal) || rest.has(k.betrayal)) { continue; }
                // the tutor's escape takes three cards; every three more give one more crack
                let mana = a0 - wb.cost + 3 * (1 + (fuel - 3).max(0) / 3);
                if wf.cost <= mana { best = best.max(wb.chance * wf.chance); }
            }
        }
        best
    }
}

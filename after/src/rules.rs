//! The rules of convert_review.py as pure functions: `mana`, `ways`, `wins`, `sample_core`.
//! No file access, no randomness: the library order, hand and battlefield are arguments.
//! Cards are small integer ids (ids are assigned in name order, so id order = name order); sets are 256-bit bitsets
//! (Python sets of card names; duplicates collapse exactly as they do there).
use std::collections::HashMap;

pub const W: usize = 4;
pub type Id = u16;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Set(pub [u64; W]);
impl Set {
    pub fn new() -> Set { Set([0; W]) }
    #[inline] pub fn has(&self, i: Id) -> bool { (self.0[(i >> 6) as usize] >> (i & 63)) & 1 == 1 }
    #[inline] pub fn add(&mut self, i: Id) { self.0[(i >> 6) as usize] |= 1u64 << (i & 63); }
    #[inline] pub fn del(&mut self, i: Id) { self.0[(i >> 6) as usize] &= !(1u64 << (i & 63)); }
    pub fn or(&self, o: &Set) -> Set { let mut r = *self; for k in 0..W { r.0[k] |= o.0[k]; } r }
    pub fn and(&self, o: &Set) -> Set { let mut r = *self; for k in 0..W { r.0[k] &= o.0[k]; } r }
    pub fn any(&self) -> bool { self.0.iter().any(|&x| x != 0) }
    pub fn len(&self) -> usize { self.0.iter().map(|x| x.count_ones() as usize).sum() }
    pub fn iter(&self) -> impl Iterator<Item = Id> + '_ {
        (0..(W * 64) as u16).filter(move |&i| self.has(i))
    }
    pub fn from_ids(ids: &[Id]) -> Set { let mut s = Set::new(); for &i in ids { s.add(i); } s }
}

/// cards used by a way (a Python tuple of at most two names)
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Used { pub n: u8, pub a: [Id; 2] }
impl Used {
    pub fn none() -> Used { Used::default() }
    pub fn one(a: Id) -> Used { Used { n: 1, a: [a, 0] } }
    pub fn two(a: Id, b: Id) -> Used { Used { n: 2, a: [a, b] } }
    pub fn has(&self, i: Id) -> bool { (0..self.n as usize).any(|k| self.a[k] == i) }
    pub fn ids(&self) -> &[Id] { &self.a[..self.n as usize] }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Way { pub cost: i32, pub used: Used, pub tops: i32, pub chance: f64 }

#[derive(Clone, Debug)]
pub struct Config {
    pub extra: Vec<String>,   // EXTRA
    pub strict: bool,         // STRICT
    pub no_intent: bool,      // NO_INTENT
    pub opal: bool,           // OPAL
    pub grasp: u8,            // GRASP 0/1/2
    pub loop_test: bool,      // LOOP
    /// research/18_overnight: the Necropotence model keeps the cleanup step's hand size for the hand that enters Final
    /// Fortune's extra turn (on by default; off gives the research/17 numbers)
    pub necro_cap: bool,
    /// research/18_overnight: the Necropotence card is Necrodominance (maximum hand size five; every card that would go to
    /// our graveyard is exiled, so Underworld Breach has nothing to escape)
    pub dominance: bool,
    /// research/20_adversarial: cards taken at the Necropotence turn's end step (the cleanup keeps seven of them and the hand);
    /// 8 is the research/17-18 model
    pub necro_early: usize,
    /// research/20_adversarial: the big turn may also win in its main phase from the seven cards kept (no Borne Upon a Wind
    /// or Final Fortune needed); off is the research/18 model
    pub necro_main: bool,
    /// research/21_exploration (--goryo-exile): a Griselbrand returned by Goryo's Vengeance is exiled at the end step, so a
    /// position that does not win on the spot is valued as short (the cards drawn stay), not stuck. Off: research/20.
    pub goryo_exile: bool,
    /// research/21_exploration (--adn-fix): Ad Nauseam is a winning spell in the engine and the conversion valued it as a
    /// Griselbrand in play. With the switch: it costs five (not the default four), and a position that does not win on the
    /// spot is valued as short, not stuck (no Griselbrand stays to draw again next turn). Off: research/20.
    pub adn_fix: bool,
    /// research/30_engine_fixes (`convert --gris2`): also tally every position with Griselbrand held to two activations
    /// ("gris2": an opposing Orcish Bowmasters, owner's ruling)
    pub gris2: bool,
    /// research/30_engine_fixes (`convert --adn-own`): Ad Nauseam positions are tallied apart ("adn") and left out of "gris"
    pub adn_own: bool,
    /// research/30_engine_fixes (`convert --necro-gris`, audit item 8): the Necropotence model also wins through Griselbrand
    /// in the big turn's main phase: Rograkh in play and a polymorph, or Entomb and a reanimation spell, among the seven cards
    /// kept, paid with the turn's mana; Griselbrand then draws with the life left (7 a card set, at most five) and the line
    /// goes on as the Griselbrand model's (`wins_x`, discards exiled: Necropotence is in play)
    pub necro_gris: bool,
    /// research/34_ad_nauseam (`convert --adn-life`, with --adn-own): an Ad Nauseam position reveals one card at a time, paying
    /// its mana value in life (after the life already paid), and stops when the hand wins or life <= the highest mana value
    /// left in the library + `adn_margin` (src/adn.rs). Off: the 7-cards-for-7-life model of before.
    pub adn_life: bool,
    pub adn_margin: i32,
    /// research/34_ad_nauseam (`convert --led-loop`): in the Breach line of `wins_xc`, Lion's Eye Diamond is cracked and
    /// escaped again with Breach in play (three other graveyard cards each time, 3 mana each), so the Diamond pays for more
    /// than one crack while there is graveyard fuel to spare; `led_fuel` cards (the engine's `breach_fuel`, 3) stay for
    /// the Brain Freeze loop. Off: one crack, as before.
    pub led_loop: bool,
    /// research/44_loss_audit: Lion's Eye Diamond may pay for Underworld Breach (cracked while Breach is cast)
    pub led_breach: bool,
    /// research/44_loss_audit: a tutor that found Breach is escaped for Brain Freeze
    pub breach_escape: bool,
    pub led_fuel: i32,
    /// research/43_consult (`convert --consult-cost N`): Demonic Consultation as a tutor in `wins_xc` costs N (1, its real
    /// cost); 2 models a plain two-mana instant tutor in its place.
    pub consult_cost: i32,
    /// research/43_consult (`convert --consult-no-oracle`): Consultation cannot finish the Grasp + opponent's Oracle line
    /// (only Tainted Pact can), as a plain tutor in its place could not.
    pub consult_no_oracle: bool,
    /// research/43_consult (`convert --more-tutors`): Gamble ({R}, to hand) and Lim-Dûl's Vault ({U}{B}, any card to the
    /// top) count as tutors in `wins_xc`; off, both were blanks there (as before)
    pub more_tutors: bool,
}
impl Config {
    /// the switches of run_all.sh / conv.py: EXTRA="Burnt Offering;Sacrifice" STRICT=1 NO_INTENT=1 OPAL=1, Grasp rule on
    pub fn review() -> Config {
        Config { extra: vec!["Burnt Offering".into(), "Sacrifice".into()], strict: true, no_intent: true, opal: true, grasp: 1, loop_test: false, necro_cap: true, dominance: false, necro_early: 8, necro_main: false, goryo_exile: false, adn_fix: false, gris2: false, adn_own: false, necro_gris: false, adn_life: false, adn_margin: 1, led_loop: false, led_breach: false, breach_escape: false, led_fuel: 3, consult_cost: 1, consult_no_oracle: false, more_tutors: false }
    }
    /// the switches necro_model.py runs with (EXTRA empty, OPAL on); the others as given
    pub fn for_necro(&self) -> Config { Config { extra: vec![], opal: true, ..self.clone() } }
}

/// ids of the cards the rules name
pub struct K {
    pub sol: Id, pub vault: Id, pub monolith: Id, pub chrome: Id, pub diamond: Id, pub amber: Id, pub drum: Id, pub mantle: Id, pub grid: Id,
    pub wishclaw: Id, pub wishstar: Id, pub led: Id, pub petal: Id, pub powder: Id, pub opal: Id,
    pub dtutor: Id, pub intent: Id, pub pact: Id, pub consult: Id, pub beseech: Id,
    pub vamp: Id, pub seal: Id, pub scheming: Id, pub mystical: Id, pub personal: Id, pub ldv: Id, pub gamble: Id,
    pub breach: Id, pub freeze: Id, pub grasp: Id, pub betrayal: Id, pub entomb: Id,
    pub culling: Id, pub cabal: Id, pub rain: Id, pub burnt: Id, pub sacrifice: Id, pub energy_tap: Id,
    pub tomb: Id, pub city_t: Id, pub vein: Id, pub borne: Id, pub fortune: Id,
    pub tower: Id, pub pact_neg: Id,
}

pub const NET: [(&str, i32, i32); 11] = [("Sol Ring", 1, 2), ("Mana Vault", 1, 3), ("Grim Monolith", 2, 3), ("Dark Ritual", 1, 3), ("Cabal Ritual", 2, 3),
    ("Culling the Weak", 1, 4), ("Rite of Flame", 1, 2), ("Pyretic Ritual", 2, 3), ("Desperate Ritual", 2, 3), ("Seething Song", 3, 5), ("Jeska's Will", 3, 5)];
pub const HAND_TUTOR: [(&str, i32); 7] = [("Demonic Tutor", 2), ("Diabolic Intent", 2), ("Wishclaw Talisman", 3), ("Tainted Pact", 2), ("Demonic Consultation", 1), ("Beseech the Mirror", 4), ("Gamble", 1)];
pub const TOP_TUTOR: [&str; 6] = ["Vampiric Tutor", "Imperial Seal", "Scheming Symmetry", "Mystical Tutor", "Personal Tutor", "Lim-Dûl's Vault"];
pub const ARTS: [&str; 14] = ["Sol Ring", "Mana Vault", "Grim Monolith", "Chrome Mox", "Mox Diamond", "Mox Amber", "Springleaf Drum", "Paradise Mantle", "Defense Grid",
    "Wishclaw Talisman", "Lion's Eye Diamond", "Lotus Petal", "Serum Powder", "Mox Opal"];
pub const PAIN: [(&str, i32); 7] = [("City of Brass", 1), ("Mana Confluence", 1), ("Tarnished Citadel", 3), ("Starting Town", 1), ("Sulfurous Springs", 1), ("Underground River", 1),
    ("Shivan Reef", 1)];
pub const SHOCK: [&str; 3] = ["Blood Crypt", "Watery Grave", "Steam Vents"];
/// lands that enter tapped (data/cards.json): played this turn, they give nothing this turn
pub const ENTERS_TAPPED: [&str; 4] = ["Peat Bog", "Ebon Stronghold", "Sandstone Needle", "Dwarven Ruins"];
pub const FREE_CTR: [&str; 5] = ["Force of Will", "Pact of Negation", "Fierce Guardianship", "Deflecting Swat", "Misdirection"];
/// mana in the next turn (the Necropotence model). The burst lands: Peat Bog and Sandstone Needle {B}{B} / {R}{R} for a
/// depletion counter, Ebon Stronghold, Dwarven Ruins and Crystal Vein two when sacrificed; Phyrexian Tower two when a
/// creature is sacrificed (one without; see `necro_core`)
pub const PERM: [(&str, i32); 12] = [("Sol Ring", 2), ("Chrome Mox", 1), ("Mox Diamond", 1), ("Mox Amber", 1), ("Mox Opal", 1), ("Ancient Tomb", 2), ("City of Traitors", 2),
    ("Peat Bog", 2), ("Sandstone Needle", 2), ("Ebon Stronghold", 2), ("Dwarven Ruins", 2), ("Crystal Vein", 2)];
const OTHER: [&str; 17] = ["Phyrexian Tower", "Pact of Negation", "Lotus Petal", "Underworld Breach", "Brain Freeze", "Praetor's Grasp", "Mnemonic Betrayal", "Entomb", "Burnt Offering", "Sacrifice", "Energy Tap", "Rain of Filth",
    "Ancient Tomb", "City of Traitors", "Crystal Vein", "Borne Upon a Wind", "Final Fortune"];

pub struct Rules {
    pub cfg: Config,
    pub names: Vec<String>,
    pub index: HashMap<String, Id>,
    pub k: K,
    pub land: Set,                       // LAND_NAMES
    pub fetch_names: Vec<String>,        // FETCH_NAMES (matched by substring)
    pub shock: Set,
    pub arts: Set,
    pub net: Vec<Option<(i32, i32)>>,
    pub pain: Vec<i32>,
    pub hand_tutor: Vec<(Id, i32)>,      // dict order of HAND_TUTOR
    pub top_tutor: Vec<Id>,
    pub extra: Vec<Id>,
    pub free_ctr: Set,
    pub perm: Vec<Option<i32>>,
    pub enters_tapped: Set,
    /// research/32_chain_of_vapor: Chain of Vapor, when the trace's lists have it (None: every result is the one of before)
    pub chain: Option<Id>,
}

impl Rules {
    /// `names`: every card name that can appear (the trace's kind lists); `lands`: LAND_NAMES; `fetch`: FETCH_NAMES.
    pub fn new(cfg: Config, names: &[String], lands: &[String], fetch: &[String]) -> Rules {
        let mut all: Vec<String> = names.iter().cloned().collect();
        let mut add = |s: &str| all.push(s.to_string());
        for (n, _, _) in NET { add(n); }
        for (n, _) in HAND_TUTOR { add(n); }
        for n in TOP_TUTOR { add(n); }
        for n in ARTS { add(n); }
        for (n, _) in PAIN { add(n); }
        for n in SHOCK { add(n); }
        for n in FREE_CTR { add(n); }
        for (n, _) in PERM { add(n); }
        for n in OTHER { add(n); }
        for n in ENTERS_TAPPED { add(n); }
        add("Wishclaw*");
        for e in &cfg.extra { add(e); }
        for l in lands { add(l); }
        all.sort(); all.dedup();
        assert!(all.len() <= W * 64, "more than {} distinct card names", W * 64);
        let index: HashMap<String, Id> = all.iter().enumerate().map(|(i, n)| (n.clone(), i as Id)).collect();
        let id = |s: &str| *index.get(s).unwrap_or_else(|| panic!("card {} missing", s));
        let k = K {
            sol: id("Sol Ring"), vault: id("Mana Vault"), monolith: id("Grim Monolith"), chrome: id("Chrome Mox"), diamond: id("Mox Diamond"), amber: id("Mox Amber"),
            drum: id("Springleaf Drum"), mantle: id("Paradise Mantle"), grid: id("Defense Grid"), wishclaw: id("Wishclaw Talisman"), wishstar: id("Wishclaw*"),
            led: id("Lion's Eye Diamond"), petal: id("Lotus Petal"), powder: id("Serum Powder"), opal: id("Mox Opal"),
            dtutor: id("Demonic Tutor"), intent: id("Diabolic Intent"), pact: id("Tainted Pact"), consult: id("Demonic Consultation"), beseech: id("Beseech the Mirror"),
            vamp: id("Vampiric Tutor"), seal: id("Imperial Seal"), scheming: id("Scheming Symmetry"), mystical: id("Mystical Tutor"), personal: id("Personal Tutor"), ldv: id("Lim-Dûl's Vault"), gamble: id("Gamble"),
            breach: id("Underworld Breach"), freeze: id("Brain Freeze"), grasp: id("Praetor's Grasp"), betrayal: id("Mnemonic Betrayal"), entomb: id("Entomb"),
            culling: id("Culling the Weak"), cabal: id("Cabal Ritual"), rain: id("Rain of Filth"), burnt: id("Burnt Offering"), sacrifice: id("Sacrifice"), energy_tap: id("Energy Tap"),
            tomb: id("Ancient Tomb"), city_t: id("City of Traitors"), vein: id("Crystal Vein"), borne: id("Borne Upon a Wind"), fortune: id("Final Fortune"),
            tower: id("Phyrexian Tower"), pact_neg: id("Pact of Negation"),
        };
        let n = all.len();
        let mut net = vec![None; n]; for (s, a, b) in NET { net[id(s) as usize] = Some((a, b)); }
        let mut pain = vec![0; n]; for (s, a) in PAIN { pain[id(s) as usize] = a; }
        let mut perm = vec![None; n]; for (s, a) in PERM { perm[id(s) as usize] = Some(a); }
        let mut land = Set::new(); for l in lands { land.add(id(l)); }
        let mut shock = Set::new(); for s in SHOCK { shock.add(id(s)); }
        let mut arts = Set::new(); for s in ARTS { arts.add(id(s)); }
        let mut free_ctr = Set::new(); for s in FREE_CTR { free_ctr.add(id(s)); }
        let mut enters_tapped = Set::new(); for s in ENTERS_TAPPED { enters_tapped.add(id(s)); }
        let extra: Vec<Id> = cfg.extra.iter().map(|e| id(e)).collect();
        let hand_tutor = HAND_TUTOR.iter().map(|(s, c)| (id(s), *c)).collect();
        let top_tutor = TOP_TUTOR.iter().map(|s| id(s)).collect();
        let chain = index.get("Chain of Vapor").copied();
        Rules { cfg, index: index.clone(), names: all, k, land, fetch_names: fetch.to_vec(), shock, arts, net, pain, hand_tutor, top_tutor, extra, free_ctr, perm, enters_tapped, chain }
    }
    pub fn id(&self, s: &str) -> Option<Id> { self.index.get(s).copied() }
    pub fn name(&self, i: Id) -> &str { &self.names[i as usize] }

    /// COST of a piece (only the five pieces ever ask)
    fn cost(&self, piece: Id) -> i32 {
        let k = &self.k;
        if piece == k.breach || piece == k.freeze || piece == k.pact { 2 }
        else if piece == k.grasp { 5 }
        else if piece == k.consult { 1 }
        else { panic!("COST of {}", self.name(piece)) }
    }

    /// (mana without Lion's Eye Diamond, with it, free sources). `art_bf` = artifacts on the battlefield (Python's ART_BF[0]).
    pub fn mana(&self, pool: &Set, land_drop: bool, lands_out: i32, led: bool, start: i32, art_bf: i32) -> (i32, i32, i32) {
        self.mana_b(pool, land_drop, lands_out, led, start, art_bf, BODIES_ANY)
    }
    /// `mana` with `bodies` creatures to sacrifice (research/17_audit_fixes): Culling the Weak and Burnt Offering / Sacrifice
    /// need one; with none they make nothing. A land that enters tapped (Peat Bog, Ebon Stronghold, Sandstone Needle,
    /// Dwarven Ruins) gives nothing in the turn it is played.
    pub fn mana_b(&self, pool: &Set, land_drop: bool, lands_out: i32, led: bool, start: i32, art_bf: i32, bodies: i32) -> (i32, i32, i32) {
        self.mana_c(pool, land_drop, lands_out, led, start, art_bf, bodies, (0, 0))
    }
    /// `mana_b` with research/32_chain_of_vapor's Chain of Vapor: `chain` = (cost, mana) of casting it on the tapped rocks the
    /// position has on the battlefield (Chain's {U} and the rocks' recast, their mana; `PositionCore::chain`), used like a ritual
    /// when Chain of Vapor is among the cards. (0, 0): no worthwhile target.
    pub fn mana_c(&self, pool: &Set, land_drop: bool, lands_out: i32, led: bool, start: i32, art_bf: i32, bodies: i32, chain: (i32, i32)) -> (i32, i32, i32) {
        let k = &self.k;
        let lands = pool.and(&self.land);
        let mut spare = lands.len() as i32;
        let mut free = pool.has(k.petal) as i32 + pool.has(k.chrome) as i32 + pool.has(k.amber) as i32;
        if land_drop && spare > 0 {
            free += if lands.has(k.tomb) || lands.has(k.city_t) || lands.has(k.vein) { 2 }
                else if lands.iter().any(|c| !self.enters_tapped.has(c)) { 1 } else { 0 };
            spare -= 1;
        }
        if pool.has(k.diamond) && spare > 0 { free += 1; }
        if self.cfg.opal && pool.has(k.opal) {
            let c = [k.petal, k.chrome, k.amber, k.diamond, k.led, k.mantle, k.wishclaw].iter().filter(|&&c| pool.has(c)).count() as i32;
            if art_bf + c >= 2 { free += 1; }
        }
        let mut m = free + start;
        let mut todo: Vec<(Id, i32, i32)> = Vec::with_capacity(12);
        for c in pool.iter() { if let Some((a, b)) = self.net[c as usize] { todo.push((c, a, b)); } }
        fn put(todo: &mut Vec<(Id, i32, i32)>, c: Id, a: i32, b: i32) {
            if let Some(e) = todo.iter_mut().find(|e| e.0 == c) { e.1 = a; e.2 = b; } else { todo.push((c, a, b)); }
        }
        fn pop(todo: &mut Vec<(Id, i32, i32)>, c: Id) { todo.retain(|e| e.0 != c); }
        for &c in &self.extra {
            if pool.has(c) {
                if self.cfg.strict && !(free >= 2 || [k.led, k.dtutor, k.wishclaw, k.wishstar, k.beseech].iter().any(|&x| pool.has(x))) { continue; }
                put(&mut todo, c, 1, 8);
                if c != k.energy_tap { pop(&mut todo, k.culling); }
            }
        }
        if todo.iter().any(|e| e.0 == k.burnt) { pop(&mut todo, k.sacrifice); }
        if bodies <= 0 { pop(&mut todo, k.culling); for &c in &self.extra { pop(&mut todo, c); } }
        if todo.iter().any(|e| e.0 == k.cabal) && todo.len() >= 5 { put(&mut todo, k.cabal, 2, 5); }
        if pool.has(k.rain) && lands_out >= 2 { put(&mut todo, k.rain, 1, lands_out); }
        if let Some(c) = self.chain { if pool.has(c) && chain.1 > chain.0 { put(&mut todo, c, chain.0, chain.1); } }
        loop {
            match todo.iter().position(|e| e.1 <= m) {
                None => break,
                Some(i) => { m += todo[i].2 - todo[i].1; todo.remove(i); }
            }
        }
        (m, m + if led { 3 } else { 0 }, free + start)
    }

    /// every way to have `piece` castable: (cost, cards used, top tutors used, chance), in the order of the Python list
    pub fn ways(&self, piece: Id, pool: &Set, lib: &Set, tops: i32, stage1: &Set, used: &Used, breach_out: bool, gy: &Set) -> Vec<Way> {
        let k = &self.k;
        let mut out: Vec<Way> = Vec::new();
        let cp = self.cost(piece);
        if pool.has(piece) && !used.has(piece) { out.push(Way { cost: cp, used: Used::one(piece), tops: 0, chance: 1.0 }); }
        if breach_out && gy.has(piece) { out.push(Way { cost: cp, used: Used::none(), tops: 0, chance: 1.0 }); }
        if self.cfg.grasp > 0 && (piece == k.breach || piece == k.freeze) && pool.has(k.grasp) && !used.has(k.grasp) {
            out.push(Way { cost: 3 + cp, used: Used::one(k.grasp), tops: 0, chance: 1.0 });
        }
        if pool.has(k.wishstar) && !used.has(k.wishstar) && lib.has(piece) { out.push(Way { cost: 1 + cp, used: Used::one(k.wishstar), tops: 0, chance: 1.0 }); }
        if !lib.has(piece) { return out; }
        for &(t, c) in &self.hand_tutor {
            if !pool.has(t) || used.has(t) || t == piece { continue; }
            if self.cfg.no_intent && t == k.intent && self.extra.iter().any(|&x| pool.has(x)) { continue; }
            if t == k.gamble && !self.cfg.more_tutors { continue; }
            if t == k.beseech { out.push(Way { cost: 4 + if piece == k.grasp { 2 } else { 0 }, used: Used::one(t), tops: 0, chance: 1.0 }); }
            else if t == k.consult {
                let n = lib.len().max(6) as f64;
                out.push(Way { cost: self.cfg.consult_cost + cp, used: Used::one(t), tops: 0, chance: (1.0 - 6.0 / n).max(0.0) });
            } else { out.push(Way { cost: c + cp, used: Used::one(t), tops: 0, chance: 1.0 }); }
        }
        if tops != 0 {
            for &t in &self.top_tutor {
                if !stage1.has(t) || used.has(t) { continue; }
                if t == k.ldv && !self.cfg.more_tutors { continue; }
                let tc = if t == k.ldv { 2 } else { 1 };
                let by_mystical = piece == k.freeze || piece == k.grasp || piece == k.consult || piece == k.pact;
                let direct = t == k.vamp || t == k.seal || t == k.scheming || t == k.ldv || (t == k.mystical && by_mystical) || (t == k.personal && piece == k.grasp);
                if direct { out.push(Way { cost: tc + cp, used: Used::one(t), tops: 1, chance: 1.0 }); }
                else if lib.has(k.dtutor) && !used.has(k.dtutor) { out.push(Way { cost: tc + 2 + cp, used: Used::two(t, k.dtutor), tops: 1, chance: 1.0 }); }
            }
        }
        if breach_out && piece == k.freeze {
            if pool.has(k.entomb) { out.push(Way { cost: 3, used: Used::one(k.entomb), tops: 0, chance: 1.0 }); }
            if used.has(k.dtutor) { out.push(Way { cost: 4, used: Used::none(), tops: 0, chance: 1.0 }); }
            // research/44_loss_audit (--breach-escape): any tutor that found Breach is escaped for Brain Freeze (Diabolic Intent
            // not: its creature is gone; Wishclaw Talisman not: an opponent has it)
            if self.cfg.breach_escape && lib.has(piece) {
                for &t in used.ids() {
                    if t == k.dtutor || t == k.intent || t == k.wishclaw { continue; }
                    let Some(&(_, c)) = self.hand_tutor.iter().find(|x| x.0 == t) else { continue };
                    if t == k.beseech { out.push(Way { cost: 4, used: Used::none(), tops: 0, chance: 1.0 }); }
                    else if t == k.consult { let n = lib.len().max(6) as f64; out.push(Way { cost: self.cfg.consult_cost + cp, used: Used::none(), tops: 0, chance: (1.0 - 6.0 / n).max(0.0) }); }
                    else { out.push(Way { cost: c + cp, used: Used::none(), tops: 0, chance: 1.0 }); }
                }
            }
        }
        out
    }

    /// (chance the cards in `pool` win this turn, whether the pieces are there at all), with no limit on sacrifices and no
    /// exile of discards (the loop cost and the tapped land drop are as in `wins_x`).
    pub fn wins(&self, pool: &Set, stage1: &Set, lib: &Set, land_drop: bool, lands_out: i32, tops: i32, oracle: bool, start: i32, gy: &Set, art_bf: i32) -> (f64, bool) {
        self.wins_x(pool, stage1, lib, land_drop, lands_out, tops, oracle, start, gy, art_bf, BODIES_ANY, false)
    }
    /// `wins` with the research/17_audit_fixes rules:
    /// - `bodies`: creatures that can be sacrificed (Griselbrand after a polymorph: 1; after a Reanimate Rograkh too: 2; in the
    ///   Necropotence model Rograkh if he is in play). Culling the Weak, Burnt Offering / Sacrifice and Diabolic Intent each
    ///   need one, so a way through Diabolic Intent with one body pays without Culling's and Burnt Offering's mana.
    /// - `exile` (Necropotence in play: a discarded card is exiled): Lion's Eye Diamond's discard exiles the hand, so Breach,
    ///   Brain Freeze (cast from hand with the Diamond cracked in response) and a finisher still in hand (3 to cast first)
    ///   must be paid before the Diamond's mana.
    /// - the loop: Lion's Eye Diamond makes it (each cycle nets a mana); else a ritual that nets mana is escaped (cost: the
    ///   cheapest ritual, as before; its {U} is still not checked); Lotus Petal alone is no loop (one mana a cycle against
    ///   Brain Freeze's two), so without the Diamond or a ritual the finisher's five mana (Mnemonic Betrayal or Praetor's
    ///   Grasp, then Thassa's Oracle) are charged.
    pub fn wins_x(&self, pool: &Set, stage1: &Set, lib: &Set, land_drop: bool, lands_out: i32, tops: i32, oracle: bool, start: i32, gy: &Set, art_bf: i32, bodies: i32, exile: bool) -> (f64, bool) {
        self.wins_xc(pool, stage1, lib, land_drop, lands_out, tops, oracle, start, gy, art_bf, bodies, exile, (0, 0))
    }
    /// `wins_x` with Chain of Vapor's (cost, mana) on the position's tapped rocks (see `mana_c`)
    pub fn wins_xc(&self, pool: &Set, stage1: &Set, lib: &Set, land_drop: bool, lands_out: i32, tops: i32, oracle: bool, start: i32, gy: &Set, art_bf: i32, bodies: i32, exile: bool, chain: (i32, i32)) -> (f64, bool) {
        let k = &self.k;
        let (m0, m1, _free) = self.mana_c(pool, land_drop, lands_out, pool.has(k.led), start, art_bf, bodies, chain);
        // the same without the cards that sacrifice a creature, for a way through Diabolic Intent with one body
        let (n0, n1) = if bodies == 1 && pool.has(k.intent) {
            let mut p = *pool; p.del(k.culling); for &c in &self.extra { p.del(c); }
            let r = self.mana_c(&p, land_drop, lands_out, pool.has(k.led), start, art_bf, bodies, chain); (r.0, r.1)
        } else { (m0, m1) };
        let budget = |u: &Used, u2: &Used| -> Option<(i32, i32)> {
            if u.has(k.intent) || u2.has(k.intent) {
                if bodies <= 0 { return None; }
                if bodies == 1 { return Some((n0, n1)); }
            }
            Some((m0, m1))
        };
        let free1 = self.mana(stage1, land_drop, lands_out, false, start, art_bf).2;
        let ritual_loop = || -> Option<i32> {
            let mut best: Option<i32> = None;
            for c in pool.iter() {
                if c == k.sol || c == k.vault || c == k.monolith || c == k.culling { continue; }
                if let Some((a, _)) = self.net[c as usize] { best = Some(best.map_or(a, |b| b.min(a))); }
            }
            best
        };
        let loop_c = if pool.has(k.led) { 0 } else { ritual_loop().unwrap_or(FINISHER) };
        let led_exiles = exile && pool.has(k.led);
        let fin_hand = if lib.has(k.betrayal) || lib.has(k.grasp) { 0 } else { 3 };
        let mut finish = pool.has(k.betrayal) || pool.has(k.grasp) || lib.has(k.betrayal) || lib.has(k.grasp);
        let mut best = 0.0f64;
        let mut pieces = false;
        // Necrodominance in play (the Necropotence model, `exile`): nothing reaches our graveyard, so no Breach loop
        if exile && self.cfg.dominance { finish = false; }
        if self.cfg.loop_test && !(pool.has(k.led) || pool.has(k.petal)) && !(gy.has(k.led) || gy.has(k.petal)) { finish = false; }
        if finish {
            for wb in self.ways(k.breach, pool, lib, tops, stage1, &Used::none(), false, &Set::new()) {
                for wf in self.ways(k.freeze, pool, lib, tops - wb.tops, stage1, &wb.used, true, gy) {
                    if wb.tops + wf.tops > tops { continue; }
                    if self.cfg.grasp == 1 && (wb.used.has(k.grasp) || wf.used.has(k.grasp)) && !(pool.has(k.betrayal) || lib.has(k.betrayal)) { continue; }
                    pieces = true;
                    let Some((a0, a1)) = budget(&wb.used, &wf.used) else { continue };
                    let mut ok = if led_exiles { wb.cost + wf.cost + fin_hand <= a0 } else { wb.cost <= a0 && wb.cost + wf.cost + loop_c <= a1 };
                    // research/34 (--led-loop): more Diamond cracks by escape, paid with spare graveyard fuel (`led_cracks`)
                    // research/44_loss_audit (--led-breach): the Diamond is cracked while Breach is cast (Breach already on the
                    // stack, the rest of the hand discarded and escaped later), so only the way's other costs need mana before it
                    let pay = if self.cfg.led_breach { wb.cost - self.cost(k.breach) <= a0 && wb.cost <= a0 + 3 } else { wb.cost <= a0 };
                    if !ok && self.cfg.led_loop && !led_exiles && pool.has(k.led) && pay {
                        ok = wf.cost <= a0 - wb.cost + 3 * self.led_cracks(pool, gy, &wf.used);
                    }
                    if ok && wb.tops + wf.tops <= free1 { best = best.max(wb.chance * wf.chance); }
                }
            }
        }
        if oracle {
            for wg in self.ways(k.grasp, pool, lib, tops, stage1, &Used::none(), false, &Set::new()) {
                for last in [k.consult, k.pact] {
                    if last == k.consult && self.cfg.consult_no_oracle { continue; }
                    for wl in self.ways(last, pool, lib, tops - wg.tops, stage1, &wg.used, false, &Set::new()) {
                        if wg.tops + wl.tops > tops { continue; }
                        pieces = true;
                        let Some((a0, _)) = budget(&wg.used, &wl.used) else { continue };
                        if wg.cost + wl.cost <= a0 && wg.tops + wl.tops <= free1 { best = best.max(wg.chance * wl.chance); }
                    }
                }
            }
        }
        (best, pieces)
    }

    /// research/34_ad_nauseam (`--led-loop`): how many times Lion's Eye Diamond can be cracked before Brain Freeze is found,
    /// Breach in play: once, then once more per three graveyard cards to spare. Fuel: the graveyard (`gy`) and the cards the
    /// Diamond discards (the pool but the lands and artifacts, which are played for mana, Breach and Brain Freeze); `led_fuel`
    /// of them stay for the Brain Freeze loop (the engine's `breach_fuel`), and three more when the way to Brain Freeze uses a
    /// card (a tutor or Grasp, discarded with the hand and escaped).
    pub fn led_cracks(&self, pool: &Set, gy: &Set, used: &Used) -> i32 {
        let k = &self.k;
        let mut hand = *pool;
        for c in [k.breach, k.freeze, k.wishstar] { hand.del(c); }
        let fuel = hand.len() as i32 - hand.and(&self.land).len() as i32 - hand.and(&self.arts).len() as i32 + gy.len() as i32;
        // a spell that fetched Brain Freeze from hand was discarded and is escaped (Brain Freeze itself, Entomb and Wishclaw on
        // the battlefield need no escape)
        let escaped = used.ids().iter().any(|&c| c != k.freeze && c != k.entomb && c != k.wishstar);
        let spare = fuel - self.cfg.led_fuel - if escaped { 3 } else { 0 };
        1 + spare.max(0) / 3
    }
}

/// what `position()` of the Python extracts for one game that reaches a Griselbrand win attempt
#[derive(Clone, Debug)]
pub struct PositionCore {
    pub left: i32, pub fetches: i32, pub turn: i32, pub land_drop: bool,
    pub first_played: i32,                // min turn a land was played (turn when none)
    pub vamp: i32, pub seal: i32, pub reanimate: bool,
    pub bf_land: Vec<bool>,               // is the battlefield kind in LANDS
    pub bf_tomb: Vec<bool>,               // is it the kind TOMB
    pub wishclaw: bool,                   // 'WISHCLAW' on the battlefield
    /// research/32_chain_of_vapor: (cost, mana) of Chain of Vapor on the tapped rocks on the battlefield (`chain_on_rocks`);
    /// (0, 0) when none is worth it. Only read when Chain of Vapor is among the cards.
    pub chain: (i32, i32),
}

/// research/32_chain_of_vapor: Chain of Vapor ({U}) returns our tapped Mana Vault (recast 1, taps for 3), Sol Ring (1, 2) or
/// Grim Monolith (2, 3) to hand; each copy after the first costs a land (`lands` on the battlefield). `tapped`: those rocks
/// tapped on the battlefield, by kind key. The best targets first, as long as the total nets mana: (cost, mana), or (0, 0).
/// The moxen are left out (their condition is not in the position), and so is the land a copy costs Rain of Filth (an optimism).
pub fn chain_on_rocks(tapped: &[&str], lands: usize) -> (i32, i32) {
    let mut t: Vec<(i32, i32)> = tapped.iter().filter_map(|k| match *k { "VAULT" => Some((1, 3)), "SOLRING" => Some((1, 2)), "MONOLITH" => Some((2, 3)), _ => None }).collect();
    t.sort_by(|a, b| (b.1 - b.0).cmp(&(a.1 - a.0)));
    t.truncate(1 + lands);
    let (c, m) = t.iter().fold((1, 0), |(c, m), x| (c + x.0, m + x.1));
    if m > c { (c, m) } else { (0, 0) }
}

/// `bodies` for the rules of before (no limit on sacrifices)
pub const BODIES_ANY: i32 = 99;
/// the finisher's mana when no loop makes it: Mnemonic Betrayal or Praetor's Grasp (3), then Thassa's Oracle (2)
pub const FINISHER: i32 = 5;

impl Rules {
    /// Life a land on the battlefield has cost by turn `turn`: a shock land 2 once; Ancient Tomb 2 a turn since the first land
    /// was played; a pain land its damage on half the turns (as the Griselbrand model of before counted it).
    pub fn land_life(&self, n: Option<Id>, tomb: bool, turn: i32, first_played: i32) -> i32 {
        let turns = if tomb { turn - first_played + 1 } else { (turn + 1).div_euclid(2) };
        match n {
            Some(n) if self.shock.has(n) => 2,
            _ => if tomb { 2 * turns } else { n.map_or(0, |n| self.pain[n as usize]) * turns },
        }
    }
}

fn sl(v: &[Id], a: i64, b: i64) -> &[Id] {
    let n = v.len() as i64;
    let a = a.clamp(0, n); let b = b.clamp(0, n);
    if a >= b { &[] } else { &v[a as usize..b as usize] }
}

impl Rules {
    /// the part of `sample()` after the random draw: the library (already shuffled), the hand and the battlefield cards are given.
    /// `out[i]` is None where the Python has '' (the kind had no card left).
    pub fn sample_core(&self, p: &PositionCore, lib: &[Id], hand_in: &[Id], out: &[Option<Id>], cap: i32, oracle: bool) -> (f64, bool, i32) {
        let r = self.sample_core_impl(p, lib, hand_in, out, cap, oracle);
        // research/44_loss_audit (env LOSS_DEBUG=1): print the positions that do not win on the spot after Griselbrand
        if r.0 < 1.0 && std::env::var("LOSS_DEBUG").is_ok() {
            let names = |v: &[Id]| v.iter().map(|&x| self.name(x).to_string()).collect::<Vec<_>>().join(", ");
            let drawn = &lib[..(7 * r.2 as usize).min(lib.len())];
            let bf: Vec<String> = out.iter().flatten().map(|&x| self.name(x).to_string()).collect();
            let mut loss = 8 * p.reanimate as i32 + 2 * p.vamp + 2 * p.seal + p.fetches;
            for (i, n) in out.iter().enumerate() { if p.bf_land[i] { loss += self.land_life(*n, p.bf_tomb[i], p.turn, p.first_played); } }
            let mut hs: Vec<Id> = hand_in.to_vec(); if p.wishclaw { hs.push(self.k.wishstar); }
            let pool = Set::from_ids(&hs).or(&Set::from_ids(drawn));
            let art_bf = out.iter().filter(|n| n.map_or(false, |n| self.arts.has(n) && n != self.k.opal)).count() as i32;
            let lands_out = p.bf_land.iter().filter(|&&b| b).count() as i32;
            let mm = self.mana_c(&pool, p.land_drop, lands_out, pool.has(self.k.led), p.left, art_bf, if p.reanimate { 2 } else { 1 }, p.chain);
            eprintln!("LOSS {:.2} pieces {} | T{} acts {} life_paid {} reanimate {} oracle {} land_drop {} left {} mana {}/{} | bf: {} | hand: {} | drawn: {}",
                r.0, r.1, p.turn, r.2, loss, p.reanimate, oracle, p.land_drop, p.left, mm.0, mm.1, bf.join(", "), names(hand_in), names(drawn));
        }
        // research/43_consult (env CONSULT_DEBUG=1): print the positions whose result drops when Demonic Consultation is
        // replaced by a card that does nothing here (Serum Powder), library order unchanged
        if std::env::var("CONSULT_DEBUG").is_ok() {
            if let Some(b) = self.id("Serum Powder") { let c = self.k.consult;
                let sub = |v: &[Id]| -> Vec<Id> { v.iter().map(|&x| if x == c { b } else { x }).collect() };
                let (l2, h2) = (sub(lib), sub(hand_in));
                if l2 != lib || h2 != hand_in {
                    let r2 = self.sample_core_impl(p, &l2, &h2, out, cap, oracle);
                    if r2.0 < r.0 {
                        let names = |v: &[Id]| v.iter().map(|&x| self.name(x).to_string()).collect::<Vec<_>>().join(", ");
                        let drawn = &lib[..(7 * r.2 as usize).min(lib.len())];
                        let bf: Vec<String> = out.iter().flatten().map(|&x| self.name(x).to_string()).collect();
                        eprintln!("CONSULT {:.2} -> {:.2} | T{} acts {} oracle {} land_drop {} left {} | bf: {} | hand: {} | drawn: {}",
                            r.0, r2.0, p.turn, r.2, oracle, p.land_drop, p.left, bf.join(", "), names(hand_in), names(drawn));
                    }
                }
            }
        }
        r
    }
    /// life paid before Griselbrand's draws (as `sample_core_impl` counts it)
    pub fn life_paid(&self, p: &PositionCore, out: &[Option<Id>]) -> i32 {
        let mut loss = 8 * p.reanimate as i32 + 2 * p.vamp + 2 * p.seal + p.fetches;
        for (i, n) in out.iter().enumerate() { if p.bf_land[i] { loss += self.land_life(*n, p.bf_tomb[i], p.turn, p.first_played); } }
        loss
    }
    /// research/44_loss_audit: a Griselbrand position that does not win on the spot, played on to our next turn. This turn:
    /// `acts` activations were taken (all of them, as `sample_core`); the free artifacts drawn (Chrome Mox, Mox Diamond,
    /// Mox Amber, Mox Opal, Lotus Petal, Lion's Eye Diamond) are put into play; the cleanup keeps seven cards (`cap_hand`:
    /// Breach, Brain Freeze, one finisher, the Diamond, then rituals and tutors, one land, free counterspells; the better of
    /// its two orders). Next turn: the permanents untap (`perm`: lands 1, Ancient Tomb / City of Traitors / the depletion lands
    /// 2, Sol Ring 2, the Moxen 1; Mana Vault and Grim Monolith stay tapped; Springleaf Drum or Paradise Mantle 1 with
    /// Griselbrand), the land drop, the draw step, and with `draws` Griselbrand's activations from the life left (none if he
    /// was removed). Up to two top tutors (Vampiric Tutor and the like, cast in the upkeep) are drawn by the draw step and the
    /// activations. Returns (win chance, protection cell of the cards in hand for the cycle model's fight).
    pub fn next_turn(&self, p: &PositionCore, lib: &[Id], hand_in: &[Id], out: &[Option<Id>], acts: i32, oracle: bool, draws: bool) -> (f64, u8) {
        let k = &self.k;
        let mut hand: Vec<Id> = hand_in.to_vec();
        if p.wishclaw { hand.push(k.wishstar); }
        let n_now = ((7 * acts) as usize).min(lib.len());
        let now = Set::from_ids(&hand).or(&Set::from_ids(&lib[..n_now]));
        let mut deployed = Set::new();
        for c in [k.chrome, k.diamond, k.amber, k.opal, k.petal, k.led] { if now.has(c) { deployed.add(c); } }
        let bfc: Vec<Id> = out.iter().flatten().copied().collect();
        let mut perm: i32 = bfc.iter().map(|&c| self.perm[c as usize].unwrap_or(if self.land.has(c) { 1 } else { 0 })).sum();
        if bfc.contains(&k.drum) || bfc.contains(&k.mantle) { perm += 1; }
        let lands_out = bfc.iter().filter(|&&c| self.land.has(c)).count() as i32;
        let art_bf = bfc.iter().filter(|&&c| self.arts.has(c) && c != k.opal).count() as i32;
        let bodies = if p.reanimate { 2 } else { 1 };
        let life = 40 - self.life_paid(p, out) - 7 * acts;
        let acts2 = if draws { 0.max(5.min((life - 1).div_euclid(7))) } else { 0 };
        let new = sl(lib, n_now as i64, n_now as i64 + 1 + 7 * acts2 as i64);
        let mut best = 0.0f64; let mut cell = 255u8;
        let rest0 = Set::from_ids(sl(lib, n_now as i64, lib.len() as i64));
        // the searched hand alone: choosing among several with the draws known would look ahead
        let hands = [self.pick_hand(&now, &deployed, &rest0, lands_out, oracle, perm, art_bf, bodies)];
        for kept in hands {
            // the draws before the last batch pay the top tutors (`free1` in `wins_xc`)
            let pre = if acts2 > 0 { kept.or(&Set::from_ids(sl(new, 0, 1 + 7 * (acts2 as i64 - 1)))) } else { kept };
            for tops in 0..=2i32.min(new.len() as i32) {
                let drawn = sl(new, 0, new.len() as i64 - tops as i64);
                let pool = kept.or(&Set::from_ids(drawn));
                let rest = Set::from_ids(sl(lib, n_now as i64 + drawn.len() as i64, lib.len() as i64));
                let w = self.wins_xc(&pool, &pre, &rest, true, lands_out, tops, oracle, perm, &Set::new(), art_bf, bodies, false, (0, 0)).0;
                if w > best || cell == 255 { best = best.max(w); cell = self.prot_cell(&pool, &kept, false); }
                if best >= 1.0 { break; }
            }
            if best >= 1.0 { break; }
        }
        if best < 1.0 && draws && std::env::var("NEXT_DEBUG").is_ok() {
            let names = |v: &Set| v.iter().map(|x| self.name(x).to_string()).collect::<Vec<_>>().join(", ");
            let kept = self.cap_hand(&now, &deployed, false);
            let pool = kept.or(&Set::from_ids(new));
            let m = self.mana_c(&pool, true, lands_out, pool.has(k.led), perm, art_bf, bodies, (0, 0));
            eprintln!("NEXT {:.2} | T{} life {} acts2 {} perm {} mana {}/{} | bf: {} | in play: {} | kept: {} | new: {} | now: {}", best, p.turn, life, acts2, perm, m.0, m.1,
                bfc.iter().map(|&x| self.name(x).to_string()).collect::<Vec<_>>().join(", "), names(&deployed), names(&{ let mut x = kept; for c in deployed.iter() { x.del(c); } x }), names(&Set::from_ids(new)), names(&now));
        }
        (best, cell)
    }
    /// research/44_loss_audit: the seven cards kept at the cleanup, chosen by playing the next turn without its draws: from the
    /// cards that can matter (pieces, finishers, tutors, mana, the best land), drop one at a time the card whose loss leaves
    /// the best (win chance with the hand alone or with one top tutor drawn by the draw step, then mana, then tutors and
    /// pieces kept). The library order is not looked at. `deployed` (in play) is part of the result and not counted.
    pub fn pick_hand(&self, now: &Set, deployed: &Set, rest: &Set, lands_out: i32, oracle: bool, perm: i32, art_bf: i32, bodies: i32) -> Set {
        let k = &self.k;
        let key = [k.breach, k.freeze, k.led, k.betrayal, k.grasp, k.burnt, k.petal, k.rain];
        let mut hand: Vec<Id> = now.iter().filter(|&c| !deployed.has(c) && !self.land.has(c) && (key.contains(&c) || self.net[c as usize].is_some()
            || self.extra.contains(&c) || c == k.culling || self.hand_tutor.iter().any(|x| x.0 == c) || self.top_tutor.contains(&c))).collect();
        // the land: two mana first, then one that enters untapped
        let land = now.iter().filter(|&c| self.land.has(c)).max_by_key(|&c| if c == k.tomb || c == k.city_t || c == k.vein { 2 } else if self.enters_tapped.has(c) { 0 } else { 1 });
        if let Some(l) = land { hand.push(l); }
        let tut = |h: &Set| h.iter().filter(|&c| key.contains(&c) || self.hand_tutor.iter().any(|x| x.0 == c) || self.top_tutor.contains(&c)).count() as i32;
        let score = |h: &Set| -> (i64, i32, i32) {
            let pool = h.or(deployed);
            let mut w = 0.0f64;
            for tops in 0..=1 { w = w.max(self.wins_xc(&pool, &pool, rest, true, lands_out, tops, oracle, perm, &Set::new(), art_bf, bodies, false, (0, 0)).0); }
            ((w * 1e6) as i64, self.mana_c(&pool, true, lands_out, pool.has(k.led), perm, art_bf, bodies, (0, 0)).0.min(20), tut(h))
        };
        while hand.len() > self.hand_max() {
            let mut bi = 0; let mut bs = (i64::MIN, 0, 0);
            for i in 0..hand.len() {
                let mut h = hand.clone(); h.remove(i);
                let sc = score(&Set::from_ids(&h));
                if sc > bs { bs = sc; bi = i; }
            }
            hand.remove(bi);
        }
        Set::from_ids(&hand).or(deployed)
    }
    fn sample_core_impl(&self, p: &PositionCore, lib: &[Id], hand_in: &[Id], out: &[Option<Id>], cap: i32, oracle: bool) -> (f64, bool, i32) {
        let k = &self.k;
        let mut hand: Vec<Id> = hand_in.to_vec();
        let mut loss = 8 * p.reanimate as i32 + 2 * p.vamp + 2 * p.seal + p.fetches;   // Imperial Seal: 2 life (the Python had 1)
        let mut lands_out = 0;
        for (i, n) in out.iter().enumerate() {
            if !p.bf_land[i] { continue; }
            lands_out += 1;
            loss += self.land_life(*n, p.bf_tomb[i], p.turn, p.first_played);
        }
        let acts = 0.max(cap.min(5).min((40 - loss - 1).div_euclid(7)));
        // Griselbrand is the one creature to sacrifice after a polymorph; after a Reanimate Rograkh is still there
        let bodies = if p.reanimate { 2 } else { 1 };
        let art_bf = out.iter().filter(|n| n.map_or(false, |n| self.arts.has(n) && n != k.opal)).count() as i32;
        if p.wishclaw { hand.push(k.wishstar); }
        let hand_set = Set::from_ids(&hand);
        let mut best = 0.0f64;
        let mut pieces = false;
        for tops in 0..=2i32 {
            if tops != 0 && acts < 1 { break; }
            let drawn = sl(lib, 0, (7 * acts - tops) as i64);
            let stage1 = if acts > 0 { hand_set.or(&Set::from_ids(sl(lib, 0, 7 * (acts as i64 - 1)))) } else { hand_set };
            let rest = Set::from_ids(sl(lib, drawn.len() as i64, lib.len() as i64));
            let pool = hand_set.or(&Set::from_ids(drawn));
            let (w, pc) = self.wins_xc(&pool, &stage1, &rest, p.land_drop, lands_out, tops, oracle, p.left, &Set::new(), art_bf, bodies, false, p.chain);
            best = best.max(w); pieces = pieces || pc;
            if best < 1.0 && pool.has(k.led) {
                for j in 1..acts as i64 {
                    let early = hand_set.or(&Set::from_ids(sl(lib, 0, 7 * j)));
                    if !early.has(k.led) || self.mana(&early, p.land_drop, lands_out, false, p.left, art_bf).2 > 0 { continue; }
                    let late = Set::from_ids(sl(lib, 7 * j, 7 * acts as i64 - tops as i64));
                    let st = Set::from_ids(sl(lib, 7 * j, 7 * (acts as i64 - 1)));
                    let (w, _pc) = self.wins_xc(&late, &st, &rest, false, lands_out, tops, oracle, 3, &early, art_bf, bodies, false, p.chain);
                    best = best.max(w);
                    break;
                }
            }
            if best == 1.0 { break; }
        }
        (best, pieces, acts)
    }
}

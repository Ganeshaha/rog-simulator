//! research/10_opponents/pod.py + scenarios.py: the pod tables read by the optimiser's --resist.
//! Three Blue Farm (or fewer) opponents: a mulligan rule and what they can stop us with on our turn 1, 2, 3.
use crate::rng::Rng;
use rayon::prelude::*;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashMap};

const ENGINE3: [&str; 3] = ["Rhystic Study", "Necropotence", "Smothering Tithe"];
const ENGINE_MORE: [&str; 5] = ["Rhystic Study", "Necropotence", "Smothering Tithe", "Mystic Remora", "Esper Sentinel"];
const TUTOR: [&str; 8] = ["Vampiric Tutor", "Demonic Tutor", "Imperial Seal", "Enlightened Tutor", "Diabolic Intent", "Grim Tutor", "Beseech the Mirror", "Wishclaw Talisman"];
const RITUAL: [&str; 11] = ["Dark Ritual", "Cabal Ritual", "Lotus Petal", "Simian Spirit Guide", "Elvish Spirit Guide", "Rite of Flame", "Culling the Weak", "Chrome Mox", "Mox Diamond", "Mox Opal", "Mox Amber"];
const PACT: &str = "Pact of Negation";
const FORCE: [&str; 2] = ["Force of Will", "Force of Negation"];
const ONE_MANA: [&str; 5] = ["Swan Song", "Flusterstorm", "An Offer You Can't Refuse", "Spell Pierce", "Miscast"];
const CMDR_FREE: [&str; 2] = ["Fierce Guardianship", "Deflecting Swat"];
const SILENCE: [&str; 2] = ["Silence", "Orim's Chant"];
const PAID_NECRO: [&str; 3] = ["Swan Song", "An Offer You Can't Refuse", "Spell Pierce"];
const PAID_POLY_EXTRA: [&str; 2] = ["Flusterstorm", "Miscast"];
const RED_BLAST: [&str; 2] = ["Red Elemental Blast", "Pyroblast"];
const REMOVAL_1: [&str; 4] = ["Chain of Vapor", "Into the Flood Maw", "Swords to Plowshares", "Path to Exile"];
const REMOVAL_2: [&str; 1] = ["Orcish Bowmasters"];
const REMOVAL_FREE: [&str; 1] = ["Snuff Out"];
/// research/18_overnight: Otawara, Soaring City. Its channel ability ({3}{U}, {1} less per legendary creature they control:
/// {1}{U} with Tymna and Kraum) returns a creature or an artifact to its owner's hand at instant speed, like Chain of Vapor.
/// It is counted as a paid answer (one-mana removal for the attempt, bounce for a Proteus Staff in play) when it is still in
/// hand: the opponent has had another land for every land drop so far. Off unless `scenarios --otawara` (the tables of
/// research/17 and the first research/18 tables do not count it).
pub static OTAWARA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// research/20_adversarial: Otawara's channel costs {3}{U}, {1} less per legendary creature its owner controls. Blue Farm's
/// commanders are Tymna (three mana) and Kraum (five), so on our turns 1-3 it costs four, or three once Tymna is out. With
/// `scenarios --otawara-cost` Otawara counts as removal on the attempt turn only if the opponent has that much mana: their
/// lands in play (other than Otawara, one per turn they have had) plus their mana artifacts, at a cost of four, or three from
/// their second turn on (Tymna taken to be out by then, which is generous to them). The chance q that the mana is kept
/// open still applies on top, as for every paid answer. Off: the research/18 tables ({1}{U}, as if both commanders were out).
pub static OTAWARA_COST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// research/20_adversarial: whether an opponent can pay Otawara's channel on our turn (see OTAWARA_COST)
pub fn otawara_payable(other_lands: i32, rocks: i32, turns: i32) -> bool {
    let cost = if turns >= 2 { 3 } else { 4 };
    other_lands.min(turns.max(0)) + rocks >= cost
}
const OTAWARA_NAME: &str = "Otawara, Soaring City";
/// research/30_engine_fixes (`scenarios --typed`): the tables say which of the stops are of a kind only some of our protection
/// answers, and add the opposing cards of research/29's item 9. A row is then [free, paid, missteps, p, o, w, h, a]:
///  o: Otawara's channel among the paid stops (an ability: only Deflecting Swat and Redirect Lightning answer it);
///  w: Orcish Bowmasters among the paid stops (a creature spell whose trigger kills Rograkh: countered by Force of Will, Pact of
///     Negation, Daze; its trigger redirected by Deflecting Swat or Redirect Lightning, which leaves Bowmasters in play);
///  h: Bowmasters held against an attempt it cannot stop (Reanimate and the other reanimation spells): not a stop, but if it
///     is not countered it is cast when Griselbrand draws, and he is held to two activations (owner's ruling);
///  a: Opposition Agent ({2}{B}, flash, from the opponent's second turn): it takes over a library search of ours on the
///     attempt turn (countered by Force of Will, Pact of Negation, Daze). Not part of `paid`; used only for a game whose
///     attempt turn had a search.
/// Dispel counters an instant (Divergent Transformations, Ad Nauseam): a paid stop for those; for any other attempt it
/// counters one of our instant counterspells, so it is counted as a paid stop when the opponents hold another stop as well.
/// Lavinia, Azorius Renegade (on the battlefield from the opponent's second turn): "lavinia" by turn, the chance one is out.
/// Ad Nauseam gets a table of its own ("cls_adn", class 13). Off: the tables of before, byte for byte.
pub static TYPED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn typed() -> bool { TYPED.load(std::sync::atomic::Ordering::Relaxed) }
const G_AGENT: u32 = 1; const G_DISPEL: u32 = 2; const G_LAVINIA: u32 = 4;

const THREE_SPELLS: [f64; 4] = [0.0, 1.00, 0.33, 0.33];
const TWO_SPELLS: [f64; 4] = [0.0, 1.00, 0.72, 0.40];
const CREATURE: [f64; 4] = [0.0, 0.30, 0.70, 0.90];
const EXTRA: [usize; 4] = [0, 0, 1, 2];
const PACT_USED: f64 = 0.5;
const REANIMATE: f64 = 0.135;
const BLUE_POLY: f64 = 0.39;
const Q: [f64; 4] = [0.0, 0.3, 0.5, 0.6];
const QF: [f64; 3] = [1.0, 0.6, 1.4];
/// (up to, Commandeer, Misdirection): 0 never, 1 creature, 2 always
// research/18_overnight: Proteus Staff already in play, after a warned turn cycle (see `warned` in one_trial).
// Answers at instant speed when we activate, or on their own turn to the Staff: bounce (all pods), creature kill (pods with
// removal), and tutors that can find one in time (on their turn, or in their upkeep for the top-of-library ones).
const WARN_BOUNCE: [&str; 3] = ["Chain of Vapor", "Into the Flood Maw", "Cyclonic Rift"];
const WARN_KILL: [&str; 3] = ["Swords to Plowshares", "Path to Exile", "Firestorm"];
const WARN_KILL_FREE: [&str; 2] = ["Snuff Out", "Deadly Rollick"];
const WARN_TUTOR: [&str; 10] = ["Demonic Tutor", "Vampiric Tutor", "Mystical Tutor", "Gamble", "Diabolic Intent", "Wishclaw Talisman", "Intuition",
    "Demonic Consultation", "Tainted Pact", "Grim Tutor"];
/// (name, chance a tutor in hand is spent on an answer, chance a paid answer has its mana open): central, low, high
pub const WARN_VARIANTS: [(&str, f64, f64); 3] = [("staff_warned", 0.5, 0.75), ("staff_warned_low", 0.25, 0.5), ("staff_warned_high", 0.75, 1.0)];
const KINDS: [(f64, u8, u8); 4] = [(0.076, 2, 2), (0.32, 2, 0), (0.88, 1, 1), (1.01, 1, 0)];

pub struct Cards { pub idx: HashMap<String, usize>, pub land: Vec<bool>, pub fast: Vec<bool>, pub blue: Vec<bool>, pub rock: Vec<bool>, names: Vec<String> }

fn contains(set: &[&str], n: &str) -> bool { set.contains(&n) }

/// pod.py info(name)
fn info(c: &Value) -> (bool, bool, bool, String) {
    let tl = c.get("type_line").and_then(|x| x.as_str()).unwrap_or("").split(" // ").next().unwrap().to_string();
    let land = tl.contains("Land");
    let text = c.get("oracle_text").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let cmc = c.get("cmc").and_then(|x| x.as_f64()).unwrap_or(9.0);
    let blue = !land && c.get("colors").and_then(|x| x.as_array()).map_or(false, |a| a.iter().any(|x| x.as_str() == Some("U")));
    // re.search(r'\{T\}[^.\n]*: Add', text)
    let mut tap_add = false;
    let mut from = 0;
    while let Some(p) = text[from..].find("{T}") {
        let rest = &text[from + p + 3..];
        let seg_end = rest.find(|ch| ch == '.' || ch == '\n').unwrap_or(rest.len());
        if rest[..seg_end].contains(": Add") { tap_add = true; break; }
        from += p + 3;
    }
    (land, cmc <= 2.0 && tap_add && tl.contains("Artifact"), blue, tl)
}

pub struct Pod {
    pub cards: Cards,
    pub decks: Vec<Vec<usize>>,
    flags: Vec<u32>,
    /// research/30_engine_fixes: flags of the typed tables (G_AGENT, G_DISPEL, G_LAVINIA)
    flags2: Vec<u32>,
    /// research/28_field: the observed tables (three decks each) of the field mode; empty for the Blue Farm pods
    pub tables: Vec<[usize; 3]>,
    /// research/28_field, `--field-extra` only: per deck, its commander is not Blue Farm's (Fierce Guardianship / Deflecting
    /// Swat counted from its second turn)
    early_cmdr: Vec<bool>,
    /// research/28_field: `--field-extra` (the research/27 interaction groups mapped onto the flags, a sensitivity)
    pub extra: bool,
}
const F_ENGINE3: u32 = 1; const F_ENGINE_MORE: u32 = 2; const F_TUTOR: u32 = 4; const F_PACT: u32 = 8; const F_FORCE: u32 = 16; const F_ONE_MANA: u32 = 32;
const F_CMDR: u32 = 64; const F_SILENCE: u32 = 128; const F_TRAP: u32 = 256; const F_REMORA: u32 = 512; const F_COMMANDEER: u32 = 1024; const F_MISDIR: u32 = 2048;
const F_SNAPBACK: u32 = 4096; const F_MISSTEP: u32 = 8192; const F_PAID_NECRO: u32 = 16384; const F_PAID_POLY: u32 = 32768; const F_RED: u32 = 65536;
const F_REM1: u32 = 1 << 17; const F_REM2: u32 = 1 << 18; const F_REMF: u32 = 1 << 19;
const F_OTA: u32 = 1 << 29;
const F_WB: u32 = 1 << 25; const F_WK: u32 = 1 << 26; const F_WKF: u32 = 1 << 27; const F_WT: u32 = 1 << 28;
/// research/28_field, `--field-extra` only: two-mana counterspells (live from the opponent's second turn, as a paid answer)
const F_CTR2: u32 = 1 << 30;
/// research/28_field, `--field-extra` only: Daze (a free counterspell when we have no mana to spare, DAZE_OPP of the time)
const F_DAZE: u32 = 1 << 31;
const DAZE_OPP: f64 = 0.7;
/// research/28_field, `--field-extra`: cards of research/27's interaction groups (scripts/analyze.py) that no Blue Farm list
/// plays, mapped onto the flags of the same function. Without the switch the field decks use the Blue Farm flags alone (a
/// card with no flag is passive).
const X_REM1: [&str; 5] = ["Lightning Bolt", "Fatal Push", "Dismember", "Snap", "Lava Dart"];
const X_REMF: [&str; 3] = ["Gut Shot", "Solitude", "Thunderclap"];
const X_REM2: [&str; 5] = ["Abrupt Decay", "Abrade", "Cyclonic Rift", "Fire Covenant", "Soul Partition"];
const X_CTR2: [&str; 11] = ["Counterspell", "Mana Drain", "Arcane Denial", "Negate", "Dovin's Veto", "Memory Lapse", "Remand", "Muddle the Mixture",
    "Saw It Coming", "Lose Focus", "Delay"];
/// Blue Farm's commanders (research/27: "Kraum, Ludevic's Opus / Tymna the Weaver")
const BF_CMD: [&str; 2] = ["Kraum, Ludevic's Opus", "Tymna the Weaver"];
pub const F_SWAN: u32 = 1 << 20; pub const F_OFFER: u32 = 1 << 21; pub const F_PIERCE: u32 = 1 << 22; pub const F_FLUSTER: u32 = 1 << 23; pub const F_MISCAST: u32 = 1 << 24;

/// The kinds of attempt with a table of their own (research/17_audit_fixes), after the two tables of before ("poly": the
/// mix of polymorph kinds by the KINDS shares, "necro"). The optimiser picks the table by the kind of each attempt.
pub const CLASS_KEYS: [&str; 14] = ["poly", "necro", "cls_poly_blue", "cls_poly_red", "cls_divergent", "cls_scramble", "cls_lukka", "cls_reanimate",
    "cls_beseech", "cls_beseech_necro", "cls_staff_cast", "cls_staff_bf", "cls_reanimate2", "cls_adn"];
/// the classes of before; research/30's typed tables add class 13, Ad Nauseam
pub const NCLS: usize = 13;
pub const NCLS_T: usize = 14;
fn ncls() -> usize { if typed() { NCLS_T } else { NCLS } }
/// What can stop one class of attempt.
pub struct ClassRule {
    /// counterspells can hit it (false: Proteus Staff's ability, only creature removal stops it)
    pub counter: bool,
    /// the one-mana counterspells that can target it (F_SWAN | F_OFFER | F_PIERCE | F_FLUSTER | F_MISCAST)
    pub paid: u32,
    /// Red Elemental Blast and Pyroblast (a blue spell)
    pub blast: bool,
    /// creature removal on Rograkh in response (Snuff Out, Snapback, the one-mana removal, Orcish Bowmasters)
    pub removal: bool,
    /// Commandeer and Misdirection: 0 never, 1 with another creature in play, 2 always
    pub com: u8, pub mis: u8,
    /// their Mental Misstep counters the attempt itself (mana value 1)
    pub misstep: bool,
}
const ALL5: u32 = F_SWAN | F_OFFER | F_PIERCE | F_FLUSTER | F_MISCAST;
/// Card types decide the one-mana counterspells (data/cards.json): Swan Song an enchantment, instant or sorcery;
/// Flusterstorm and Miscast an instant or sorcery; An Offer You Can't Refuse and Spell Pierce any noncreature spell.
pub fn class_rule(c: usize) -> ClassRule {
    let r = |counter, paid, blast, removal, com, mis, misstep| ClassRule { counter, paid, blast, removal, com, mis, misstep };
    match c {
        1 => r(true, F_SWAN | F_OFFER | F_PIERCE, false, false, 2, 0, false),   // Necropotence (as "necro")
        2 => r(true, ALL5, true, true, 1, 1, false),                            // Polymorph, Chaos Mutation: blue
        3 => r(true, ALL5, false, true, 1, 1, false),                           // Transmogrify: red
        4 => r(true, ALL5, false, true, 1, 0, false),                           // Divergent Transformations: two targets
        5 => r(true, ALL5, false, true, 2, 2, false),                           // Reality Scramble: any permanent we own
        6 => r(true, F_OFFER | F_PIERCE, false, true, 2, 0, false),             // Lukka: a planeswalker spell; its -2 is stopped by removal
        7 => r(true, ALL5, false, false, 2, 0, true),                           // Reanimate: a sorcery that does not target Rograkh; MV 1
        8 => r(true, ALL5, false, true, 2, 0, false),                           // Beseech the Mirror (a sorcery) casting a polymorph
        9 => r(true, ALL5, false, false, 2, 0, false),                          // Beseech the Mirror casting Necropotence
        10 => r(true, F_OFFER | F_PIERCE, false, true, 2, 0, false),            // Proteus Staff cast this turn: an artifact spell, then the ability
        11 => r(false, 0, false, true, 0, 0, false),                            // Proteus Staff already in play: the ability alone
        // research/20_adversarial: the other reanimation spells (Animate Dead, Necromancy, Goryo's Vengeance, Exhume, Shallow
        // Grave): they do not target Rograkh, so removal does not stop them, and their mana value is two or more (no Misstep)
        12 => r(true, ALL5, false, false, 2, 0, false),
        // research/30_engine_fixes: Ad Nauseam, an instant (mana value 5) with no target: every one-mana counterspell, no blast
        // (it is black), no removal, Commandeer always, Misdirection never
        13 => r(true, ALL5, false, false, 2, 0, false),
        _ => r(true, ALL5, false, true, 1, 1, false),
    }
}

impl Pod {
    /// `db`: data/cards.json merged with cards_extra.json; `lists`: the deck lists ("1 Card Name" per line), in file-name order
    pub fn new(db: &Value, lists: &[String]) -> Result<Pod, String> {
        let mut idx: HashMap<String, usize> = HashMap::new(); let mut names = vec![];
        let mut decks = vec![];
        for (li, text) in lists.iter().enumerate() {
            let mut deck = vec![];
            for l in text.lines() {
                let l = l.trim(); if l.is_empty() { continue; }
                let (n, name) = l.split_once(' ').ok_or("bad list line")?;
                let n: usize = n.parse().map_err(|_| format!("list {}: bad count in '{}'", li, l))?;
                let i = *idx.entry(name.to_string()).or_insert_with(|| { names.push(name.to_string()); names.len() - 1 });
                for _ in 0..n { deck.push(i); }
            }
            if deck.len() != 98 { return Err(format!("list {} has {} cards, not 98", li, deck.len())); }
            decks.push(deck);
        }
        Pod::from_parts(db, idx, names, decks, false, false)
    }
    /// research/28_field: the field mode. `field`: research/27_topdeck/field/field.json ("names"; "decks", each {"cmd", "cards":
    /// [[name index, count], ...]}, the mainboard of 98 or 99 cards; "tables", each three deck indices: the opponents of a blue
    /// seat in an observed Swiss pod). `db`: card data by name (cards_field.json); a name without data is a blank non-land.
    /// `extra`: `--field-extra` (see X_REM1 ...).
    pub fn new_field(db: &Value, field: &Value, extra: bool) -> Result<Pod, String> {
        let names: Vec<String> = field["names"].as_array().ok_or("field: no names")?.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect();
        let mut idx: HashMap<String, usize> = HashMap::new();
        for (i, n) in names.iter().enumerate() { idx.entry(n.clone()).or_insert(i); }
        let mut decks = vec![]; let mut early = vec![];
        for (di, d) in field["decks"].as_array().ok_or("field: no decks")?.iter().enumerate() {
            let mut deck = vec![];
            for e in d["cards"].as_array().ok_or("field: deck without cards")? {
                let (i, n) = (e[0].as_u64().ok_or("field: bad card")? as usize, e[1].as_u64().ok_or("field: bad count")? as usize);
                if i >= names.len() { return Err(format!("field: deck {} names card {} of {}", di, i, names.len())); }
                for _ in 0..n { deck.push(idx[&names[i]]); }
            }
            if deck.len() != 98 && deck.len() != 99 { return Err(format!("field: deck {} has {} cards, not 98 or 99", di, deck.len())); }
            decks.push(deck);
            let cmd = d["cmd"].as_str().unwrap_or("");
            early.push(!cmd.split(" / ").all(|c| BF_CMD.contains(&c)));
        }
        let mut tables = vec![];
        for t in field["tables"].as_array().ok_or("field: no tables")? {
            let a = t.as_array().filter(|a| a.len() == 3).ok_or("field: a table is not three decks")?;
            let mut x = [0usize; 3];
            for j in 0..3 { x[j] = a[j].as_u64().ok_or("field: bad table")? as usize; if x[j] >= decks.len() { return Err("field: table names a missing deck".into()); } }
            tables.push(x);
        }
        if tables.is_empty() { return Err("field: no tables".into()); }
        let mut p = Pod::from_parts(db, idx, names, decks, true, extra)?;
        p.tables = tables; p.early_cmdr = early;
        Ok(p)
    }
    /// card properties and flags; `blank_ok`: a card without data is a blank non-land (field mode) instead of an error
    fn from_parts(db: &Value, idx: HashMap<String, usize>, names: Vec<String>, decks: Vec<Vec<usize>>, blank_ok: bool, extra: bool) -> Result<Pod, String> {
        let mut land = vec![]; let mut fast = vec![]; let mut blue = vec![]; let mut flags = vec![]; let mut rock = vec![]; let mut flags2 = vec![];
        for n in &names {
            let c = match db.get(n) { Some(c) => c, None if blank_ok => &Value::Null, None => return Err(format!("card not in the database: {}", n)) };
            let (l, f, b, _tl) = info(c);
            let is_ritual = contains(&RITUAL, n);
            land.push(l); blue.push(b);
            fast.push(!l && (is_ritual || (f && n != "Lion's Eye Diamond")));
            rock.push(!l && f && n != "Lion's Eye Diamond");   // research/20_adversarial: a mana artifact (still in play on our turn)
            let mut fl = 0;
            let mut s = |c: bool, f: u32| if c { fl |= f };
            s(contains(&ENGINE3, n), F_ENGINE3); s(contains(&ENGINE_MORE, n), F_ENGINE_MORE); s(contains(&TUTOR, n), F_TUTOR); s(n == PACT, F_PACT);
            s(contains(&FORCE, n), F_FORCE); s(contains(&ONE_MANA, n), F_ONE_MANA); s(contains(&CMDR_FREE, n), F_CMDR); s(contains(&SILENCE, n), F_SILENCE);
            s(n == "Mindbreak Trap", F_TRAP); s(n == "Mystic Remora", F_REMORA); s(n == "Commandeer", F_COMMANDEER); s(n == "Misdirection", F_MISDIR);
            s(n == "Snapback", F_SNAPBACK); s(n == "Mental Misstep", F_MISSTEP); s(contains(&PAID_NECRO, n), F_PAID_NECRO);
            s(contains(&PAID_NECRO, n) || contains(&PAID_POLY_EXTRA, n), F_PAID_POLY); s(contains(&RED_BLAST, n), F_RED);
            s(contains(&REMOVAL_1, n), F_REM1); s(contains(&REMOVAL_2, n), F_REM2); s(contains(&REMOVAL_FREE, n), F_REMF);
            s(contains(&WARN_BOUNCE, n), F_WB); s(contains(&WARN_KILL, n), F_WK); s(contains(&WARN_KILL_FREE, n), F_WKF); s(contains(&WARN_TUTOR, n), F_WT);
            s(n == OTAWARA_NAME, F_OTA); s(n == "Swan Song", F_SWAN); s(n == "An Offer You Can't Refuse", F_OFFER); s(n == "Spell Pierce", F_PIERCE); s(n == "Flusterstorm", F_FLUSTER); s(n == "Miscast", F_MISCAST);
            if extra {
                s(contains(&X_REM1, n), F_REM1); s(contains(&X_REMF, n), F_REMF); s(contains(&X_REM2, n), F_REM2); s(contains(&X_CTR2, n), F_CTR2); s(n == "Daze", F_DAZE);
            }
            flags.push(fl);
            flags2.push(if n == "Opposition Agent" { G_AGENT } else if n == "Dispel" { G_DISPEL } else if n == "Lavinia, Azorius Renegade" { G_LAVINIA } else { 0 });
        }
        Ok(Pod { cards: Cards { idx, land, fast, blue, rock, names }, decks, flags, flags2, tables: vec![], early_cmdr: vec![], extra })
    }
    fn f(&self, c: usize, fl: u32) -> bool { self.flags[c] & fl != 0 }
    pub fn names(&self) -> &[String] { &self.cards.names }

    fn functional(&self, hand: &[usize], keep_n: i32) -> bool {
        let lands = hand.iter().filter(|&&c| self.cards.land[c]).count() as i32;
        let fast = hand.iter().filter(|&&c| self.cards.fast[c]).count() as i32;
        if !(lands >= 2 || (lands >= 1 && fast >= 2)) { return false; }
        lands - (7 - keep_n) <= 4
    }
    fn has(&self, hand: &[usize], fl: u32) -> bool { hand.iter().any(|&c| self.f(c, fl)) }
    /// the three rules of pod.py KEEP: 0 loose, 1 engine (the one scenarios.py uses), 2 engine hunt
    pub fn keep_rule(&self, rule: u8, h: &[usize], n: i32) -> bool {
        match rule {
            0 => n <= 5 || self.functional(h, n),
            1 => n <= 5 || (self.functional(h, n) && (n <= 6 || self.has(h, F_ENGINE_MORE) || self.has(h, F_TUTOR))),
            _ => n <= 4 || (self.functional(h, n) && (n <= 5 || self.has(h, F_ENGINE3))),
        }
    }
    pub fn prio(&self, c: usize) -> i32 {
        if self.f(c, F_ENGINE_MORE) { 9 }
        else if self.f(c, F_PACT | F_FORCE | F_TRAP) { 8 }
        else if self.cards.fast[c] { 7 }
        else if self.f(c, F_TUTOR) { 6 }
        else if self.f(c, F_ONE_MANA | F_CMDR | F_SILENCE) { 5 }
        else if !self.cards.land[c] { 3 } else { 0 }
    }
    /// the part of `mulligan` after the shuffle: given the shuffled library order of this try. Returns Some(kept hand, rest of library) when the hand is kept.
    pub fn try_keep(&self, shuffled: &[usize], m: i32, rule: u8) -> Option<(Vec<usize>, Vec<usize>)> {
        let (seven, lib) = shuffled.split_at(7);
        let n = if m <= 1 { 7 } else { 8 - m };
        if !self.keep_rule(rule, seven, n) { return None; }
        let lands: Vec<usize> = seven.iter().copied().filter(|&c| self.cards.land[c]).collect();
        let mut rest: Vec<usize> = seven.iter().copied().filter(|&c| !self.cards.land[c]).collect();
        rest.sort_by(|a, b| self.prio(*b).cmp(&self.prio(*a)));      // stable, as sorted(..., reverse=True)
        let mut keep: Vec<usize> = lands.iter().take(3).copied().collect(); keep.extend(rest); keep.extend(lands.iter().skip(3));
        keep.truncate(n.max(0) as usize);
        Some((keep, lib.to_vec()))
    }
    pub fn mulligan(&self, deck: &[usize], rule: u8, rng: &mut Rng) -> (Vec<usize>, Vec<usize>, i32) {
        let mut m = 0;
        loop {
            let mut d = deck.to_vec(); rng.shuffle(&mut d);
            if let Some((h, l)) = self.try_keep(&d, m, rule) { return (h, l, m); }
            m += 1;
        }
    }
}

fn rnd(rng: &mut Rng) -> f64 { (rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64 }

/// (free, paid, missteps) and research/30's typed counts (o, w, h, a), zero without --typed
type Cell = (i32, i32, i32, i32, i32, i32, i32);
type Table = BTreeMap<(usize, u8), BTreeMap<Cell, u64>>;    // (0 poly / 1 necro, T) -> cell counts

/// `ans[t]`: Blue Farm opponents seen on our turn t, those holding a Proteus Staff answer card (bounce, or creature kill in the
/// pods with removal), those holding one or a tutor that can find one
struct Acc { tab: Table, unc: Vec<Table>, warned: Vec<Table>, ans: [[u64; 3]; 4], lav: [u64; 4] }
/// What one class of attempt faces on one turn, summed over the opponents.
#[derive(Default, Clone, Copy)]
struct Faced { free: i32, paid: i32, fstop: i32, pstop: i32, mis: i32, o: i32, w: i32, h: i32, a: i32, dsp: i32 }
impl Acc { fn new() -> Acc { Acc { tab: BTreeMap::new(), unc: vec![BTreeMap::new(); 3], warned: vec![BTreeMap::new(); 3], ans: [[0; 3]; 4], lav: [0; 4] } }
    fn merge(&mut self, o: Acc) {
        for (k, v) in o.tab { let e = self.tab.entry(k).or_default(); for (c, n) in v { *e.entry(c).or_default() += n; } }
        for (i, t) in o.unc.into_iter().enumerate() { for (k, v) in t { let e = self.unc[i].entry(k).or_default(); for (c, n) in v { *e.entry(c).or_default() += n; } } }
        for t in 0..4 { for j in 0..3 { self.ans[t][j] += o.ans[t][j]; } self.lav[t] += o.lav[t]; }
        for (i, t) in o.warned.into_iter().enumerate() { for (k, v) in t { let e = self.warned[i].entry(k).or_default(); for (c, n) in v { *e.entry(c).or_default() += n; } } }
    }
}

/// `pods(farms, removal, seed)` of scenarios.py. Trials run in chunks of 1000 on all cores, each chunk with its own stream.
pub fn pods(pod: &Pod, farms: usize, removal: bool, trials: usize, seed: u64) -> (Table, Vec<Table>, Vec<Table>, [[u64; 3]; 4], [u64; 4]) {
    let chunks = (trials + 999) / 1000;
    let accs: Vec<Acc> = (0..chunks).into_par_iter().map(|ci| {
        let mut rng = Rng::new(seed, ci as u64, 1);
        let mut rq = [Rng::new(seed, ci as u64, 2), Rng::new(seed, ci as u64, 3), Rng::new(seed, ci as u64, 4)];
        let mut rw = Rng::new(seed, ci as u64, 5);   // its own stream: the other tables are unchanged by the warned table
        // research/20_adversarial: the q draws of the classes added after the first twelve (their own streams, so the earlier
        // classes' tables stay byte for byte the same)
        let mut rq2 = [Rng::new(seed, ci as u64, 6), Rng::new(seed, ci as u64, 7), Rng::new(seed, ci as u64, 8)];
        let mut acc = Acc::new();
        let n = if ci + 1 == chunks { trials - ci * 1000 } else { 1000 };
        for _ in 0..n { one_trial(pod, farms, removal, &mut rng, &mut rq, &mut rq2, &mut rw, &mut acc); }
        acc
    }).collect();
    let mut total = Acc::new();
    for a in accs { total.merge(a); }
    (total.tab, total.unc, total.warned, total.ans, total.lav)
}

fn one_trial(pod: &Pod, farms: usize, removal: bool, rng: &mut Rng, rq: &mut [Rng; 3], rq2: &mut [Rng; 3], rw: &mut Rng, acc: &mut Acc) {
    let seat = rng.below(4);
    // (hand, library, seated before us, --field-extra: a commander that is not Blue Farm's)
    let opp: Vec<(Vec<usize>, Vec<usize>, bool, bool)> = if pod.tables.is_empty() {
        let mut pool = [0usize, 1, 2]; rng.shuffle(&mut pool);
        let seats = &pool[..farms];                                   // random.sample(range(3), farms)
        seats.iter().map(|&i| {
            let deck = &pod.decks[rng.below(pod.decks.len())];
            let (h, l, _) = pod.mulligan(deck, 1, rng);
            (h, l, i < seat, false)
        }).collect()
    } else { field_seats(pod, seat, rng) };
    let u = rnd(rng); let u2 = rnd(rng); let uc = rnd(rng); let blue_poly = rnd(rng) < BLUE_POLY;
    let uk = rnd(rng);
    let (com_rule, mis_rule) = KINDS.iter().find(|k| uk < k.0).map(|k| (k.1, k.2)).unwrap();
    let reanimate_free = !(0.076 <= uk && uk < 0.076 + REANIMATE);
    for t in 1..=3usize {
        let (mut free, mut paid, mut fstop, mut pstop) = ([0i32; 2], [0i32; 2], [0i32; 2], [0i32; 2]);
        let mut mis = 0i32;
        let mut tx = [(0i32, 0i32, 0i32, 0i32); 2];   // research/30, typed: (o, w, a, Dispel) of the tables "poly" and "necro"
        let mut fc = [Faced::default(); NCLS_T];
        let nc = ncls();
        let ty = typed();
        let mut lav = false;
        // research/18_overnight, Proteus Staff in play after a warned turn cycle, per variant: (free, free stops, live paid stops, missteps)
        let mut wv = [(0i32, 0i32, 0i32, 0i32); 3];
        let live = |rule: u8| -> i32 { match rule { 2 => 1, 0 => 0, _ => (uc < CREATURE[t]) as i32 } };
        for (hand, lib, before, early_cmdr) in &opp {
            let turns: i32 = if *before { t as i32 } else { t as i32 - 1 };
            let take = (turns + if turns >= 1 { EXTRA[t] as i32 } else { 0 }).max(0) as usize;
            let mut cards: Vec<usize> = hand.clone(); cards.extend(lib.iter().take(take));
            let cnt = |fl: u32| cards.iter().filter(|&&c| pod.f(c, fl)).count() as i32;
            let blue = cards.iter().filter(|&&c| pod.cards.blue[c] && !pod.f(c, F_PACT) && !(turns >= 1 && pod.f(c, F_REMORA))).count() as i32;
            let forces = cnt(F_FORCE).min(blue / 2);
            // Otawara still in hand (not needed as a land drop), when counted
            let other_lands = cards.iter().filter(|&&c| pod.cards.land[c] && !pod.f(c, F_OTA)).count() as i32;
            let ota_w = if OTAWARA.load(std::sync::atomic::Ordering::Relaxed) && cnt(F_OTA) > 0 && other_lands >= turns { 1 } else { 0 };
            // research/20_adversarial: on the attempt turn, only if they can pay the channel cost (OTAWARA_COST)
            let rocks = cards.iter().filter(|&&c| pod.cards.rock[c]).count() as i32;
            let ota = if ota_w == 1 && OTAWARA_COST.load(std::sync::atomic::Ordering::Relaxed) && !otawara_payable(other_lands, rocks, turns) { 0 } else { ota_w };
            let mut both = forces;
            for &c in &cards { if pod.f(c, F_PACT) && rnd(rng) < PACT_USED { both += 1; } }
            let trap = if u < THREE_SPELLS[t] { cnt(F_TRAP) } else { 0 };
            // research/28_field, --field-extra only (the flags and early_cmdr are never set without it): Daze when we have no
            // mana to spare, two-mana counterspells from the opponent's second turn, Fierce Guardianship / Deflecting Swat of a
            // commander that is not Blue Farm's from its second turn
            let (mut xfree, mut xpaid) = (0, 0);
            if pod.extra {
                for &c in &cards { if pod.f(c, F_DAZE) && rnd(rng) < DAZE_OPP { xfree += 1; } }
                if turns >= 2 { xpaid += cnt(F_CTR2); if *early_cmdr { xfree += cnt(F_CMDR); } }
            }
            // the class tables (2..): the same cards, each class with its own rule
            let silence_live = turns >= 1 && u2 < TWO_SPELLS[t];
            if ty && turns >= 2 && cards.iter().any(|&c| pod.flags2[c] & G_LAVINIA != 0) { lav = true; }
            let cnt2 = |fl: u32| cards.iter().filter(|&&c| pod.flags2[c] & fl != 0).count() as i32;
            for ci in 2..nc {
                let r = class_rule(ci);
                let f = &mut fc[ci];
                if ty {
                    // research/30: the typed counts (see TYPED); Otawara and Bowmasters stay in `paid` as before
                    if removal && r.removal && turns >= 1 { f.o += ota; if turns >= 2 { f.w += cnt(F_REM2); } }
                    if removal && !r.removal && turns >= 2 && (ci == 7 || ci == 12) { f.h += cnt(F_REM2); }
                    if turns >= 2 { f.a += cnt2(G_AGENT); }
                    if turns >= 1 { let d = cnt2(G_DISPEL); if ci == 4 || ci == 13 { f.paid += d; } else { f.dsp += d; } }
                }
                let lv = |rule: u8| -> i32 { match rule { 2 => 1, 0 => 0, _ => (uc < CREATURE[t]) as i32 } };
                // free counterspells (Force of Will / Negation, Pact) stop it if it can be countered; they fight over the
                // removal either way. Mindbreak Trap counters (exiles) spells only.
                f.free += both;
                if r.counter { f.free += trap + xfree; f.fstop += trap + xfree; f.paid += xpaid; }
                let mut spare = blue - 2 * forces;
                if r.counter && cnt(F_COMMANDEER) > 0 && spare >= 3 && lv(r.com) == 1 { spare -= 3; f.free += 1; f.fstop += 1; }
                if r.counter && cnt(F_MISDIR) > 0 && spare >= 2 && lv(r.mis) == 1 { spare -= 2; f.free += 1; f.fstop += 1; }
                if removal && r.removal && cnt(F_SNAPBACK) > 0 && spare >= 2 { f.free += 1; f.fstop += 1; }
                let ms = cnt(F_MISSTEP);
                if r.misstep { f.free += ms; } else { f.mis += ms; }   // a Misstep that counters the attempt itself is a free counterspell
                if turns >= 1 {
                    if r.counter {
                        let silence = if silence_live { cnt(F_SILENCE) } else { 0 };
                        f.paid += cards.iter().filter(|&&c| pod.flags[c] & r.paid != 0).count() as i32 + silence + if r.blast { cnt(F_RED) } else { 0 };
                        f.pstop += silence;
                    }
                    if removal && r.removal {
                        let rem = cnt(F_REM1) + ota + if turns >= 2 { cnt(F_REM2) } else { 0 };
                        f.paid += rem; f.pstop += rem;
                    }
                }
                if removal && r.removal { let rem = cnt(F_REMF); f.free += rem; f.fstop += rem; }
            }
            // The Staff was cast on our previous turn, so every opponent has had a turn since and can answer it: when we
            // activate (instant bounce or removal on Rograkh: the ability has no target), or on their own turn (the Staff
            // itself). Their free counterspells fight over the answer (ours can counter it). Bounce counts in every pod,
            // creature kill only in the pods with removal. A tutor that can find an answer in time is spent on one with
            // chance u; a paid answer is live with chance qw (they were warned, so they keep the mana open more often).
            {
                let spare = blue - 2 * forces;
                let free_ans = (if cnt(F_SNAPBACK) > 0 && spare >= 2 { 1 } else { 0 }) + if removal { cnt(F_WKF) } else { 0 };
                let paid_ans = cnt(F_WB) + ota_w + if removal { cnt(F_WK) + if turns >= 2 { cnt(F_REM2) } else { 0 } } else { 0 };
                let tutors = cnt(F_WT);
                acc.ans[t][0] += 1; acc.ans[t][1] += (free_ans + paid_ans > 0) as u64; acc.ans[t][2] += (free_ans + paid_ans + tutors > 0) as u64;
                for (vi, &(_, u, qw)) in WARN_VARIANTS.iter().enumerate() {
                    let tut = (0..tutors).filter(|_| rnd(rw) < u).count() as i32;
                    let live = (0..paid_ans + tut).filter(|_| rnd(rw) < qw).count() as i32;
                    let ms = cnt(F_MISSTEP);
                    let e = &mut wv[vi];
                    e.0 += both + free_ans; e.1 += free_ans; e.2 += live; e.3 += ms;
                }
            }
            both += trap; fstop[0] += trap; fstop[1] += trap;
            for w in 0..2 { free[w] += xfree; fstop[w] += xfree; paid[w] += xpaid; }
            free[0] += both; free[1] += both;
            let mut spare = blue - 2 * forces;
            if cnt(F_COMMANDEER) > 0 && spare >= 3 { spare -= 3; free[1] += 1; free[0] += live(com_rule); fstop[1] += 1; fstop[0] += live(com_rule); }
            if cnt(F_MISDIR) > 0 && spare >= 2 { spare -= 2; free[0] += live(mis_rule); fstop[0] += live(mis_rule); }
            if removal && cnt(F_SNAPBACK) > 0 && spare >= 2 && reanimate_free { spare -= 2; free[0] += 1; fstop[0] += 1; }
            let _ = spare;
            mis += cnt(F_MISSTEP);
            if turns >= 1 {
                let silence = if u2 < TWO_SPELLS[t] { cnt(F_SILENCE) } else { 0 };
                paid[0] += cnt(F_PAID_POLY) + silence; paid[1] += cnt(F_PAID_NECRO) + silence;
                if blue_poly { paid[0] += cnt(F_RED); }
                pstop[0] += silence; pstop[1] += silence;
                if removal {
                    let rem = cnt(F_REM1) + ota + if turns >= 2 { cnt(F_REM2) } else { 0 };
                    paid[0] += rem; pstop[0] += rem;
                }
            }
            if removal { let rem = cnt(F_REMF); free[0] += rem; fstop[0] += rem; }
            if ty {
                if removal && turns >= 1 { tx[0].0 += ota; if turns >= 2 { tx[0].1 += cnt(F_REM2); } }
                if turns >= 2 { tx[0].2 += cnt2(G_AGENT); tx[1].2 += cnt2(G_AGENT); }
                if turns >= 1 { tx[0].3 += cnt2(G_DISPEL); tx[1].3 += cnt2(G_DISPEL); }
            }
        }
        fc[0] = Faced { free: free[0], paid: paid[0], fstop: fstop[0], pstop: pstop[0], mis, o: tx[0].0, w: tx[0].1, h: 0, a: tx[0].2, dsp: tx[0].3 };
        fc[1] = Faced { free: free[1], paid: paid[1], fstop: fstop[1], pstop: pstop[1], mis, o: 0, w: 0, h: 0, a: tx[1].2, dsp: tx[1].3 };
        if ty {
            if lav { acc.lav[t] += 1; }
            // Dispel against an attempt that is not an instant: it counters one of our counterspells, so it counts only when
            // the opponents hold another stop
            for f in fc.iter_mut().take(nc) { if f.dsp > 0 && f.free + f.paid > 0 { f.paid += f.dsp; } }
        }
        for (w, f) in fc.iter().enumerate().take(nc) {
            let p = f.paid.min(4);
            let (o, ww) = if ty { let o = f.o.min(2).min(p); (o, f.w.min(2).min(p - o)) } else { (0, 0) };
            let key = if ty { (f.free.min(4), p, f.mis.min(3), o, ww, f.h.min(2), f.a.min(2)) } else { (f.free.min(4), p, f.mis.min(3), 0, 0, 0, 0) };
            *acc.tab.entry((w, t as u8)).or_default().entry(key).or_default() += 1;
        }
        for (vi, e) in wv.iter().enumerate() {
            let cell = if e.1 + e.2 > 0 { (e.0.min(4), e.2.min(4), e.3.min(3), 0, 0, 0, 0) } else { (0, 0, 0, 0, 0, 0, 0) };
            *acc.warned[vi].entry((0, t as u8)).or_default().entry(cell).or_default() += 1;
        }
        for (fi, f) in QF.iter().enumerate() {
            let q = (Q[t] * f).min(1.0);
            for (w, f) in fc.iter().enumerate().take(nc) {
                let r = if w < 12 { &mut rq[fi] } else { &mut rq2[fi] };
                let ls = (0..f.pstop).filter(|_| rnd(r) < q).count() as i32;
                let lc = (0..f.paid - f.pstop).filter(|_| rnd(r) < q).count() as i32;
                let cell = if f.fstop + ls > 0 { (f.free.min(4), (ls + lc).min(4), f.mis.min(3), 0, 0, 0, 0) } else { (0, 0, 0, 0, 0, 0, 0) };
                *acc.unc[fi].entry((w, t as u8)).or_default().entry(cell).or_default() += 1;
            }
        }
    }
}

/// research/28_field: one observed table, its three decks in a random order at the three seats around ours (`seat`, 0..3),
/// each with its mulligan (the same rule as Blue Farm's).
fn field_seats(pod: &Pod, seat: usize, rng: &mut Rng) -> Vec<(Vec<usize>, Vec<usize>, bool, bool)> {
    let tb = pod.tables[rng.below(pod.tables.len())];
    let mut ord = [0usize, 1, 2]; rng.shuffle(&mut ord);
    (0..3).map(|i| {
        let d = tb[ord[i]];
        let (h, l, _) = pod.mulligan(&pod.decks[d], 1, rng);
        (h, l, i < seat, pod.early_cmdr.get(d).copied().unwrap_or(false))
    }).collect()
}

fn table_json(t: &Table, trials: usize, ty: bool) -> Value {
    let mut o = Map::new();
    for (w, wn) in CLASS_KEYS.iter().enumerate().take(ncls()) {
        let mut m = Map::new();
        for tt in 1..=3u8 {
            let rows: Vec<Value> = t.get(&(w, tt)).map(|v| v.iter().map(|(c, n)| if ty { json!([c.0, c.1, c.2, *n as f64 / trials as f64, c.3, c.4, c.5, c.6]) }
                else { json!([c.0, c.1, c.2, *n as f64 / trials as f64]) }).collect()).unwrap_or_default();
            m.insert(tt.to_string(), Value::Array(rows));
        }
        o.insert(wn.to_string(), Value::Object(m));
    }
    Value::Object(o)
}

/// the five files scenarios.py writes (plus _qlow / _qhigh for the two removal pods with two or more Blue Farm decks)
pub fn scenarios(pod: &Pod, trials: usize, seed: u64) -> Vec<(String, Value)> {
    let mut out = vec![];
    // research/28_field: the field mode writes its one pod (three observed opponents, removal counted)
    let field_pods: [(&str, usize, bool); 1] = [(if pod.extra { "field_removal_x" } else { "field_removal" }, 3, true)];
    let bf_pods: [(&str, usize, bool); 5] = [("3farm", 3usize, false), ("3farm_removal", 3, true), ("2farm", 2, false), ("2farm_removal", 2, true), ("1farm_removal", 1, true)];
    let list: &[(&str, usize, bool)] = if pod.tables.is_empty() { &bf_pods } else { &field_pods };
    for &(name, farms, removal) in list {
        let (tab, unc, warned, ans, lav) = pods(pod, farms, removal, trials, seed);
        // research/18_overnight: the share of Blue Farm opponents holding an answer to a Proteus Staff in play on our turn t
        // (an answer card; an answer card or a tutor that can find one), before the chances u and qw of the warned table
        let ansj = { let mut m = Map::new(); for t in 1..=3usize { let a = ans[t]; let d = a[0].max(1) as f64;
            m.insert(t.to_string(), json!({"opponents": a[0], "answer": a[1] as f64 / d, "answer_or_tutor": a[2] as f64 / d})); } Value::Object(m) };
        // the warned Proteus Staff tables: rows [free, live paid, missteps, p] by turn (q already applied, as in pods_unc)
        let wj = |vi: usize| -> Value { let mut m = Map::new(); for tt in 1..=3u8 {
            let rows: Vec<Value> = warned[vi].get(&(0, tt)).map(|v| v.iter().map(|(c, n)| json!([c.0, c.1, c.2, *n as f64 / trials as f64])).collect()).unwrap_or_default();
            m.insert(tt.to_string(), Value::Array(rows)); } Value::Object(m) };
        let note = if pod.tables.is_empty() { format!("{} Blue Farm opponents of three{}, {} pods; written by research/10_opponents/scenarios.py (Rust port)", farms, if removal { ", creature removal counted" } else { "" }, trials) }
            else { format!("research/28_field: the three opponents of an observed TopDeck table ({} tables), creature removal counted{}, {} pods; rogsim-after scenarios --field", pod.tables.len(), if pod.extra { ", research/27's interaction groups mapped onto the flags (--field-extra)" } else { "" }, trials) };
        let q = |f: f64| -> Value { let mut m = Map::new(); for t in 1..=3usize { let v = if f == 1.0 { Q[t] } else { format!("{:.3}", Q[t] * f).parse().unwrap() }; m.insert(t.to_string(), json!(v)); } Value::Object(m) };
        let lavj = { let mut m = Map::new(); for t in 1..=3usize { m.insert(t.to_string(), json!(lav[t] as f64 / trials as f64)); } Value::Object(m) };
        let mk = |f: f64, ui: usize| -> Value {
            let mut v = json!({"q": q(f), "daze": 0.75, "answer": 0.5, "note": note, "pods": table_json(&tab, trials, typed()), "pods_unc": table_json(&unc[ui], trials, false),
                "staff_warned": wj(0), "staff_warned_low": wj(1), "staff_warned_high": wj(2), "staff_answer_share": ansj.clone()});
            if typed() { v["typed"] = json!(true); v["lavinia"] = lavj.clone(); }
            v
        };
        out.push((format!("scn_{}.json", name), mk(1.0, 0)));
        if removal && farms >= 2 {
            out.push((format!("scn_{}_qlow.json", name), mk(0.6, 1)));
            out.push((format!("scn_{}_qhigh.json", name), mk(1.4, 2)));
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------------
// research/21_exploration: the turn cycle after a resolved Necropotence.
//
// Necropotence cast on our turn t wins on our turn t + 1 (Borne Upon a Wind at the end step, or Final Fortune's extra turn).
// In between, every opponent has a turn (those seated after us their turn t, those before us their turn t + 1), and on the
// big turn they meet the line with what they hold then, warned: Necropotence on the table tells them what is coming.
// `necro_cycle` simulates the same opponents as `pods` (their lists, mulligans, cards seen by turn) on its own random streams
// (the attempt tables above are untouched) and writes, per our Necropotence turn t = 1, 2, 3:
//  - "race": the chance that an opponent wins in the turn cycle. An opponent attempts a win on its turn k when the cards it
//    has seen hold Thassa's Oracle and Demonic Consultation / Tainted Pact (or tutors for the missing ones: Vampiric, Imperial
//    Seal, Demonic, Gamble, Mystical for the Consultation only, ...) and its mana (lands in play, at most one a turn, plus its
//    fast mana) pays three plus the tutors; or Ad Nauseam with six mana. The attempt is fought by the other Blue Farm
//    opponents' answers (free counterspells; one-mana counterspells, red blasts, Mental Misstep and instant removal or bounce
//    for the Oracle, each live with chance qw) with its own free counterspells; our own cards are left out (a pessimism).
//  - "big": what the Blue Farm opponents hold on our big turn t + 1 against a line of many spells: free counterspells (Force
//    of Will / Negation, Pact of Negation as in the attempt tables, Mindbreak Trap always live, Commandeer and Misdirection when
//    they have the blue cards to spare), the one-mana answers (Swan Song, Flusterstorm, An Offer, Spell Pierce, Miscast, Dispel,
//    red blasts, Silence / Orim's Chant), each live with chance qw, and Mental Missteps. Rows [free, live paid, missteps, p].
// Variants of qw (the chance a paid answer has its mana open): low 0.5, central 0.75, high 1.0 (the warned-Staff values).
pub const CYCLE_VARIANTS: [(&str, f64); 4] = [("low", 0.5), ("central", 0.75), ("high", 1.0), ("harsh", 1.0)];
/// "harsh": as "high", and Fierce Guardianship / Deflecting Swat counted as free counterspells on the big turn from the
/// opponent's second turn on (Tymna taken to be out, as for Otawara's cost). The attempt tables never count them, so this
/// variant is harder on Necropotence than on the polymorph attempts: a bound, not a central case.
const HARSH: usize = 3;
/// cards an opponent has seen by its own turn k (k = 0..4): Tymna's and Rhystic Study's extra draws as the attempt tables
/// count them (EXTRA, one more for turn 4)
const EXTRA_K: [i32; 5] = [0, 0, 1, 2, 3];
const ORACLE: &str = "Thassa's Oracle";
const CONSULT: [&str; 2] = ["Demonic Consultation", "Tainted Pact"];
/// tutors that find either piece, with their mana cost (Imperial Seal is a sorcery that puts the card on top: it is taken
/// as cast the turn before, for one mana)
const RACE_TUTOR: [(&str, i32); 9] = [("Vampiric Tutor", 1), ("Imperial Seal", 1), ("Gamble", 1), ("Demonic Tutor", 2), ("Diabolic Intent", 2),
    ("Wishclaw Talisman", 3), ("Lim-Dûl's Vault", 2), ("Intuition", 3), ("Grim Tutor", 3)];
const RACE_TUTOR_INSTANT: [(&str, i32); 1] = [("Mystical Tutor", 1)];

/// per card of the pod: what the cycle model needs beyond the flags
struct CycleCards { oracle: Vec<bool>, consult: Vec<bool>, adnaus: Vec<bool>, tutor: Vec<i32>, itutor: Vec<i32>, dispel: Vec<bool> }
impl CycleCards {
    fn new(p: &Pod) -> CycleCards {
        let n = p.cards.names.len();
        let mut c = CycleCards { oracle: vec![false; n], consult: vec![false; n], adnaus: vec![false; n], tutor: vec![0; n], itutor: vec![0; n], dispel: vec![false; n] };
        for (i, nm) in p.cards.names.iter().enumerate() {
            c.oracle[i] = nm == ORACLE; c.consult[i] = CONSULT.contains(&nm.as_str()); c.adnaus[i] = nm == "Ad Nauseam"; c.dispel[i] = nm == "Dispel";
            if let Some(t) = RACE_TUTOR.iter().find(|t| t.0 == nm) { c.tutor[i] = t.1; }
            if let Some(t) = RACE_TUTOR_INSTANT.iter().find(|t| t.0 == nm) { c.itutor[i] = t.1; }
        }
        c
    }
}

/// One opponent's cards seen by its own turn `k`.
fn seen(hand: &[usize], lib: &[usize], k: i32) -> Vec<usize> {
    let take = (k + if k >= 1 { EXTRA_K[k.min(4) as usize] } else { 0 }).max(0) as usize;
    let mut v = hand.to_vec(); v.extend(lib.iter().take(take)); v
}

/// Does an opponent with these cards attempt a win on its turn k? (mana needed is paid from lands in play and fast mana)
pub fn race_attempt(oracle: bool, consult: bool, tutors: &[i32], itutors: &[i32], adnaus: bool, lands: i32, fast: i32, k: i32) -> bool {
    let mana = lands.min(k) + fast;
    if adnaus && mana >= 6 { return true; }
    let mut need = 3;
    let mut t: Vec<i32> = tutors.to_vec(); t.sort();
    let mut it: Vec<i32> = itutors.to_vec(); it.sort();
    let mut ti = 0;
    if !oracle { if ti < t.len() { need += t[ti]; ti += 1; } else { return false; } }
    if !consult {
        // the cheapest of a general tutor left and an instant tutor
        let g = t.get(ti).copied(); let m = it.first().copied();
        match (g, m) { (None, None) => return false, (Some(a), None) => need += a, (None, Some(b)) => need += b, (Some(a), Some(b)) => need += a.min(b) }
    }
    mana >= need
}

/// What an opponent holds against a spell: (free counterspells, paid answers, Mental Missteps), counted as `one_trial` does
/// (Pact of Negation with chance PACT_USED). `big`: against our big turn's line; else against another opponent's Oracle win.
fn holds(p: &Pod, cc: &CycleCards, cards: &[usize], big: bool, cmdr: bool, rng: &mut Rng) -> (i32, i32, i32) {
    let cnt = |fl: u32| cards.iter().filter(|&&c| p.f(c, fl)).count() as i32;
    let blue = cards.iter().filter(|&&c| p.cards.blue[c] && !p.f(c, F_PACT)).count() as i32;
    let forces = cnt(F_FORCE).min(blue / 2);
    let mut free = forces;
    for &c in cards { if p.f(c, F_PACT) && rnd(rng) < PACT_USED { free += 1; } }
    let mut spare = blue - 2 * forces;
    if cnt(F_COMMANDEER) > 0 && spare >= 3 { spare -= 3; free += 1; }
    let dispel = cards.iter().filter(|&&c| cc.dispel[c]).count() as i32;
    // research/28_field, --field-extra only: two-mana counterspells as paid answers, Daze as a free one when we have no mana to spare
    let one = cards.iter().filter(|&&c| p.flags[c] & ALL5 != 0).count() as i32 + cnt(F_CTR2);
    for &c in cards { if p.f(c, F_DAZE) && rnd(rng) < DAZE_OPP { free += 1; } }
    if big {
        free += cnt(F_TRAP);
        if cmdr { free += cnt(F_CMDR); }
        if cnt(F_MISDIR) > 0 && spare >= 2 { free += 1; }
        (free, one + dispel + cnt(F_RED) + cnt(F_SILENCE), cnt(F_MISSTEP))
    } else {
        // against Thassa's Oracle + Demonic Consultation: counterspells for either spell, Mental Misstep for the
        // Consultation, red blasts for the Oracle, instant removal or bounce for the Oracle with its trigger on the stack
        if cnt(F_SNAPBACK) > 0 && spare >= 2 { free += 1; }
        free += cnt(F_REMF);
        (free, one + dispel + cnt(F_RED) + cnt(F_MISSTEP) + cnt(F_REM1) + cnt(F_WB) + cnt(F_OTA), 0)
    }
}

/// race[variant][t], attempts[variant] = (attempts, wins) per opponent turn in the cycle, big[variant][t]: cell counts
pub struct Cycle { pub race: [[f64; 4]; 4], pub attempt_rate: [[f64; 6]; 4], pub big: Vec<[BTreeMap<Cell, u64>; 5]>, pub trials: usize, pub farms: usize }

/// The cycle tables for `farms` Blue Farm opponents (the rest of the pod is passive). Deterministic in `seed`.
pub fn necro_cycle(pod: &Pod, farms: usize, trials: usize, seed: u64) -> Cycle {
    let cc = CycleCards::new(pod);
    let chunks = (trials + 999) / 1000;
    let parts: Vec<([[f64; 4]; 4], [[f64; 6]; 4], Vec<[BTreeMap<Cell, u64>; 5]>)> = (0..chunks).into_par_iter().map(|ci| {
        let mut rng = Rng::new(seed ^ 0x6379_636C_65, ci as u64, 11);
        let mut rv = [Rng::new(seed ^ 0x6379_636C_65, ci as u64, 12), Rng::new(seed ^ 0x6379_636C_65, ci as u64, 13), Rng::new(seed ^ 0x6379_636C_65, ci as u64, 14), Rng::new(seed ^ 0x6379_636C_65, ci as u64, 15)];
        let mut race = [[0.0f64; 4]; 4]; let mut att = [[0.0f64; 6]; 4];
        let mut big: Vec<[BTreeMap<Cell, u64>; 5]> = (0..4).map(|_| Default::default()).collect();
        let n = if ci + 1 == chunks { trials - ci * 1000 } else { 1000 };
        for _ in 0..n {
            let seat = rng.below(4);
            // (hand, library, seated before us, place in the turn cycle that follows our turn: those after us first)
            let opp: Vec<(Vec<usize>, Vec<usize>, bool, usize)> = if pod.tables.is_empty() {
                let mut pool = [0usize, 1, 2]; rng.shuffle(&mut pool);
                pool[..farms].iter().map(|&i| {
                    let deck = &pod.decks[rng.below(pod.decks.len())];
                    let (h, l, _) = pod.mulligan(deck, 1, &mut rng);
                    (h, l, i < seat, if i >= seat { i - seat } else { i + 3 })
                }).collect()
            } else {
                // research/28_field: an observed table (its three decks, seats 0..2 around ours)
                field_seats(pod, seat, &mut rng).into_iter().enumerate().map(|(i, (h, l, b, _))| (h, l, b, if i >= seat { i - seat } else { i + 3 })).collect()
            };
            for t in 1..=3i32 {
                for (vi, &(_, qw)) in CYCLE_VARIANTS.iter().enumerate() {
                    let r = &mut rv[vi];
                    // the race: each opponent's turn in the cycle (k = t for those after us, t + 1 for those before us)
                    let mut lost = false;
                    for (h, l, before, pos) in opp.iter() {
                        let k = if *before { t + 1 } else { t };
                        let cards = seen(h, l, k);
                        let lands = cards.iter().filter(|&&c| pod.cards.land[c]).count() as i32;
                        let fast = cards.iter().filter(|&&c| pod.cards.fast[c]).count() as i32;
                        let tut: Vec<i32> = cards.iter().filter(|&&c| cc.tutor[c] > 0).map(|&c| cc.tutor[c]).collect();
                        let itu: Vec<i32> = cards.iter().filter(|&&c| cc.itutor[c] > 0).map(|&c| cc.itutor[c]).collect();
                        let go = race_attempt(cards.iter().any(|&c| cc.oracle[c]), cards.iter().any(|&c| cc.consult[c]), &tut, &itu, cards.iter().any(|&c| cc.adnaus[c]), lands, fast, k);
                        if !go { continue; }
                        att[vi][0] += 1.0;
                        // its protection: its own free counterspells; the defenders: the other Blue Farm opponents at that
                        // moment (one that has had its turn of this cycle already has seen that turn's cards)
                        let (own, _, _) = holds(pod, &cc, &cards, false, false, r);
                        let (mut f, mut pd) = (0, 0);
                        for (h2, l2, b2, p2) in opp.iter() {
                            if p2 == pos { continue; }
                            let kj = if *b2 { t + 1 } else { t } - if p2 < pos { 0 } else { 1 };
                            let c2 = seen(h2, l2, kj.max(0));
                            let (ff, pp, _) = holds(pod, &cc, &c2, false, false, r);
                            f += ff; pd += (0..pp).filter(|_| rnd(r) < qw).count() as i32;
                        }
                        if fight_n(own, 0, false, false, 0.75, f, pd, 0) >= 1.0 { lost = true; att[vi][1] += 1.0; }
                    }
                    if lost { race[vi][t as usize] += 1.0; }
                    // the big turn: our turn t + 1
                    let (mut f, mut pd, mut ms) = (0, 0, 0);
                    for (h, l, before, _) in &opp {
                        let k = if *before { t + 1 } else { t };
                        let cards = seen(h, l, k);
                        let (ff, pp, mm) = holds(pod, &cc, &cards, true, vi == HARSH && k >= 2, r);
                        f += ff; pd += (0..pp).filter(|_| rnd(r) < qw).count() as i32; ms += mm;
                    }
                    *big[vi][t as usize].entry((f.min(4), pd.min(4), ms.min(3), 0, 0, 0, 0)).or_default() += 1;
                }
            }
        }
        (race, att, big)
    }).collect();
    let mut race = [[0.0f64; 4]; 4]; let mut att = [[0.0f64; 6]; 4];
    let mut big: Vec<[BTreeMap<Cell, u64>; 5]> = (0..4).map(|_| Default::default()).collect();
    for (r, a, b) in parts {
        for v in 0..4 { for t in 0..4 { race[v][t] += r[v][t]; } for x in 0..6 { att[v][x] += a[v][x]; }
            for t in 0..5 { for (c, n) in &b[v][t] { *big[v][t].entry(*c).or_default() += n; } } }
    }
    for v in 0..4 { for t in 0..4 { race[v][t] /= trials as f64; } for x in 0..6 { att[v][x] /= (trials * 3 * farms.max(1)) as f64; } }
    Cycle { race, attempt_rate: att, big, trials, farms }
}

/// `fight` of the optimiser (src/bin/optimize.rs), the same rule: each of our counterspells answers one of theirs, the dearer
/// ones first, then Daze (it works with chance `daze`), then the one-mana ones, which their Missteps answer in turn.
pub fn fight_n(strong: i32, cheap: i32, misstep: bool, has_daze: bool, daze: f64, free: i32, paid: i32, mis: i32) -> f64 {
    let left = |d: i32| -> f64 {
        let k = free + paid - strong - d;
        if k <= 0 { return 1.0; }
        let own_mis = if misstep && (paid >= 1 || mis >= 1) { 1 } else { 0 };
        if k + mis <= cheap + own_mis { 1.0 } else { 0.0 }
    };
    if has_daze { daze * left(1) + (1.0 - daze) * left(0) } else { left(0) }
}
/// `stand` of the optimiser with Defense Grid (no Bauble): untouched, Grid stops everything; with chance `answer` an opponent
/// with a free counterspell counters the Grid itself.
pub fn stand_n(cell: u8, daze: f64, answer: f64, free: i32, paid: i32, mis: i32) -> f64 {
    let (s, c, m, d, g) = ((cell & 3) as i32, ((cell >> 2) & 3) as i32, cell & 16 != 0, cell & 32 != 0, cell & 128 != 0);
    if g { return if free >= 1 { answer * stand_n(cell & !128, daze, answer, free - 1, paid, mis) + (1.0 - answer) } else { 1.0 }; }
    fight_n(s, c, m, d, daze, free, paid, mis)
}

impl Cycle {
    pub fn to_json(&self, note: &str) -> Value {
        let mut o = Map::new();
        o.insert("note".into(), json!(note));
        o.insert("trials".into(), json!(self.trials));
        o.insert("daze".into(), json!(0.75)); o.insert("answer".into(), json!(0.5));
        for (vi, (name, qw)) in CYCLE_VARIANTS.iter().enumerate() {
            let mut v = Map::new();
            v.insert("qw".into(), json!(qw));
            let mut r = Map::new(); for t in 1..=3 { r.insert(t.to_string(), json!(self.race[vi][t])); } v.insert("race".into(), Value::Object(r));
            v.insert("attempts_per_opponent_turn".into(), json!(self.attempt_rate[vi][0]));
            v.insert("wins_per_opponent_turn".into(), json!(self.attempt_rate[vi][1]));
            let mut b = Map::new();
            for t in 1..=3usize {
                let rows: Vec<Value> = self.big[vi][t].iter().map(|(c, n)| json!([c.0, c.1, c.2, *n as f64 / self.trials as f64])).collect();
                b.insert(t.to_string(), Value::Array(rows));
            }
            v.insert("big".into(), Value::Object(b));
            o.insert(name.to_string(), Value::Object(v));
        }
        Value::Object(o)
    }
}

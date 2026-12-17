//! Dack Fayden, Helping Hand: a goldfish simulator for "how fast can the deck make {4}{W}{W}?"
//! (A port of the JavaScript `engine/sim_dack.js`, now in the git history; it plays exactly the same games for a given seed.)
//!
//! "Win" = the turn Dack can be cast from the command zone (six mana including two white; five with Pearl Medallion).
//! An exhaustive planner over known cards only, tutors as lazily bound wildcards, London mulligans, and a fallback that
//! scores candidate plays over every possible next draw.
//!
//! Mana pool (one counter per kind of mana):
//!   C  colourless                         W  white
//!   A  colourless, artifact spells only   (Mishra's Workshop)
//!   D  any colour, legendary spells only  (Great Hall of the Citadel, after paying {1})
//!   V  Cavern of Souls: colourless for anything, or white for Dack
//!   F  filter source (Abstergo, Talon Gates, Mycosynth Gardens, Prismatic Lens): colourless, or with {1} more it is white
//!   H  Great Hall of the Citadel: colourless, or with {1} more it is two D

mod engine;
mod game;
pub mod batch;

pub use engine::*;
pub use game::*;

use std::path::{Path, PathBuf};

// ---------------------------------------------------------------- card kinds
pub const T_LAND: u8 = 1;
pub const T_ART: u8 = 2;
pub const T_TOK: u8 = 4;
pub const T_WHITE: u8 = 8;
pub const T_BASIC: u8 = 16;

pub const PC: usize = 0;
pub const PW: usize = 1;
pub const PA: usize = 2;
pub const PD: usize = 3;
pub const PV: usize = 4;
pub const PF: usize = 5;
pub const PH: usize = 6;
pub const NP: usize = 7;

// lands
pub const PLAINS: u8 = 0;
pub const LANDW: u8 = 1;
pub const MDFC: u8 = 2;
pub const DEN: u8 = 3;
pub const TOMB: u8 = 4;
pub const CITY: u8 = 5;
pub const WORKSHOP: u8 = 6;
pub const VEIN: u8 = 7;
pub const FARM: u8 = 8;
pub const RUINS: u8 = 9;
pub const CAVERNS: u8 = 10;
pub const CAVERN: u8 = 11;
pub const GHALL: u8 = 12;
pub const SAGA: u8 = 13;
pub const FILTER: u8 = 14;
pub const GARDENS: u8 = 15;
pub const LANDC: u8 = 16;
pub const LAND0: u8 = 17;
// artifacts
pub const CHROME: u8 = 18;
pub const DIAMOND: u8 = 19;
pub const OPAL: u8 = 20;
pub const PETAL: u8 = 21;
pub const LED: u8 = 22;
pub const AMULET: u8 = 23;
pub const SOLRING: u8 = 24;
pub const VAULT: u8 = 25;
pub const KEY: u8 = 26;
pub const MAP: u8 = 27;
pub const ART1: u8 = 28;
pub const GRIM: u8 = 29;
pub const SIGNET: u8 = 30;
pub const LENS: u8 = 31;
pub const MEDALLION: u8 = 32;
pub const PURSE: u8 = 33;
pub const MOONKEY: u8 = 34;
pub const ART2: u8 = 35;
pub const BASALT: u8 = 36;
pub const TOOTH: u8 = 37;
pub const RELIC: u8 = 38;
pub const ARTX: u8 = 39;
// other spells
pub const TEZ: u8 = 40;
pub const ETUTOR: u8 = 41;
pub const KCMD: u8 = 42;
pub const WAIL: u8 = 43;
pub const SILENCE: u8 = 44;
pub const ABEY: u8 = 45;
pub const TITHE: u8 = 46;
pub const BLANK_W: u8 = 47;
pub const BLANK_C: u8 = 48;
// tokens and tutor wildcards
pub const TREASURE: u8 = 49;
pub const ELD: u8 = 50;
pub const W_AE: u8 = 51;
pub const W_MA: u8 = 52;
pub const W_LAND: u8 = 53;
pub const W_A1: u8 = 54;
pub const NK: usize = 55;

pub const KN: [&str; NK] = [
    "PLAINS", "LANDW", "MDFC", "DEN", "TOMB", "CITY", "WORKSHOP", "VEIN", "FARM", "RUINS", "CAVERNS", "CAVERN", "GHALL", "SAGA",
    "FILTER", "GARDENS", "LANDC", "LAND0", "CHROME", "DIAMOND", "OPAL", "PETAL", "LED", "AMULET", "SOLRING", "VAULT", "KEY", "MAP",
    "ART1", "GRIM", "SIGNET", "LENS", "MEDALLION", "PURSE", "MOONKEY", "ART2", "BASALT", "TOOTH", "RELIC", "ARTX", "TEZ", "ETUTOR",
    "KCMD", "WAIL", "SILENCE", "ABEY", "TITHE", "BLANK_W", "BLANK_C", "TREASURE", "ELD", "W_AE", "W_MA", "W_LAND", "W_A1",
];
const L: u8 = T_LAND;
const A: u8 = T_ART;
pub const KT: [u8; NK] = [
    L | T_BASIC, L, T_WHITE, L | A, L, L, L, L, L, L, L, L, L, L, L, L, L, L, // lands
    A, A, A, A, A, A, A, A, A, A, A, A, A, A, A, A, A, A, A, A, A, A, // artifacts
    0, T_WHITE, 0, 0, T_WHITE, T_WHITE, T_WHITE, T_WHITE, 0, // other spells
    A | T_TOK, T_TOK, 0, 0, 0, 0, // tokens, wildcards
];
pub const KG: [i32; NK] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // lands
    0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 3, 3, 3, 0, // CHROME..ARTX
    3, 0, 0, 0, 0, 0, 0, 0, 0, // TEZ..BLANK_C
    0, 0, 0, 0, 0, 0,
];
#[inline]
pub fn kt(k: u8) -> u8 { KT[k as usize] }
#[inline]
pub fn is_wild(k: i32) -> bool { k >= W_AE as i32 }
/// Kind id from its key name (the JS `KID` table).
pub fn kid(key: &str) -> Option<u8> { KN.iter().position(|&k| k == key).map(|i| i as u8) }

pub const NAME2KEY: &[(&str, &str)] = &[
    ("Snow-Covered Plains", "PLAINS"), ("Eiganjo, Seat of the Empire", "LANDW"), ("Emeria's Call", "MDFC"), ("Razorgrass Ambush", "MDFC"), ("Ancient Den", "DEN"),
    ("Ancient Tomb", "TOMB"), ("City of Traitors", "CITY"), ("Mishra's Workshop", "WORKSHOP"), ("Crystal Vein", "VEIN"), ("Remote Farm", "FARM"), ("Ruins of Trokair", "RUINS"),
    ("Gemstone Caverns", "CAVERNS"), ("Cavern of Souls", "CAVERN"), ("Great Hall of the Citadel", "GHALL"), ("Urza's Saga", "SAGA"),
    ("Abstergo Entertainment", "FILTER"), ("Talon Gates of Madara", "FILTER"), ("The Mycosynth Gardens", "GARDENS"),
    ("Blast Zone", "LANDC"), ("Command Beacon", "LANDC"), ("Emergence Zone", "LANDC"), ("Fomori Vault", "LANDC"), ("Homeward Path", "LANDC"), ("Inventors' Fair", "LANDC"),
    ("Mouth of Ronom", "LANDC"), ("Urza's Cave", "LANDC"), ("The Tabernacle at Pendrell Vale", "LAND0"),
    ("Chrome Mox", "CHROME"), ("Mox Diamond", "DIAMOND"), ("Mox Opal", "OPAL"), ("Lotus Petal", "PETAL"), ("Lion's Eye Diamond", "LED"), ("Jeweled Amulet", "AMULET"),
    ("Sol Ring", "SOLRING"), ("Mana Vault", "VAULT"), ("Manifold Key", "KEY"), ("Voltaic Key", "KEY"), ("Expedition Map", "MAP"), ("Brainstone", "ART1"),
    ("Grim Monolith", "GRIM"), ("Arcane Signet", "SIGNET"), ("Prismatic Lens", "LENS"), ("Pearl Medallion", "MEDALLION"), ("Bucknard's Everfull Purse", "PURSE"),
    ("Moonsilver Key", "MOONKEY"), ("Cursed Totem", "ART2"), ("Defense Grid", "ART2"), ("Disruptor Flute", "ART2"),
    ("Basalt Monolith", "BASALT"), ("Tooth of Ramos", "TOOTH"), ("Coalition Relic", "RELIC"),
    // never cast in a goldfish: tax effects that hurt us, or no use for mana
    ("Sphere of Resistance", "ARTX"), ("Trinisphere", "ARTX"), ("Void Mirror", "ARTX"), ("Vexing Bauble", "ARTX"), ("Portable Hole", "ARTX"), ("Roaming Throne", "ARTX"),
    ("Tezzeret, Cruel Captain", "TEZ"), ("Enlightened Tutor", "ETUTOR"), ("Kozilek's Command", "KCMD"), ("Warping Wail", "WAIL"),
    ("Silence", "SILENCE"), ("Orim's Chant", "SILENCE"), ("Abeyance", "ABEY"), ("Mana Tithe", "TITHE"), ("Super State", "BLANK_C"),
];
pub fn name2key(name: &str) -> Option<&'static str> { NAME2KEY.iter().find(|(n, _)| *n == name).map(|(_, k)| *k) }

/// What each tutor wildcard can find, best first.
pub fn wt(w: u8) -> &'static [u8] {
    match w {
        W_AE => &[VAULT, GRIM, LED, SOLRING, BASALT, KEY, PETAL, OPAL, CHROME, DIAMOND, MEDALLION, SIGNET, RELIC, TOOTH, LENS, AMULET, PURSE, MOONKEY, MAP, DEN, SAGA],
        W_MA => &[VAULT, GRIM, LED, SOLRING, BASALT, PETAL, OPAL, CHROME, DIAMOND, SIGNET, RELIC, TOOTH, LENS, AMULET, PLAINS, DEN],
        W_LAND => &[TOMB, CITY, WORKSHOP, GARDENS, SAGA, PLAINS, LANDW, DEN, CAVERN, GHALL, VEIN, FARM, RUINS, FILTER, CAVERNS, LANDC],
        W_A1 => &[VAULT, LED, SOLRING, PETAL, KEY, OPAL, CHROME, DIAMOND, AMULET, MAP, DEN],
        _ => panic!("wt: {} is not a wildcard", w),
    }
}
pub const SAGA_FETCH: [u8; 9] = [VAULT, LED, SOLRING, PETAL, KEY, OPAL, CHROME, DIAMOND, AMULET];
pub const LAND_ORDER: [u8; 18] = [FARM, RUINS, SAGA, WORKSHOP, TOMB, PLAINS, LANDW, MDFC, DEN, CAVERN, GHALL, GARDENS, FILTER, LANDC, CAVERNS, VEIN, CITY, LAND0];
pub const ROCK_ORDER: [u8; 16] = [VAULT, SOLRING, GRIM, KEY, MEDALLION, SIGNET, RELIC, BASALT, LENS, TOOTH, PURSE, MOONKEY, TEZ, MAP, ART1, ART2];
const fn rank_of(order: &[u8]) -> [i8; NK] {
    let mut r = [99i8; NK];
    let mut i = 0;
    while i < order.len() { r[order[i] as usize] = i as i8; i += 1; }
    r
}
pub const LAND_RANK: [i8; NK] = rank_of(&LAND_ORDER);
pub const ROCK_RANK: [i8; NK] = rank_of(&ROCK_ORDER);
const fn forced_free() -> [bool; NK] {
    let mut r = [false; NK];
    r[PETAL as usize] = true; r[LED as usize] = true; r[OPAL as usize] = true; r[AMULET as usize] = true;
    r
}
pub const FORCED_FREE: [bool; NK] = forced_free();
const fn keep_pri() -> [i16; NK] {
    let mut r = [10i16; NK];
    const G: [(&[u8], i16); 8] = [
        (&[VAULT, GRIM, LED, SOLRING, TOMB, CITY, WORKSHOP], 90),
        (&[PETAL, CHROME, DIAMOND, OPAL, KEY, BASALT, ETUTOR, SAGA], 75),
        (&[PLAINS, LANDW, MDFC, DEN, CAVERN, GHALL, FARM, SIGNET, MEDALLION, RELIC], 65),
        (&[VEIN, RUINS, FILTER, GARDENS, LANDC, CAVERNS, TOOTH, LENS, AMULET, PURSE, MOONKEY, TEZ], 55),
        (&[MAP, KCMD, WAIL], 35),
        (&[SILENCE, ABEY, TITHE], 20),
        (&[ART1, ART2], 12),
        (&[], 0),
    ];
    let mut g = 0;
    while g < G.len() {
        let (ks, v) = G[g];
        let mut i = 0;
        while i < ks.len() { r[ks[i] as usize] = v; i += 1; }
        g += 1;
    }
    r
}
pub const KEEP_PRI: [i16; NK] = keep_pri();

// ---------------------------------------------------------------- config
/// The JS `DEFAULT_CFG`.
#[derive(Clone, Debug)]
pub struct Cfg {
    /// last turn we care about
    pub max_turn: i32,
    /// mulligan until the hand itself guarantees Dack by this turn
    pub keep_turn: i32,
    /// never go below this many cards
    pub floor: i32,
    /// accept a guaranteed turn-3 hand once the hand size is <= this (0 = never, 7 = always)
    pub t3at: i32,
    /// the first seven is kept only if it guarantees turn 2 (the free mulligan is spent looking for one)
    pub t2first: bool,
    /// keep every opening seven
    pub no_mull: bool,
    /// sampled futures used to propose candidate plays when there is no guaranteed line
    pub k: i32,
    /// value of turn 3 relative to turn 2 in those decisions
    pub v_t3: f64,
    /// chance of being the starting player (Gemstone Caverns)
    pub p_first: f64,
    pub max_nodes: f64,
}
impl Default for Cfg {
    fn default() -> Self {
        Cfg { max_turn: 3, keep_turn: 2, floor: 3, t3at: 4, t2first: false, no_mull: false, k: 8, v_t3: 0.6, p_first: 0.25, max_nodes: 150000.0 }
    }
}
/// The JS config keys, in `DEFAULT_CFG` order.
pub const CFG_KEYS: [&str; 10] = ["maxTurn", "keepTurn", "floor", "t3at", "t2first", "noMull", "K", "vT3", "pFirst", "maxNodes"];
impl Cfg {
    /// Set a key by its JS name the way the CLI does (`+value` for numbers, `value === 'true'` for booleans).
    /// Returns false for an unknown key.
    pub fn set(&mut self, key: &str, val: &str) -> bool {
        let num = || js_number(val);
        match key {
            "maxTurn" => self.max_turn = num() as i32,
            "keepTurn" => self.keep_turn = num() as i32,
            "floor" => self.floor = num() as i32,
            "t3at" => self.t3at = num() as i32,
            "t2first" => self.t2first = val == "true",
            "noMull" => self.no_mull = val == "true",
            "K" => self.k = num() as i32,
            "vT3" => self.v_t3 = num(),
            "pFirst" => self.p_first = num(),
            "maxNodes" => self.max_nodes = num(),
            _ => return false,
        }
        true
    }
}
/// JS unary plus on a command-line string (decimal numbers; NaN otherwise).
pub fn js_number(v: &str) -> f64 {
    let t = v.trim();
    if t.is_empty() { return 0.0; }
    if t == "true" || t == "false" { return f64::NAN; }
    t.parse::<f64>().unwrap_or(f64::NAN)
}

// ---------------------------------------------------------------- files
/// The repository root: walk up from the executable and from the current directory until a folder holds both
/// `Cargo.toml` and `data/`; fall back to the crate's own directory. The environment variable `ROGSIM_ROOT`, when
/// set, wins.
pub fn find_root() -> PathBuf {
    if let Some(r) = std::env::var_os("ROGSIM_ROOT") { if !r.is_empty() { return PathBuf::from(r); } }
    let ok = |d: &Path| d.join("Cargo.toml").is_file() && d.join("data").is_dir();
    let mut starts: Vec<PathBuf> = Vec::new();
    if let Ok(e) = std::env::current_exe() { if let Some(p) = e.parent() { starts.push(p.to_path_buf()); } }
    if let Ok(c) = std::env::current_dir() { starts.push(c); }
    for s in starts {
        let mut d: Option<&Path> = Some(&s);
        while let Some(p) = d {
            if ok(p) { return p.to_path_buf(); }
            d = p.parent();
        }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// One card of `data/cards_dack.json` (only the fields the deck loader reads).
#[derive(Clone, Debug)]
pub struct CardInfo {
    pub type_line: String,
    pub colors: Vec<String>,
}
pub type CardDb = std::collections::HashMap<String, CardInfo>;

pub fn load_cards_from(root: &Path) -> CardDb {
    let f = root.join("data").join("cards_dack.json");
    let txt = std::fs::read_to_string(&f).unwrap_or_else(|e| panic!("cannot read {}: {}", f.display(), e));
    let v: serde_json::Value = serde_json::from_str(&txt).expect("cards_dack.json is not valid JSON");
    let mut db = CardDb::new();
    for (name, info) in v.as_object().expect("cards_dack.json: expected an object") {
        let type_line = info.get("type_line").and_then(|x| x.as_str()).unwrap_or("").to_string();
        let colors = info.get("colors").and_then(|x| x.as_array()).map(|a| a.iter().filter_map(|c| c.as_str().map(String::from)).collect()).unwrap_or_default();
        db.insert(name.clone(), CardInfo { type_line, colors });
    }
    db
}
pub fn load_cards() -> CardDb { load_cards_from(&find_root()) }

#[derive(Clone, Debug)]
pub struct Deck {
    pub file: PathBuf,
    pub cards: Vec<u8>,
    pub names: Vec<String>,
    pub commanders: Vec<String>,
}
pub fn load_deck(file: &Path, card_db: &CardDb) -> Deck {
    let txt = std::fs::read_to_string(file).unwrap_or_else(|e| panic!("cannot read {}: {}", file.display(), e));
    let re_cmd = regex::Regex::new(r"(?i)^~~\s*Commanders").unwrap();
    let re_main = regex::Regex::new(r"(?i)^~~\s*Mainboard").unwrap();
    let re_line = regex::Regex::new(r"^(\d+)\s+(.+?)\s*$").unwrap();
    let mut section_cmd = false;
    let (mut cards, mut names, mut commanders) = (Vec::new(), Vec::new(), Vec::new());
    for line in txt.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if re_cmd.is_match(line) { section_cmd = true; continue; }
        if re_main.is_match(line) { section_cmd = false; continue; }
        let Some(m) = re_line.captures(line) else { continue };
        let name = m[2].split(" // ").next().unwrap().to_string();
        if section_cmd { commanders.push(name); continue; }
        let info = card_db.get(&name).unwrap_or_else(|| panic!("Unknown card: {}", name));
        let key = match name2key(&name) {
            Some(k) => k,
            None => {
                let tl = info.type_line.split(" // ").next().unwrap();
                if tl.contains("Land") { panic!("Unmapped land: {}", name); }
                if tl.contains("Artifact") { panic!("Unmapped artifact: {}", name); }
                if info.colors.iter().any(|c| c == "W") { "BLANK_W" } else { "BLANK_C" }
            }
        };
        let id = kid(key).unwrap();
        let n = js_number(&m[1]) as usize;
        for _ in 0..n { cards.push(id); names.push(name.clone()); }
    }
    Deck { file: file.to_path_buf(), cards, names, commanders }
}
/// `decks/dack.txt` with `data/cards_dack.json`, from the repository root.
pub fn load_default_deck() -> Deck {
    let root = find_root();
    load_deck(&root.join("decks").join("dack.txt"), &load_cards_from(&root))
}

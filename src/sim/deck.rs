//! Decks, card data, what each card is to the simulator, and how game logs name things.
use super::*;
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

pub type CardDb = Map<String, Value>;

/// The four cards that change the target of a spell (see `Deck::for_cfg`, --redirectStops)
pub const REDIRECTS: [&str; 4] = ["Deflecting Swat", "Misdirection", "Redirect Lightning", "Ricochet Trap"];

#[derive(Clone, Debug, Default)]
pub struct Deck {
    pub file: Option<PathBuf>,
    pub cards: Vec<u8>,
    pub names: Vec<String>,
    pub commanders: Vec<String>,
}
impl Deck {
    /// The deck as a game with these settings plays it. With --breachWin off, the natural Underworld Breach win is not
    /// modelled, and Underworld Breach, Brain Freeze, Mnemonic Betrayal and Praetor's Grasp are blanks of their colour,
    /// exactly as before they were named.
    ///
    /// With --redirectStops false, Deflecting Swat, Misdirection, Redirect Lightning and Ricochet Trap are blanks of their
    /// colour (still blue cards to pitch, still cards for Chrome Mox): none of them is counted as an answer to anything.
    pub fn for_cfg(mut self, cfg: &Cfg) -> Deck {
        if !cfg.breach_win {
            for k in self.cards.iter_mut() {
                if *k == BREACH || *k == BFREEZE || *k == BETRAYAL || *k == GRASP { *k = BLANK0 + KM[*k as usize]; }
            }
        }
        // research/30_engine_fixes: Redirect Lightning and Scheming Symmetry are a red blast and Imperial Seal unless --splitKinds
        if !cfg.split_kinds {
            for k in self.cards.iter_mut() { if *k == REDIRL { *k = BLAST_R; } else if *k == SYMM { *k = SEAL; } }
        }
        if !cfg.redirect_stops {
            for (i, k) in self.cards.iter_mut().enumerate() {
                if self.names.get(i).is_some_and(|n| REDIRECTS.contains(&n.as_str())) { *k = BLANK0 + KM[*k as usize]; }
            }
        }
        self
    }
}

/// The repository folder (the one holding data/ and decks/): found from the current directory or the program's own
/// location, so the tools work from anywhere inside the checkout.
pub fn repo_root() -> PathBuf {
    let good = |p: &Path| p.join("data").join("cards.json").exists() && p.join("decks").is_dir();
    let mut starts: Vec<PathBuf> = Vec::new();
    if let Ok(d) = std::env::current_dir() { starts.push(d); }
    if let Ok(e) = std::env::current_exe() { if let Some(d) = e.parent() { starts.push(d.to_path_buf()); } }
    for s in starts {
        let mut p: Option<&Path> = Some(&s);
        while let Some(d) = p {
            if good(d) { return d.to_path_buf(); }
            p = d.parent();
        }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

pub fn load_cards() -> CardDb {
    let p = repo_root().join("data").join("cards.json");
    let txt = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    match serde_json::from_str(&txt).expect("cards.json") { Value::Object(m) => m, _ => panic!("cards.json is not an object") }
}

static RE_CMD: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"(?i)^~~\s*Commanders").unwrap());
static RE_MAIN: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"(?i)^~~\s*Mainboard").unwrap());
static RE_LINE: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"^(\d+)\s+(.+?)\s*$").unwrap());

/// One line of a list: (count, name) for "4 Dark Ritual".
pub fn list_line(line: &str) -> Option<(usize, String)> {
    let m = RE_LINE.captures(line)?;
    Some((m[1].parse().unwrap_or(0), m[2].to_string()))
}
pub fn is_cmd_header(line: &str) -> bool { RE_CMD.is_match(line) }
pub fn is_main_header(line: &str) -> bool { RE_MAIN.is_match(line) }

pub fn load_deck(file: &Path, db: &CardDb) -> Result<Deck, String> {
    let txt = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let mut section_cmd = false;
    let mut deck = Deck { file: Some(file.to_path_buf()), ..Default::default() };
    for line in txt.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if is_cmd_header(line) { section_cmd = true; continue; }
        if is_main_header(line) { section_cmd = false; continue; }
        let Some((n, name)) = list_line(line) else { continue };
        let name = name.split(" // ").next().unwrap().to_string();
        if section_cmd { deck.commanders.push(name); continue; }
        // "#KIND" (for example #BLANK_0, a card that does nothing) is a card of that simulator kind, as in optimize
        let id = if let Some(k) = name.strip_prefix('#') { kid(k).ok_or_else(|| format!("Unknown kind: {name}"))? } else {
            let info = db.get(&name).ok_or_else(|| format!("Unknown card: {name}"))?;
            let key = classify(&name, info).key;
            kid(&key).ok_or_else(|| format!("no kind {key}"))?
        };
        for _ in 0..n { deck.cards.push(id); deck.names.push(name.clone()); }
    }
    Ok(deck)
}
/// A deck from a plain list of card names (one entry per copy), in that order.
pub fn deck_from_names(list: &[String], db: &CardDb) -> Result<Deck, String> {
    let mut deck = Deck::default();
    for name in list {
        let info = db.get(name).ok_or_else(|| format!("Unknown card: {name}"))?;
        let key = classify(name, info).key;
        deck.cards.push(kid(&key).ok_or_else(|| format!("no kind {key}"))?);
        deck.names.push(name.clone());
    }
    Ok(deck)
}

fn s_field<'v>(info: &'v Value, k: &str) -> &'v str { info.get(k).and_then(|v| v.as_str()).unwrap_or("") }
fn colour_mask(list: Option<&Value>) -> u8 {
    let mut m = 0;
    if let Some(Value::Array(a)) = list {
        for c in a { match c.as_str() { Some("U") => m |= U, Some("B") => m |= B, Some("R") => m |= R, _ => {} } }
    }
    m
}

static RE_TAP: LazyLock<fancy_regex::Regex> = LazyLock::new(|| fancy_regex::Regex::new(r"(?:^|\n|\()\{T\}(?:, (?!Sacrifice)[^{}:\n]*)?: Add ([^.\n]*)\.").unwrap());
static RE_ANYCOL: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"any (one )?(color|type)|any combination").unwrap());
static RE_SYM: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"\{[WUBRGC]\}").unwrap());
static RE_TAPPED: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"enters (the battlefield )?tapped").unwrap());
static RE_UNLESS: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"unless|you may pay|If you don't").unwrap());
static RE_LAND: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"\bLand\b").unwrap());
static RE_ROCKCOST: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"^\{([123])\}$").unwrap());

/// The mana a permanent's own "{T}: Add ..." lines give for free: (mask, n) (n = most mana from one line), or None
/// when there is no such line.
pub fn tap_mana(text: &str) -> Option<(u8, i32)> {
    let mut mask: i32 = -1;
    let mut n = 0;
    for m in RE_TAP.captures_iter(text) {
        let Ok(m) = m else { break };
        let add = m.get(1).map_or("", |x| x.as_str());
        if mask < 0 { mask = 0; }
        if RE_ANYCOL.is_match(add) { mask = 7; n = n.max(1); continue; }
        let syms: Vec<&str> = RE_SYM.find_iter(add).map(|x| x.as_str()).collect();
        for y in &syms { mask |= match *y { "{U}" => U, "{B}" => B, "{R}" => R, _ => 0 } as i32; }
        n = n.max(if add.contains(" or ") { 1 } else { syms.len() as i32 });
    }
    if mask < 0 { None } else { Some((mask as u8, n.max(1))) }
}

const LAND_BY_MASK: [&str; 8] = ["LAND_C", "LAND_U", "LAND_B", "LANDG_UB", "LAND_R", "LANDG_UR", "LANDG_BR", "RAINBOW"];

/// What a card is to the simulator.
///   how "named" - modelled by name;  "auto" - a land or mana rock worked out from its rules text (note says as what);
///   "blank" - not modelled: it takes up a slot and keeps its colour (Chrome Mox, Force of Will), nothing else.
#[derive(Clone, Debug, PartialEq)]
pub struct Class { pub key: String, pub how: &'static str, pub note: String }

pub fn classify(name: &str, info: &Value) -> Class {
    if let Some(&(_, named)) = NAME2KEY.iter().find(|(n, _)| *n == name) {
        return Class { key: named.to_string(), how: if named == "BLANK_ART" || named == "REMORA" || named == "RHYSTIC" { "blank" } else { "named" }, note: String::new() };
    }
    // lands whose coloured mana is limited (charge counters, a counter on Crosis's Catacombs' return, Undiscovered
    // Paradise returning to hand) are taken as colourless lands
    if name == "Tendo Ice Bridge" || name == "Crosis's Catacombs" || name == "Undiscovered Paradise" {
        return Class { key: "LAND_C".into(), how: "auto", note: "taken as a land that taps for one colourless mana (its coloured mana is limited or has a cost, not modelled)".into() };
    }
    let tl = s_field(info, "type_line");
    let text = s_field(info, "oracle_text");
    let cols = |m: u8| -> String {
        if m == 7 { "any colour".into() } else if m != 0 {
            [if m & U != 0 { "U" } else { "" }, if m & B != 0 { "B" } else { "" }, if m & R != 0 { "R" } else { "" }].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join("/")
        } else { "colourless".into() }
    };
    if RE_LAND.is_match(tl) {
        let mut tm = tap_mana(text);
        if tm.is_none() { // no tap line of its own: basic land types, else whatever Scryfall says it can make
            let mut mask = (if tl.contains("Island") { U } else { 0 }) | (if tl.contains("Swamp") { B } else { 0 }) | (if tl.contains("Mountain") { R } else { 0 });
            let produced = info.get("produced_mana").and_then(|v| v.as_array()).filter(|a| !a.is_empty());
            if mask == 0 && produced.is_some() {
                for c in produced.unwrap() { mask |= match c.as_str() { Some("U") => U, Some("B") => B, Some("R") => R, _ => 0 }; }
                tm = Some((mask, 1));
            } else if mask != 0 || tl.contains("Plains") || tl.contains("Forest") { tm = Some((mask, 1)); }
        }
        let Some((mask, _)) = tm else {
            return Class { key: "LAND_NIL".into(), how: "auto", note: "a land that makes no mana (what it does is not modelled)".into() };
        };
        let tapped = RE_TAPPED.is_match(text) && !RE_UNLESS.is_match(text);
        let typed = |a: &str, b: &str| tl.contains(a) && tl.contains(b);
        let key = if tapped {
            if mask == 3 && typed("Island", "Swamp") { "ISLT_UB".to_string() } else if mask == 5 && typed("Island", "Mountain") { "ISLT_UR".to_string() } else { format!("LANDT_{mask}") }
        } else if mask == 3 && typed("Island", "Swamp") { "DUAL_UB".into() }
        else if mask == 6 && typed("Swamp", "Mountain") { "DUAL_BR".into() }
        else if mask == 5 && typed("Island", "Mountain") { "DUAL_UR".into() }
        else { LAND_BY_MASK[mask as usize].into() };
        return Class { key, how: "auto", note: format!("a land that {}taps for one {} mana", if tapped { "enters tapped and " } else { "" }, cols(mask)) };
    }
    if tl.contains("Artifact") {
        let cost = RE_ROCKCOST.captures(s_field(info, "mana_cost")).map(|c| c[1].to_string());
        let tm = if tl.contains("Creature") { None } else { tap_mana(text) };
        if let (Some(cost), Some((m, _))) = (&cost, tm) {
            if !RE_TAPPED.is_match(text) {
                return Class { key: format!("ROCK_{cost}_{m}"), how: "auto", note: format!("a {cost}-mana rock that taps for one {} mana", cols(m)) };
            }
        }
        return Class { key: "BLANK_ART".into(), how: "blank", note: String::new() };
    }
    let mask = colour_mask(info.get("colors"));
    Class { key: format!("BLANK_{mask}"), how: "blank", note: String::new() }
}

/// Readable names for card kinds, as a deck plays them. Several cards can share a kind (the simulator does not tell
/// Command Tower from City of Brass), so a kind with two or three cards is "A or B", and one with more gets a general name.
#[derive(Clone, Default)]
pub struct Namer { by: Option<Vec<Vec<String>>> }
impl Namer {
    /// Kind keys as they are (KN), as plain runs print them.
    pub fn raw() -> Namer { Namer { by: None } }
    pub fn for_deck(deck: &Deck) -> Namer {
        let mut by: Vec<Vec<String>> = vec![Vec::new(); NK];
        for (i, &k) in deck.cards.iter().enumerate() {
            let a = &mut by[k as usize];
            if !a.contains(&deck.names[i]) { a.push(deck.names[i].clone()); }
        }
        Namer { by: Some(by) }
    }
    pub fn name(&self, k: i32) -> String {
        if k < 0 || k as usize >= NK { return "undefined".into(); }
        let key = KN[k as usize];
        let Some(by) = &self.by else { return key.to_string() };
        let a = &by[k as usize];
        if a.len() == 1 { return a[0].clone(); }
        if a.len() > 1 && a.len() <= 3 { return a.join(" or "); }
        if let Some(&(_, g)) = GENERIC_NAME.iter().find(|(n, _)| *n == key) { return g.to_string(); }
        if key.starts_with("BLANK_") { return format!("a {} card that is not simulated", COLOUR_WORD[KM[k as usize] as usize]); }
        if !a.is_empty() { format!("{} or similar", a[0]) } else { key.to_string() }
    }
}

/// One line of a game log.
pub fn describe(a: &Act, s: &St, nm: &Namer) -> String {
    let n = |k: i32| nm.name(k);
    let pre = format!("T{}{}: ", s.t, if s.ph == 0 { " upkeep" } else { "" });
    let via = if a.via != 0 { " (tutored)" } else { "" };
    let x = |pfx: &str, sfx: &str| if a.x != NONE { format!("{pfx}{}{sfx}", n(a.x)) } else { String::new() };
    // An Offer You Can't Refuse countering the free counterspell we pointed at this spell
    let off = if a.offer != 0 { format!(" (in response: {} on it, An Offer You Can't Refuse counters that for two Treasures)", n(a.offer)) } else { String::new() };
    match a.t {
        AT::Win if a.k == BREACH as i32 || (a.k == BESEECH as i32 && a.x == BREACH as i32) => {
            let src = |v: i32, what: &str| if v == 0 { what.to_string() } else { format!("tutored ({})", n(v)) };
            format!("{pre}NATURAL BREACH: {} -> {}; Lion's Eye Diamond {}; Brain Freeze {}; {} graveyard cards besides the Diamond and Brain Freeze once it is cracked; Brain Freeze and the Diamond loop by escape, then Mnemonic Betrayal or Praetor's Grasp for Thassa's Oracle",
                if a.k == BESEECH as i32 { "Beseech the Mirror (bargained)".to_string() } else { "cast Underworld Breach".to_string() },
                if a.k == BESEECH as i32 { format!("Underworld Breach{}", if a.via != 0 { format!(" [Beseech {}]", src(a.via, "")) } else { String::new() }) } else { format!("Underworld Breach {}", src(a.via, "from hand")) },
                if a.via3 < 0 { "already on the battlefield".to_string() } else { src(a.via3, "from hand") },
                src(a.via2, "from hand"), a.fuel)
        }
        AT::Win => format!("{pre}{}{}{via}{}", if a.k == NECRO as i32 || a.x == NECRO as i32 { "CAST NECRO: " } else { "WIN: " },
            if a.k == BESEECH as i32 { format!("Beseech the Mirror (bargained) -> {}", n(a.x)) } else if a.k == ORACLE as i32 { format!("Thassa's Oracle + {}", n(a.k2)) } else { n(a.k) },
            if a.led_gy { " (Lion's Eye Diamond in response discards Griselbrand)" } else { "" }),
        AT::Land => format!("{pre}land {}{}{via}", n(a.k), x(" -> ", "")),
        AT::Cast if a.k == CHAIN as i32 => { // research/32: what came back to hand, and the lands the copies cost
            let mut back: Vec<u8> = a.s.hand.iter().copied().collect();
            for &k in s.hand.iter() { if let Some(i) = back.iter().position(|&x| x == k) { back.remove(i); } }
            let lands = |b: &[u16]| b.iter().filter(|&&c| kt((c & 255) as u8) & T_LAND != 0).count();
            let sac = lands(&s.bf).saturating_sub(lands(&a.s.bf));
            format!("{pre}cast {}{via}: return {} to hand ({} land{} sacrificed for copies; nets {} mana once recast){off}", n(a.k),
                back.iter().map(|&k| n(k as i32)).collect::<Vec<_>>().join(", "), sac, if sac == 1 { "" } else { "s" }, a.fuel)
        }
        AT::Cast if a.k == OFFER as i32 => format!("{pre}cast {}, countered by An Offer You Can't Refuse for two Treasures", n(a.x)),
        AT::Cast => format!("{pre}cast {}{}{}{}{via}{off}", n(a.k), if a.flare { " + Flare copy" } else { "" }, x(" [", "]"), if a.pre { " (precombat)" } else { "" }),
        AT::Tutor => format!("{pre}tutor with {}{}{via}{off}", n(a.k), if a.led != 0 { " (LED in response)" } else { "" }),
        AT::Mana => format!("{pre}use {}{}", n(a.k), if a.x != NONE { " (sac)" } else { "" }),
        AT::Exile => format!("{pre}exile {} for R", n(a.k)),
        AT::Wheel => format!("{pre}WHEEL: cast {}{}", n(a.k), if a.led != 0 { ", Lion's Eye Diamond in response" } else { "" }),
        AT::Filter => format!("{pre}pay for {}'s mana", n(a.k)),
        AT::Untap => format!("{pre}untap {} with {}", n(a.x), n(a.k)),
        AT::Led => format!("{pre}crack LED"),
        AT::Entomb => format!("{pre}cast {}: Griselbrand goes to the graveyard{via}{off}", n(a.k)),
        AT::Loot => format!("{pre}cast {} to discard Griselbrand{off}", n(a.k)),
        AT::Charge => format!("{pre}charge Jeweled Amulet"),
        AT::Equip => format!("{pre}equip {}", n(a.k)),
        AT::Combat => format!("{pre}attack"),
        AT::Pass => format!("{pre}pass"),
        AT::Draw => format!("{pre}draw"),
        AT::Caverns => format!("pregame: Gemstone Caverns, exile {}", n(a.x)),
        AT::Start => "pregame: -".to_string(),
    }
}

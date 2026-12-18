//! Trace file reader (the `kind X = name` header and the `--- game N:` blocks of run.exe --trace --kinds 1) and the
//! extraction of `position()` of convert_review.py.
use crate::rules::*;
use std::collections::HashMap;

pub struct Game { pub id: u32, pub turn: i32, pub lines: Vec<String> }

pub struct Trace {
    pub kind_keys: Vec<String>,          // in order of first appearance (a Python dict)
    pub kinds: Vec<Vec<String>>,
    pub key_index: HashMap<String, usize>,
    pub games: Vec<Game>,
    pub bad_headers: Vec<String>,        // `--- game` lines that are not an attempt line (the game is dropped, and reported)
}

fn is_ws(c: char) -> bool { c.is_whitespace() }

/// `kind (\S+) = (.*)`
fn parse_kind(line: &str) -> Option<(&str, &str)> {
    let rest = line.strip_prefix("kind ")?;
    let end = rest.find(is_ws).unwrap_or(rest.len());
    if end == 0 { return None; }
    let key = &rest[..end];
    let tail = rest[end..].strip_prefix(" = ")?;
    Some((key, tail))
}

/// `--- game \d+: (win attempt on turn (\d)|no attempt)`; returns the game number and the turn (0 for no attempt)
fn parse_game_header(line: &str) -> Option<(u32, i32)> {
    let rest = line.strip_prefix("--- game ")?;
    let d = rest.bytes().take_while(|b| b.is_ascii_digit()).count();
    if d == 0 { return None; }
    let id: u32 = rest[..d].parse().ok()?;
    let rest = rest[d..].strip_prefix(": ")?;
    if let Some(r) = rest.strip_prefix("win attempt on turn ") {
        let b = r.bytes().next()?;
        if b.is_ascii_digit() { return Some((id, (b - b'0') as i32)); }
        return None;
    }
    if rest.starts_with("no attempt") { return Some((id, 0)); }
    None
}

impl Trace {
    pub fn parse_text(text: &str) -> Trace {
        let mut t = Trace { kind_keys: vec![], kinds: vec![], key_index: HashMap::new(), games: vec![], bad_headers: vec![] };
        let mut open = false;   // false after a header that could not be read: its lines belong to no game
        // universal newlines, as Python's text mode
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        for line in text.split('\n') {
            if let Some((k, v)) = parse_kind(line) {
                let i = match t.key_index.get(k) { Some(&i) => i, None => { t.kind_keys.push(k.to_string()); t.kinds.push(vec![]); t.key_index.insert(k.to_string(), t.kinds.len() - 1); t.kinds.len() - 1 } };
                t.kinds[i].push(v.to_string());
                continue;
            }
            if let Some((id, turn)) = parse_game_header(line) { t.games.push(Game { id, turn, lines: vec![] }); open = true; continue; }
            if line.starts_with("--- game ") { t.bad_headers.push(line.to_string()); open = false; continue; }
            if open { if let Some(g) = t.games.last_mut() { g.lines.push(line.to_string()); } }
        }
        // a trailing empty line after the last '\n' is not a Python line
        if let Some(g) = t.games.last_mut() { if g.lines.last().map_or(false, |l| l.is_empty()) { g.lines.pop(); } }
        t
    }
    pub fn read(path: &str) -> Result<Trace, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("{}: {}", path, e))?;
        Ok(Trace::parse_text(&String::from_utf8_lossy(&bytes)))
    }
    /// STANDIN="A=B;C=D": every card named A in a kind list is read as B
    pub fn apply_standin(&mut self, spec: &str) {
        for pair in spec.split(';').filter(|x| x.contains('=')) {
            let (a, b) = pair.split_once('=').unwrap();
            for v in self.kinds.iter_mut() { for n in v.iter_mut() { if n == a { *n = b.to_string(); } } }
        }
    }
}

/// The trace with the rules built from it, and the kind tables as card ids.
pub struct World {
    pub trace: Trace,
    pub rules: Rules,
    pub kind_ids: Vec<Vec<Id>>,
    pub land_kind: Vec<bool>,
    pub tomb_kind: Option<usize>,
    /// research/34_ad_nauseam: mana value by card id (data/cards.json), read only with `--adn-life` (else empty)
    pub mv: Vec<i32>,
}

pub fn is_land_kind(k: &str) -> bool {
    k.starts_with("FETCH") || k.starts_with("DUAL") || k.starts_with("LANDG") || k.starts_with("RAINBOW")
        || k.starts_with("LAND_") || k.starts_with("LANDT_") || k.starts_with("ISLT_") || k.starts_with("FLAND_")
        || ["TOMB", "CITY", "VEIN", "CAVERNS", "DEPL_B", "SACL_B", "TOWER", "QUARRY", "ORCHARD",
            // research/17_audit_fixes: lands the Python list left out (Sandstone Needle, Dwarven Ruins, ...)
            "NEEDLE", "DEPL_U", "SACL_U", "SACL_R", "GLIMMER", "SPIRE", "WORKSHOP", "GATES", "BOSEIJU", "VILLAGE", "ENCAMP"].contains(&k)
}

/// How many of `n` logged Imperial Seal tutors were Imperial Seal (2 life) and not Scheming Symmetry (no life). With both in
/// the list the trace logs the kind as "Imperial Seal or Scheming Symmetry"; the cards cast are among the kind's cards not
/// drawn into this sample's library, hand or battlefield, taken at random (research/17_audit_fixes).
pub fn imperial_seals(w: &World, n: i32, drawn: &[Id], rng: &mut crate::rng::Rng) -> i32 {
    if n <= 0 { return 0; }
    let Some(ki) = w.kind("SEAL") else { return n };
    let mut left: Vec<Id> = w.kind_ids[ki].clone();
    for d in drawn { if let Some(i) = left.iter().position(|x| x == d) { left.remove(i); } }
    if left.is_empty() { return n; }
    rng.shuffle(&mut left);
    let k = &w.rules.k;
    let mut imp = left.iter().take(n as usize).filter(|&&c| c == k.seal).count() as i32;
    if (n as usize) > left.len() { imp += n - left.len() as i32; }   // more Seals logged than cards left: count them as Imperial Seal
    imp
}

impl World {
    pub fn new(trace: Trace, cfg: Config) -> World {
        let mut names: Vec<String> = vec![]; let mut lands: Vec<String> = vec![]; let mut fetch: Vec<String> = vec![];
        for (key, v) in trace.kind_keys.iter().zip(&trace.kinds) {
            for n in v { names.push(n.clone()); if is_land_kind(key) { lands.push(n.clone()); } if key.starts_with("FETCH") { fetch.push(n.clone()); } }
        }
        let rules = Rules::new(cfg, &names, &lands, &fetch);
        let kind_ids = trace.kinds.iter().map(|v| v.iter().map(|n| rules.id(n).unwrap()).collect()).collect();
        let land_kind = trace.kind_keys.iter().map(|k| is_land_kind(k)).collect();
        let tomb_kind = trace.key_index.get("TOMB").copied();
        let mv = if rules.cfg.adn_life { crate::adn::mana_values(&rules) } else { vec![] };
        World { trace, rules, kind_ids, land_kind, tomb_kind, mv }
    }
    pub fn kind(&self, k: &str) -> Option<usize> { self.trace.key_index.get(k).copied() }
}

/// one `state:` line parsed with the regex `state: land=(\d+) mana=(\d+) hand=(.*) \| bf=(.*) \| lib=(.*)` (greedy)
pub struct State<'a> { pub land: &'a str, pub mana: i32, pub hand: &'a str, pub bf: &'a str, pub lib: &'a str }
pub fn parse_state(st: &str) -> Option<State<'_>> {
    let r = st.strip_prefix("state: land=")?;
    let d = r.bytes().take_while(|b| b.is_ascii_digit()).count(); if d == 0 { return None; }
    let land = &r[..d];
    let r = r[d..].strip_prefix(" mana=")?;
    let d = r.bytes().take_while(|b| b.is_ascii_digit()).count(); if d == 0 { return None; }
    let mana: i32 = r[..d].parse().ok()?;
    let r = r[d..].strip_prefix(" hand=")?;
    let j = r.rfind(" | lib=")?;
    let mut i = r[..j].rfind(" | bf=")?;
    while i + 6 > j { i = r[..i].rfind(" | bf=")?; }
    Some(State { land, mana, hand: &r[..i], bf: &r[i + 6..j], lib: &r[j + 7..] })
}

pub fn split_ids(s: &str) -> Vec<String> { s.split(',').filter(|x| !x.is_empty()).map(|x| x.to_string()).collect() }

/// A Griselbrand position (what `position(g)` returns), kinds resolved to indices.
pub struct Position {
    pub core: PositionCore,
    pub hand: Vec<usize>,                 // kinds (unknown kinds dropped, as `take` does)
    pub lib: Vec<usize>,
    pub bf: Vec<Option<usize>>,           // None: unknown kind ('' in Python)
    pub turn: i32,
    pub reanimate: bool,
    /// research/21_exploration: the line was Goryo's Vengeance or Shallow Grave (Griselbrand is exiled at the end step)
    pub goryo: bool,
    /// research/21_exploration: the line was Ad Nauseam (no Griselbrand in play after it; used with --adn-fix)
    pub adn: bool,
    /// research/34_ad_nauseam: Rograkh on the battlefield at the attempt (a body to sacrifice after Ad Nauseam)
    pub rog: bool,
}

/// Mana value of the winning spell (data/cards.json; a test checks the table against the file). Beseech the Mirror is handled
/// by the caller (4). The Python had Reanimate, Lukka and Chaos Mutation and a default of 4 for everything else, which was right
/// for Polymorph / Transmogrify / Reality Scramble and wrong for the reanimation spells and Divergent Transformations.
pub const SPELL_COST: [(&str, i32); 14] = [("Reanimate", 1), ("Animate Dead", 2), ("Dance of the Dead", 2), ("Necromancy", 3), ("Exhume", 2), ("Goryo's Vengeance", 2),
    ("Shallow Grave", 2), ("Buried Alive", 3), ("Lukka, Coppercoat Outcast", 5), ("Chaos Mutation", 5), ("Polymorph", 4), ("Transmogrify", 4), ("Reality Scramble", 4),
    ("Divergent Transformations", 7)];
pub const SPELL_COST_DEFAULT: i32 = 4;
pub fn spell_cost(spell: &str) -> i32 {
    if spell.starts_with("Beseech") { 4 } else { SPELL_COST.iter().find(|(n, _)| *n == spell).map_or(SPELL_COST_DEFAULT, |x| x.1) }
}

/// Python `re.findall(r'  T(\d): land (.*)', text)` over the lines of a game
pub fn played_lands(lines: &[String]) -> Vec<(i32, String)> {
    let mut v = vec![];
    for l in lines {
        let b = l.as_bytes();
        let mut i = 0;
        while i + 2 < b.len() {
            if b[i] == b' ' && b[i + 1] == b' ' && b.get(i + 2) == Some(&b'T') && b.get(i + 3).map_or(false, |c| c.is_ascii_digit())
                && l[i + 4..].starts_with(": land ") {
                v.push(((b[i + 3] - b'0') as i32, l[i + 11..].to_string()));
                break;
            }
            i += 1;
        }
    }
    v
}

/// why a game that should give a position did not (the Python raises in each of these cases)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Skip { NotAnAttempt, NoState, BadState, UnknownSpell }

pub fn position(w: &World, g: &Game) -> Option<Position> { position_res(w, g).ok() }

pub fn position_res(w: &World, g: &Game) -> Result<Position, Skip> {
    let win = g.lines.iter().find(|l| l.contains("WIN: ")).ok_or(Skip::NotAnAttempt)?;
    let st = g.lines.iter().map(|l| l.trim()).find(|l| l.starts_with("state:")).ok_or(Skip::NoState)?;
    let m = parse_state(st).ok_or(Skip::BadState)?;
    let mut hand = split_ids(m.hand);
    let bf: Vec<String> = split_ids(m.bf).into_iter().map(|x| x.trim_end_matches('*').to_string()).collect();
    let mut lib = split_ids(m.lib);
    let spell = win.split("WIN: ").nth(1).ok_or(Skip::NotAnAttempt)?.replace(" (tutored)", "");
    // research/20_adversarial: Exhume, Shallow Grave, Necromancy with Griselbrand discarded by Lion's Eye Diamond in response
    // (the engine logs this suffix; the reader took it as part of the spell's name and dropped the game). The Diamond
    // discarded the whole hand: the position has no hand and no Diamond.
    const LED_GY: &str = " (Lion's Eye Diamond in response discards Griselbrand)";
    let led_gy = spell.ends_with(LED_GY);
    let spell = spell.trim_end_matches(LED_GY).to_string();
    if led_gy { hand.clear(); }
    let reanimate = spell.ends_with("Reanimate");
    // research/21_exploration: Shallow Grave exiles the creature at the beginning of the next end step too
    let goryo = spell.ends_with("Goryo's Vengeance") || spell.ends_with("Shallow Grave");
    let gone: String = if spell.starts_with("Beseech") { "BESEECH".into() } else {
        let ki = w.trace.kinds.iter().position(|v| v.iter().any(|n| *n == spell)).ok_or(Skip::UnknownSpell)?;
        w.trace.kind_keys[ki].clone()
    };
    if let Some(i) = hand.iter().position(|x| *x == gone) { hand.remove(i); }
    // research/34_ad_nauseam (--adn-life): after Ad Nauseam Griselbrand stays in the library (8 life when revealed)
    let keep_gris = spell == "Ad Nauseam" && w.rules.cfg.adn_life;
    if !keep_gris { if let Some(i) = lib.iter().position(|x| x == "GRISEL") { lib.remove(i); } }
    let played = played_lands(&g.lines);
    let fetches = played.iter().filter(|(_, n)| w.rules.fetch_names.iter().any(|f| n.contains(f.as_str()))).count() as i32;
    if bf.iter().any(|x| x == "LED") && !led_gy { hand.push("LED".into()); }
    let vamp = g.lines.iter().filter(|l| l.contains("tutor with Vampiric")).count() as i32;
    let seal = g.lines.iter().filter(|l| l.contains("tutor with Imperial Seal")).count() as i32;
    let adn = spell == "Ad Nauseam";
    let cost = if adn && w.rules.cfg.adn_fix { 5 } else { spell_cost(&spell) };
    let left = 0.max(m.mana - cost);
    let first_played = played.iter().map(|x| x.0).min().unwrap_or(g.turn);
    let kix = |s: &String| w.kind(s);
    let bf_idx: Vec<Option<usize>> = bf.iter().map(|s| kix(s)).collect();
    let core = PositionCore {
        left, fetches, turn: g.turn, land_drop: m.land == "0", first_played, vamp, seal, reanimate,
        bf_land: bf.iter().map(|s| kix(s).map_or(false, |i| w.land_kind[i])).collect(),
        bf_tomb: bf.iter().map(|s| s == "TOMB").collect(),
        wishclaw: bf.iter().any(|s| s == "WISHCLAW"),
        // research/32: rocks still tapped at the attempt ("*" marks an untapped permanent in the state line)
        chain: chain_on_rocks(&split_ids(m.bf).iter().filter(|x| !x.ends_with('*')).map(|x| x.as_str()).collect::<Vec<_>>(),
            bf.iter().filter(|s| kix(s).map_or(false, |i| w.land_kind[i])).count()),
    };
    Ok(Position { core, hand: hand.iter().filter_map(|s| kix(s)).collect(), lib: lib.iter().filter_map(|s| kix(s)).collect(), bf: bf_idx, turn: g.turn, reanimate, goryo, adn, rog: bf.iter().any(|s| s == "ROG") })
}

/// Draws cards of kinds without replacement, as `take` does on the shuffled kind lists.
pub struct Draw<'a> { w: &'a World, left: Vec<Option<Vec<Id>>>, rng: &'a mut crate::rng::Rng }
impl<'a> Draw<'a> {
    pub fn new(w: &'a World, rng: &'a mut crate::rng::Rng) -> Draw<'a> { Draw { w, left: vec![None; w.kind_ids.len()], rng } }
    pub fn pop(&mut self, k: usize) -> Option<Id> {
        if self.left[k].is_none() { let mut v = self.w.kind_ids[k].clone(); self.rng.shuffle(&mut v); self.left[k] = Some(v); }
        self.left[k].as_mut().unwrap().pop()
    }
    /// `take`: kinds with no card left are skipped
    pub fn take(&mut self, ks: &[usize]) -> Vec<Id> { ks.iter().filter_map(|&k| self.pop(k)).collect() }
}

/// what the reader had to leave out of a trace (`--- game` lines that are no attempt line, attempts without a readable state line
/// or with a winning spell in no kind list); more than `MAX_SKIPPED_SHARE` of the attempts is an error
pub struct ParseReport { pub attempts: usize, pub skipped: usize, pub bad_header: usize, pub no_state: usize, pub bad_state: usize, pub unknown_spell: usize, pub examples: Vec<String> }
pub const MAX_SKIPPED_SHARE: f64 = 0.005;
impl ParseReport {
    pub fn share(&self) -> f64 { if self.attempts == 0 { 0.0 } else { self.skipped as f64 / self.attempts as f64 } }
    pub fn too_many(&self) -> bool { self.share() > MAX_SKIPPED_SHARE }
    pub fn summary(&self) -> String {
        format!("{} of {} attempts skipped ({:.3}%): {} unreadable attempt lines, {} without a state line, {} with an unreadable state line, {} with a winning spell in no kind list",
            self.skipped, self.attempts, 100.0 * self.share(), self.bad_header, self.no_state, self.bad_state, self.unknown_spell)
    }
}
fn clip(s: &str) -> String { let t: String = s.chars().take(110).collect(); if s.chars().count() > 110 { t + "..." } else { t } }
impl World {
    /// Reads every attempt the way `positions()` and `necro_games()` will. A game counts once, whichever of the reasons applies.
    pub fn parse_report(&self) -> ParseReport {
        let mut r = ParseReport { attempts: self.trace.bad_headers.len(), skipped: self.trace.bad_headers.len(), bad_header: self.trace.bad_headers.len(), no_state: 0, bad_state: 0, unknown_spell: 0, examples: vec![] };
        for h in &self.trace.bad_headers { if r.examples.len() < 5 { r.examples.push(format!("attempt line: {}", clip(h))); } }
        for g in &self.trace.games {
            let necro = g.lines.iter().any(|l| l.contains("CAST NECRO"));
            let win = g.lines.iter().any(|l| l.contains("WIN: "));
            if g.turn == 0 && !necro && !win { continue; }
            if !necro && !win { continue; }   // a natural Breach or an attempt that stopped: no position and none needed
            r.attempts += 1;
            let skip = match position_res(self, g) { Ok(_) => None, Err(Skip::NotAnAttempt) => None, Err(e) => Some(e) };
            let skip = skip.or_else(|| {
                if !necro { return None; }
                match g.lines.iter().map(|l| l.trim()).find(|l| l.starts_with("state:")) { None => Some(Skip::NoState), Some(st) => if parse_state(st).is_none() { Some(Skip::BadState) } else { None } }
            });
            if let Some(e) = skip {
                r.skipped += 1;
                let (what, text) = match e {
                    Skip::NoState => { r.no_state += 1; ("no state line", String::new()) }
                    Skip::BadState => { r.bad_state += 1; ("unreadable state line", g.lines.iter().map(|l| l.trim()).find(|l| l.starts_with("state:")).map(clip).unwrap_or_default()) }
                    Skip::UnknownSpell => { r.unknown_spell += 1; ("unknown winning spell", g.lines.iter().find(|l| l.contains("WIN: ")).map(|l| clip(l.trim())).unwrap_or_default()) }
                    Skip::NotAnAttempt => unreachable!(),
                };
                if r.examples.len() < 5 { r.examples.push(format!("game {}: {} {}", g.id, what, text)); }
            }
        }
        r
    }
}

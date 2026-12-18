//! Which cards make a list faster? Everything here is measured with paired games: game number g always gets the same
//! random stream, and a swap replaces a card in place, so two lists that differ by one card play the same shuffles and
//! differ only in the games where that card mattered. That makes a one-card change measurable in a few thousand games.
//!
//!   optimize stats --deck decks/poly_rog.txt                      the list's own numbers
//!   optimize cuts  --deck decks/poly_rog.txt                      what each card is worth (card -> blank)
//!   optimize adds  --deck decks/poly_rog.txt --cands file --slot "Mindbreak Trap"
//!                                                                 what each candidate is worth in that slot
//!   optimize cmp   --deck a.txt --with b.txt                      two lists of the same size against each other
//!   optimize climb --deck decks/poly_rog.txt --cands file --out decks/custom/new.txt
//!                                                                 swap weak cards for better candidates until nothing helps
//!   optimize packs --deck decks/poly_rog.txt --packs file         what whole groups of cards are worth together. Each line of
//!                                                                 the file is "cut Name: A; B" (the list against the list with A
//!                                                                 and B blank), "cut Name: A; B => X; Y" (against the list with
//!                                                                 X and Y in their place) or "add Name: A; B => X; Y" (the list
//!                                                                 with X and Y instead of A and B, against the list as it is)
//!   optimize whatif --deck decks/poly_rog.txt --alt tappedLands=0   one list under two settings, on the same shuffles: which games
//!                                                                 change turn. --alt takes key=value pairs, comma separated;
//!                                                                 --show 5 prints the first games that get faster, both ways
//!   optimize weights --resist scn.json --after values.json --pod 3farm_removal --out ww.json
//!                                                                 research/25_win_weights: the engine's value table V (see sim::ww)
//!   optimize mull --deck list.txt --winWeights ww.json            the list's optimal-stopping mulligan thresholds (research/25)
//! Options: --games 4000  --seed 777  --threads N (default: every logical CPU)  --json out.json, and any setting of the
//! engine (--wheel 1 ...).
//!   --weights 1,0.667,0.333   score of an attempt on turn 1, 2, 3 (the default is 1, 2/3, 1/3)
//!   --necroWeight 1           a Necropotence attempt counts this fraction of a real win
//!   --noBackup 1              an attempt cast with no protection in hand (free, or a one-mana counter with the mana for
//!                             it) counts this fraction of a protected one
//!   --resist file.json        instead of --noBackup: each attempt counts for the chance that it resolves against three
//!                             opponents, by turn, by the kind of win and by what our backup is (the file is written by
//!                             research/10_opponents/resist.py from tournament lists; see resist_table below)
//!   --attemptClasses false    use only the two tables of before ("poly", "necro") even when the --resist file has a table
//!                             for each kind of attempt (research/17_audit_fixes/pods; see attempt_class)
//! stats only: --dump file     every game's result word and chance to resolve, 8 bytes a game (see main)
//! cuts and adds: --keep file   cards that are not measured (cuts) because they are never cut
//!   --stop            stop each card early, once its value is known well enough: games are played in rounds of --round
//!                     (2000), and a card is finished when the +/- of its score is no more than --tol (0.04 points) or
//!                     --rel (0.1) of the value itself, whichever is larger. --games is then the most any card gets. No
//!                     game is played differently; a card that stops early is measured on the first games of the run.
//!                     A card that has changed no game yet is not stopped on that alone (it needs about 6000 games).
//! climb only: --verify 20000 (games for the check each swap must pass)  --z 1.5 (how many standard errors a swap must
//!   gain)  --keep file (cards that are never cut; Griselbrand never is)  --rounds 12  --title "name of the new list"
//!
//! Score of a game: 1 for an attempt (a win, or Necropotence) on turn 1, 2/3 on turn 2, 1/3 on turn 3, 0 without one.
//! Its average is the mean of "on turn 1", "by turn 2" and "by turn 3". A polymorph that cannot find Griselbrand scores 0.
//! A name written as #KIND (for example #BLANK_0) is a card of that simulator kind; #BLANK_0 is a card that does nothing.
//!
//! climb: each round measures what every card of the list is worth (against a blank) and what every candidate would be
//! worth in the weakest slot, then tries the swaps "best candidate for weakest card" in order. A swap is kept only when
//! the new list beats the old one on --verify paired games by --z standard errors. Cards that are cut go back among the
//! candidates. It stops when a round keeps no swap. The games used to choose are also the games used to measure, so
//! check the final list on another --seed.
//!
//! stats, cuts, adds and cmp give the same numbers as tools/optimize.js did for the same --games, --seed and settings.
use mimalloc::MiMalloc;
use rogsim::pool;
use rogsim::sim::{self, CardDb, Cfg, Deck, Game};
use rogsim::util::{js_to_u32, locale_int, pad_end, pad_start, to_fixed, Rng};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::path::Path;
use std::sync::OnceLock;
use std::time::Instant;

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

const BLANK: &str = "#BLANK_0";
/// games per work chunk; each chunk starts a fresh engine context, as each message to a JavaScript worker did
const CHUNK: usize = 200;

fn seed_of(seed: u32, g: usize) -> u32 { seed ^ ((g as u32).wrapping_add(1)).wrapping_mul(0x9E3779B1) }

fn to_deck(names: &[String], db: &CardDb, cfg: &Cfg) -> Result<Deck, String> {
    let mut cards = Vec::with_capacity(names.len());
    for name in names {
        if let Some(kind) = name.strip_prefix('#') {
            cards.push(sim::kid(kind).ok_or_else(|| format!("Unknown kind: {name}"))?);
            continue;
        }
        let info = db.get(name).ok_or_else(|| format!("Unknown card: {name}"))?;
        let key = sim::classify(name, info).key;
        cards.push(sim::kid(&key).ok_or_else(|| format!("no kind {key}"))?);
    }
    Ok(Deck { file: None, cards, names: names.to_vec(), commanders: Vec::new() }.for_cfg(cfg))
}

/// Seventeen bits per game: turn | necro<<2 | notFound<<3 | failed<<4 | backup<<5 | uncounterable<<7, then what the backup is:
/// counterspells that cost two or more or nothing (0..3)<<8 | one-mana counterspells (0..2)<<10 | Mental Misstep<<12 |
/// Daze<<13 | Vexing Bauble<<14 | Defense Grid or Conqueror's Flail<<15, and the natural Underworld Breach win<<16 (a real
/// win, not Necropotence; against the opponents it is scored with the Necropotence table, see resolves), and the attempt's
/// class<<17 (4 bits, see attempt_class: which table of the opponents' model applies).
fn sim_chunk(deck: &Deck, cfg: &Cfg, seed: u32, from: usize, to: usize) -> Vec<u32> {
    let mut ctx = sim::make_ctx(deck, cfg);
    let mut out = Vec::with_capacity(to - from);
    for g in from..to {
        let mut game = Game::new(deck, cfg, &mut ctx, Rng::new(seed_of(seed, g)));
        let r = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| game.run())) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("(game {g}, seed {seed}, list: {})", deck.names.join("; "));
                std::panic::resume_unwind(e)
            }
        };
        let b = r.turn
            | if r.necro { 4 } else { 0 }
            | if r.gris_stuck { 8 } else { 0 }
            | if r.fail != sim::Fail::None { 16 } else { 0 }
            | ((sim::bk_level(r.bk) as i32) << 5)
            | if r.bk & sim::P_UNC != 0 { 128 } else { 0 };
        let cls = sim::prot_cell(r.bk) as i32; // research/25: the encoding moved to the library (sim::ww), unchanged
        let mut w = (b | (cls << 8)) as u32 | if r.breach { 1 << 16 } else { 0 } | (attempt_class(&r) << 17);
        if cfg.word_extra { w |= word_extra(&r); }
        out.push(w);
    }
    out
}

/// research/30_engine_fixes (`--wordExtra true`): the typed bits of the result word, for the typed opponents' model
/// (`--typed`): Deflecting Swat <<21, Redirect Lightning <<22, Force of Will + Pact of Negation (0..2) <<23, a library search
/// on the attempt turn <<25, lands at the attempt (0..3) <<26, a spell cast for no mana on the attempt turn <<28, Scheming
/// Symmetry cast on an earlier turn <<29. Ad Nauseam is class 13 (its own table) in place of the mixed class 0.
fn word_extra(r: &sim::Rec) -> u32 {
    let bk = r.bk;
    let c = ((bk & sim::P_FOW != 0) as u32) + ((bk & sim::P_PACT != 0) as u32);
    let mut w = ((bk & sim::P_SWAT != 0) as u32) << 21 | ((bk & sim::P_RL != 0) as u32) << 22 | c << 23 | (r.searched as u32) << 25
        | (r.lands.clamp(0, 3) as u32) << 26 | (r.free_spell as u32) << 28 | (r.symmetry as u32) << 29;
    if r.win == sim::ADN as i32 && !r.beseech { w |= 13 << 17; }
    w
}

/// The kinds of attempt the opponents' model tells apart (research/17_audit_fixes; the tables are written by
/// `rogsim-after scenarios`). 0 and 1 are the two tables of before ("poly", a mix of every kind of polymorph, and "necro").
const CLASS_KEYS: [&str; 14] = ["poly", "necro", "cls_poly_blue", "cls_poly_red", "cls_divergent", "cls_scramble", "cls_lukka", "cls_reanimate",
    "cls_beseech", "cls_beseech_necro", "cls_staff_cast", "cls_staff_bf", "cls_reanimate2", "cls_adn"];
/// The table of before for each class: Beseech the Mirror casting Necropotence used "necro", everything else but
/// Necropotence (and the natural Breach) "poly".
/// research/20_adversarial: class 12, the reanimation spells other than Reanimate (Animate Dead, Necromancy, Goryo's
/// Vengeance, Exhume, Shallow Grave), scored with the mixed "poly" table before (removal on Rograkh stopped them). A pod file
/// without "cls_reanimate2" (research/18 and earlier) still scores them with "poly", byte for byte as before.
/// research/30_engine_fixes: class 13, Ad Nauseam (only in result words written with --wordExtra), "poly" without its table.
const CLASS_OLD: [usize; 14] = [0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0];
const NCLS: usize = 14;
/// the classes of the win-weights table the engine reads (sim::ww::NCLS)
const WW_NCLS: usize = sim::ww::NCLS;
/// Polymorph and Chaos Mutation (blue), Transmogrify (red), Divergent Transformations, Reality Scramble, Lukka (a
/// planeswalker spell), Reanimate (does not target Rograkh), Beseech the Mirror casting a polymorph or Necropotence (a
/// sorcery: Flusterstorm and Miscast hit it), Proteus Staff cast this turn (an artifact spell) or already in play (an
/// activated ability: no counterspell stops it). Anything else uses the mixed "poly" table.
fn attempt_class(r: &sim::Rec) -> u32 { sim::attempt_class_of(r.win, r.beseech, r.staff_new, r.breach) } // research/25: moved to sim::ww, unchanged

/// Every list the run needs, simulated together on one pool: results per list, `games` bytes each.
fn run_lists(lists: &[Vec<String>], db: &CardDb, cfg: &Cfg, seed: u32, games: usize, threads: usize) -> Vec<Vec<u32>> { run_range(lists, db, cfg, seed, 0, games, threads) }
/// The same for games `first..games` only.
fn run_range(lists: &[Vec<String>], db: &CardDb, cfg: &Cfg, seed: u32, first: usize, games: usize, threads: usize) -> Vec<Vec<u32>> {
    let decks: Vec<Deck> = lists.iter().map(|l| to_deck(l, db, cfg).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(1) })).collect();
    let mut tasks = Vec::new();
    for li in 0..lists.len() {
        let mut from = first;
        while from < games { tasks.push((li, from, (from + CHUNK).min(games))); from += CHUNK; }
    }
    let decks_ref = &decks;
    let parts = pool::run(threads, tasks.clone(), |(li, from, to)| sim_chunk(&decks_ref[li], cfg, seed, from, to));
    let mut out = vec![Vec::with_capacity(games - first); lists.len()];
    for (i, p) in parts.into_iter().enumerate() { out[tasks[i].0].extend(p); }
    out
}

/// Score of an attempt on turn 1, 2, 3 (index 0 unused) and the factor for a Necropotence attempt.
static WEIGHTS: OnceLock<([f64; 4], f64, f64)> = OnceLock::new();
const DEFAULT_WEIGHTS: [f64; 4] = [0.0, 3.0 / 3.0, 2.0 / 3.0, 1.0 / 3.0];
fn weights() -> &'static ([f64; 4], f64, f64) { WEIGHTS.get_or_init(|| (DEFAULT_WEIGHTS, 1.0, 1.0)) }
/// Results per list, kept for the whole run: a list is only ever simulated once per game count.
struct Lab<'a> { db: &'a CardDb, cfg: &'a Cfg, seed: u32, threads: usize, memo: HashMap<(Vec<String>, usize), std::rc::Rc<Vec<u32>>>, sims: usize }
impl Lab<'_> {
    fn run(&mut self, lists: &[Vec<String>], games: usize) -> Vec<std::rc::Rc<Vec<u32>>> {
        let mut todo: Vec<Vec<String>> = Vec::new();
        for l in lists { if !self.memo.contains_key(&(l.clone(), games)) && !todo.contains(l) { todo.push(l.clone()); } }
        if !todo.is_empty() {
            self.sims += todo.len() * games;
            let res = run_lists(&todo, self.db, self.cfg, self.seed, games, self.threads);
            for (l, r) in todo.into_iter().zip(res) { self.memo.insert((l, games), std::rc::Rc::new(r)); }
        }
        lists.iter().map(|l| self.memo[&(l.clone(), games)].clone()).collect()
    }
    fn one(&mut self, list: &[String], games: usize) -> std::rc::Rc<Vec<u32>> { self.run(&[list.to_vec()], games).pop().unwrap() }
}

/// --resist file: the chance that an attempt resolves, [Necropotence?][turn][what our backup is] (see resist_table).
type Resist = Box<[[[[f64; 256]; 4]; NCLS]; 3]>;   // [normal, uncounterable, warned Proteus Staff (research/18_overnight)]
static RESIST: OnceLock<Option<Resist>> = OnceLock::new();
fn resist() -> &'static Option<Resist> { RESIST.get_or_init(|| None) }
/// Our side of a counterspell fight, from the per-game class bits.
#[derive(Clone, Copy)]
struct Ours { strong: i64, cheap: i64, misstep: bool, daze: bool }
/// Does the attempt resolve when the opponents hold `free` free counterspells, `paid` one-mana stops with the mana open
/// and `mis` Mental Missteps? Each of ours answers one of theirs: the dearer ones first, then Daze (it works with chance
/// `daze`), then the one-mana ones, which their Missteps answer in turn. Our own Misstep answers a one-mana stop or a Misstep.
fn fight(o: Ours, daze: f64, free: i64, paid: i64, mis: i64) -> f64 {
    let left = |d: i64| -> f64 {
        let k = free + paid - o.strong - d;
        if k <= 0 { return 1.0; }
        let own_mis = if o.misstep && (paid >= 1 || mis >= 1) { 1 } else { 0 };
        if k + mis <= o.cheap + own_mis { 1.0 } else { 0.0 }
    };
    if o.daze { daze * left(1) + (1.0 - daze) * left(0) } else { left(0) }
}
/// The same with Defense Grid / Conqueror's Flail or Vexing Bauble in play. Untouched, the first two stop everything and
/// the Bauble every free spell. With chance `answer` an opponent who can counters the piece itself when it is cast
/// (a Misstep for the Bauble if they have one, else a free counterspell), and the fight goes on without it.
fn stand(o: Ours, daze: f64, answer: f64, free: i64, paid: i64, mis: i64, grid: bool, bauble: bool) -> f64 {
    if grid {
        return if free >= 1 { answer * stand(o, daze, answer, free - 1, paid, mis, false, bauble) + (1.0 - answer) } else { 1.0 };
    }
    if bauble {
        let through = fight(o, daze, 0, paid, 0);
        return if mis >= 1 { answer * fight(o, daze, free, paid, mis - 1) + (1.0 - answer) * through }
            else if free >= 1 { answer * fight(o, daze, free - 1, paid, mis) + (1.0 - answer) * through }
            else { through };
    }
    fight(o, daze, free, paid, mis)
}
/// Reads the opponents' model (research/10_opponents/resist.py writes it):
/// {"q": {"1": .., "2": .., "3": ..}, "daze": .., "answer": .., "pods": {"poly": {"1": [[free, paid, missteps, p], ...], ...}, "necro": {...}}}
/// "pods": for a polymorph and for Necropotence, on our turn 1, 2 and 3, the chance that the three opponents between them
/// hold that many free counterspells, one-mana stops and Mental Missteps. q: the chance that a one-mana stop is live (its
/// owner kept the mana open).
/// A class whose table the file does not have (or every class with --attemptClasses false) uses its table of before
/// (CLASS_OLD): the old files give the old numbers. Proteus Staff already in play is always scored with "pods_unc" (it cannot
/// be countered; its table there holds only the creature removal that stops it).
fn resist_table(file: &str, classes: bool) -> Resist {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(file).unwrap_or_else(|e| { eprintln!("--resist {file}: {e}"); std::process::exit(1) })).expect("--resist: not JSON");
    let daze = v["daze"].as_f64().expect("--resist: daze");
    let answer = v["answer"].as_f64().expect("--resist: answer");
    let mut t: Resist = Box::new([[[[1.0f64; 256]; 4]; NCLS]; 3]);
    // "pods_unc": the same for an attempt that cannot be countered (Boseiju, Mistrise Village). Their counterspells then only
    // matter in a fight over something else that stops it (creature removal, Commandeer, a Silence): a pod without such a
    // card is written as [0, 0, 0]. Which one-mana cards are live is already decided in that table (q is 1 for it).
    // A file without it: an uncounterable attempt is scored like any other.
    for ui in 0..2usize { for (wi, key) in CLASS_KEYS.iter().enumerate() {
        let win = if classes && v["pods"].get(*key).is_some() { *key } else { CLASS_KEYS[CLASS_OLD[wi]] };
        for turn in 1..=3usize {
            let unc = ui == 1 && v.get("pods_unc").is_some();
            let q = if unc { 1.0 } else { v["q"][turn.to_string()].as_f64().expect("--resist: q") };
            let pods = v[if unc { "pods_unc" } else { "pods" }][win][turn.to_string()].as_array().expect("--resist: pods");
            for c in 0..256usize {
                let o = Ours { strong: (c & 3) as i64, cheap: ((c >> 2) & 3) as i64, misstep: c & 16 != 0, daze: c & 32 != 0 };
                let (bauble, grid) = (c & 64 != 0, c & 128 != 0);
                let mut p_ok = 0.0;
                for e in pods {
                    let (f, m, x, p) = (e[0].as_i64().unwrap(), e[1].as_i64().unwrap(), e[2].as_i64().unwrap(), e[3].as_f64().unwrap());
                    for j in 0..=m {      // j of their m one-mana stops are live
                        let mut w = q.powi(j as i32) * (1.0 - q).powi((m - j) as i32);
                        for i in 0..j { w *= (m - i) as f64 / (i + 1) as f64; }
                        if w > 0.0 { p_ok += p * w * stand(o, daze, answer, f, j, x, grid, bauble); }
                    }
                }
                t[ui][wi][turn][c] = p_ok;
            }
        }
    } }
    // research/18_overnight: Proteus Staff already in play, answered over the warned turn cycle (rows of "staff_warned",
    // "staff_warned_low" or "staff_warned_high": their free counterspells, live answers, Missteps; q already applied)
    if let Some(key) = STAFF_WARNED_KEY.get() {
        if let Some(tab) = v.get(key.as_str()) {
            for turn in 1..=3usize {
                let rows = tab[turn.to_string()].as_array().expect("--resist: staff_warned");
                for c in 0..256usize {
                    let o = Ours { strong: (c & 3) as i64, cheap: ((c >> 2) & 3) as i64, misstep: c & 16 != 0, daze: c & 32 != 0 };
                    let (bauble, grid) = (c & 64 != 0, c & 128 != 0);
                    let mut p_ok = 0.0;
                    for e in rows {
                        let (f, m, x, p) = (e[0].as_i64().unwrap(), e[1].as_i64().unwrap(), e[2].as_i64().unwrap(), e[3].as_f64().unwrap());
                        p_ok += p * stand(o, daze, answer, f, m, x, grid, bauble);
                    }
                    t[2][11][turn][c] = p_ok;
                }
            }
        }
    }
    t
}
/// research/18_overnight: which warned-Staff table to use (`--staffWarned central|low|high`, default central; `false` keeps
/// the table of research/17: an in-play Staff only faces creature removal on the attempt turn). With it, a Proteus Staff
/// already in play resolves with (it was not countered when it was cast, on the turn before, with the backup we hold now)
/// x (it was not answered over the turn cycle that followed).
static STAFF_WARNED_KEY: OnceLock<String> = OnceLock::new();
static STAFF_WARNED: OnceLock<bool> = OnceLock::new();
/// The chance that the attempt of this game resolves (1 without --resist).
/// The natural Breach win is an enchantment cast with protection the way Necropotence is, so it uses that table.
fn resolves(b: u32) -> f64 {
    if let Some(t) = TYPED.get() { if let Some(r) = t.word(b) { return r.0; } }
    match resist() { Some(t) => lookup(t, b, STAFF_UNC.get().copied().unwrap_or(false)), None => 1.0 }
}
fn lookup(t: &Resist, b: u32, staff_unc: bool) -> f64 { lookup_w(t, b, staff_unc, STAFF_WARNED.get().copied().unwrap_or(false)) }
fn lookup_w(t: &Resist, b: u32, staff_unc: bool, staff_warned: bool) -> f64 {
    let c = ((b >> 17) & 15) as usize;
    let c = if c < NCLS { c } else { 0 };
    // the class says which table; a word without class bits (0) and the Necropotence / natural Breach bits give the old pair
    let c = if c == 0 && ((b >> 2) | (b >> 16)) & 1 != 0 { 1 } else { c };
    let (turn, bk) = ((b & 3) as usize, ((b >> 8) & 255) as usize);
    if c == 11 && staff_warned {
        return t[0][10][turn.max(2) - 1][bk] * t[2][11][turn][bk];
    }
    let unc = ((b >> 7) & 1) as usize | (c == 11 && staff_unc) as usize;
    t[unc][c][turn][bk]
}
/// The file has a table for Proteus Staff already in play (and --attemptClasses is on): it is read from "pods_unc".
static STAFF_UNC: OnceLock<bool> = OnceLock::new();
// ---------------------------------------------------------------------------------------------------------------------
// research/30_engine_fixes: the typed opponents' model (`--typed true`, with a pod file written by `rogsim-after scenarios
// --typed` and result words written with `--wordExtra true`). Which of our protection answers which stop:
//  - Otawara's channel (an ability): only Deflecting Swat and Redirect Lightning. Defense Grid does not stop it.
//  - Orcish Bowmasters (a creature spell; its trigger kills Rograkh): Force of Will, Pact of Negation, Daze counter it;
//    Deflecting Swat or Redirect Lightning redirect the trigger, and Bowmasters stays in play: Griselbrand is then held to
//    two activations (owner's ruling). Fierce Guardianship, Misdirection, the blasts, Mental Misstep and the one-mana blue
//    counters do nothing to it. Defense Grid's tax stops it.
//  - Bowmasters held against a reanimation attempt: it does not stop the attempt, but unless a counterspell of ours is left
//    for it, it caps Griselbrand.
//  - Opposition Agent (when the attempt turn had a library search): Force of Will, Pact of Negation, Daze.
//  - everything else as the fight of before (the strong counterspells first, Daze with its chance, then the one-mana ones,
//    which their Missteps answer; Redirect Lightning spent on Otawara or Bowmasters is one of those one-mana ones).
// Each game gets two chances: it resolves, and it resolves with no Bowmasters left to cap Griselbrand (the second file of
// --dump, `<dump>.bow`, holds the difference). On top: Lavinia, Azorius Renegade (the pod file's "lavinia" chance by turn)
// stops an attempt whose mana value is above our lands, or any attempt on a turn we cast a spell for no mana, and counters
// our free counterspells; Scheming Symmetry cast on an earlier turn gave an opponent a tutor: with chance --symGift (default
// 0.5) it found one more free counterspell.
struct TRow { f: i64, m: i64, x: i64, o: i64, w: i64, h: i64, a: i64, p: f64 }
struct Typed { rows: Vec<[Vec<TRow>; 4]>, q: [f64; 4], daze: f64, answer: f64, lav: [f64; 4], sym_g: f64, memo: std::sync::Mutex<std::collections::HashMap<u64, (f64, f64)>> }
static TYPED: OnceLock<Typed> = OnceLock::new();
fn typed_load(file: &str, classes: bool, sym_g: f64) -> Typed {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(file).expect("--resist")).expect("--resist: not JSON");
    let mut q = [0.0; 4];
    for t in 1..=3usize { q[t] = v["q"][t.to_string()].as_f64().expect("--resist: q"); }
    let mut lav = [0.0; 4];
    if let Some(l) = v.get("lavinia") { for t in 1..=3usize { lav[t] = l[t.to_string()].as_f64().unwrap_or(0.0); } }
    let mut rows = Vec::new();
    for (wi, key) in CLASS_KEYS.iter().enumerate() {
        let win = if classes && v["pods"].get(*key).is_some() { *key } else { CLASS_KEYS[CLASS_OLD[wi]] };
        let mut per: [Vec<TRow>; 4] = Default::default();
        for t in 1..=3usize {
            for e in v["pods"][win][t.to_string()].as_array().expect("--resist: pods") {
                let g = |i: usize| e.get(i).and_then(|x| x.as_i64()).unwrap_or(0);
                per[t].push(TRow { f: g(0), m: g(1), x: g(2), p: e[3].as_f64().unwrap(), o: g(4), w: g(5), h: g(6), a: g(7) });
            }
        }
        rows.push(per);
    }
    Typed { rows, q, daze: v["daze"].as_f64().unwrap(), answer: v["answer"].as_f64().unwrap(), lav, sym_g, memo: std::sync::Mutex::new(Default::default()) }
}
/// Our side, from the word: the cell of before plus the typed bits
#[derive(Clone, Copy)]
struct OursT { strong: i64, cheap: i64, misstep: bool, daze: bool, bauble: bool, grid: bool, swat: i64, rl: i64, c: i64 }
/// One fight, Daze decided (it worked: one more counterspell of the Force of Will kind). (resolves, resolves with no Bowmasters
/// left in play): the best allocation of our answers, tried exhaustively (the counts are small).
fn alloc_t(o: &OursT, s: i64, c: i64, f: i64, p: i64, x: i64, ot: i64, w: i64, h: i64, a: i64) -> (bool, bool) {
    let own_mis = o.misstep && (p >= 1 || x >= 1);
    let generic = |srem: i64, rc: i64| -> bool {
        let k = (f + p - srem.max(0)).max(0);
        let need = k + rc;
        need == 0 || (rc <= o.cheap && need + x <= o.cheap + own_mis as i64)
    };
    let (mut res, mut ok) = (false, false);
    if a > c { return (false, false); }
    for r_o in 0..=o.rl.min(ot) {
        let s_o = ot - r_o;
        if s_o > o.swat { continue; }
        for c_w in 0..=(c - a).min(w) {
            let rem = w - c_w;
            for s_w in 0..=(o.swat - s_o).min(rem) {
                let r_w = rem - s_w;
                if r_w > o.rl - r_o { continue; }
                let used = a + c_w + s_o + s_w;
                if !generic(s - used, r_o + r_w) { continue; }
                res = true;
                if rem == 0 && h <= c - a - c_w && generic(s - used - h, r_o + r_w) { ok = true; }
                if ok { return (true, true); }
            }
        }
    }
    (res, ok)
}
fn fight_t(o: &OursT, daze: f64, f: i64, p: i64, x: i64, ot: i64, w: i64, h: i64, a: i64) -> (f64, f64) {
    let b = |r: (bool, bool)| (r.0 as i32 as f64, r.1 as i32 as f64);
    let r0 = b(alloc_t(o, o.strong, o.c, f, p, x, ot, w, h, a));
    if !o.daze { return r0; }
    let r1 = b(alloc_t(o, o.strong + 1, o.c + 1, f, p, x, ot, w, h, a));
    (daze * r1.0 + (1.0 - daze) * r0.0, daze * r1.1 + (1.0 - daze) * r0.1)
}
/// `stand` of before, typed: Defense Grid untouched stops every spell (Bowmasters and the Agent too: no cap) but not
/// Otawara's ability; Vexing Bauble every spell cast for no mana.
fn stand_t(o: &OursT, daze: f64, answer: f64, f: i64, p: i64, x: i64, ot: i64, w: i64, h: i64, a: i64) -> (f64, f64) {
    let mix = |u: f64, r1: (f64, f64), r2: (f64, f64)| (u * r1.0 + (1.0 - u) * r2.0, u * r1.1 + (1.0 - u) * r2.1);
    if o.grid {
        let on = if ot <= o.swat + o.rl { (1.0, 1.0) } else { (0.0, 0.0) };
        if f >= 1 { let off = OursT { grid: false, ..*o }; return mix(answer, stand_t(&off, daze, answer, f - 1, p, x, ot, w, h, a), on); }
        return on;
    }
    if o.bauble {
        let through = fight_t(o, daze, 0, p, 0, ot, w, h, a);
        return if x >= 1 { mix(answer, fight_t(o, daze, f, p, x - 1, ot, w, h, a), through) }
            else if f >= 1 { mix(answer, fight_t(o, daze, f - 1, p, x, ot, w, h, a), through) } else { through };
    }
    fight_t(o, daze, f, p, x, ot, w, h, a)
}
fn binom(n: i64, k: i64, q: f64) -> f64 {
    let mut c = 1.0; for i in 0..k { c *= (n - i) as f64 / (i + 1) as f64; }
    c * q.powi(k as i32) * (1.0 - q).powi((n - k) as i32)
}
impl Typed {
    /// (resolves, resolves with no Bowmasters to cap Griselbrand) for one class, turn and our side; `ef` free counterspells added
    fn eval(&self, cls: usize, turn: usize, o: &OursT, searched: bool, ef: i64) -> (f64, f64) {
        let key = (cls as u64) | (turn as u64) << 4 | (o.strong as u64) << 6 | (o.cheap as u64) << 8 | (o.misstep as u64) << 10 | (o.daze as u64) << 11
            | (o.bauble as u64) << 12 | (o.grid as u64) << 13 | (o.swat as u64) << 14 | (o.rl as u64) << 15 | (o.c as u64) << 16 | (searched as u64) << 18 | (ef as u64) << 19;
        if let Some(r) = self.memo.lock().unwrap().get(&key) { return *r; }
        let q = self.q[turn];
        let (mut r, mut k) = (0.0, 0.0);
        for e in &self.rows[cls][turn] {
            let gen = (e.m - e.o - e.w).max(0);
            let a = if searched { e.a } else { 0 };
            for j in 0..=gen { let wj = binom(gen, j, q); if wj == 0.0 { continue; }
            for jo in 0..=e.o { let wo = wj * binom(e.o, jo, q); if wo == 0.0 { continue; }
            for jw in 0..=e.w { let ww = wo * binom(e.w, jw, q); if ww == 0.0 { continue; }
            for jh in 0..=e.h { let wh = ww * binom(e.h, jh, q); if wh == 0.0 { continue; }
            for ja in 0..=a { let wa = wh * binom(a, ja, q); if wa == 0.0 { continue; }
                let (x1, x2) = stand_t(o, self.daze, self.answer, e.f + ef, j, e.x, jo, jw, jh, ja);
                r += e.p * wa * x1; k += e.p * wa * x2;
            } } } } }
        }
        self.memo.lock().unwrap().insert(key, (r, k));
        (r, k)
    }
    /// The two chances of one result word (None: a word the typed model leaves to the table of before: uncounterable, or
    /// Proteus Staff already in play)
    fn word(&self, b: u32) -> Option<(f64, f64)> {
        let c = ((b >> 17) & 15) as usize;
        let c = if c < NCLS { c } else { 0 };
        let c = if c == 0 && ((b >> 2) | (b >> 16)) & 1 != 0 { 1 } else { c };
        if (b >> 7) & 1 != 0 || c == 11 { return None; }
        let turn = ((b & 3) as usize).clamp(1, 3);
        let cell = (b >> 8) & 255;
        let o = OursT { strong: (cell & 3) as i64, cheap: ((cell >> 2) & 3) as i64, misstep: cell & 16 != 0, daze: cell & 32 != 0, bauble: cell & 64 != 0, grid: cell & 128 != 0,
            swat: ((b >> 21) & 1) as i64, rl: ((b >> 22) & 1) as i64, c: ((b >> 23) & 3) as i64 };
        let searched = (b >> 25) & 1 != 0;
        let lands = ((b >> 26) & 3) as i64;
        let free_spell = (b >> 28) & 1 != 0;
        let sym = (b >> 29) & 1 != 0;
        let breach = (b >> 16) & 1 != 0;
        let one = |o: &OursT| -> (f64, f64) {
            let r0 = self.eval(c, turn, o, searched, 0);
            if !sym || self.sym_g == 0.0 { return r0; }
            let r1 = self.eval(c, turn, o, searched, 1);
            (self.sym_g * r1.0 + (1.0 - self.sym_g) * r0.0, self.sym_g * r1.1 + (1.0 - self.sym_g) * r0.1)
        };
        let base = one(&o);
        let lv = self.lav[turn];
        if lv <= 0.0 { return Some(base); }
        // Lavinia: the attempt's mana value against our lands (the classes' mana values: polymorphs and Beseech 4 or more,
        // Necropotence 3, Breach 2 (and its Lion's Eye Diamond is cast for no mana: stopped), Reanimate 1, the other
        // reanimation spells taken as 2, Proteus Staff cast 3)
        let mv = match c { 1 if breach => 99, 1 => 3, 7 => 1, 12 => 2, 10 => 3, _ => 4 };
        let blocked = free_spell || mv > lands;
        let under = if blocked { (0.0, 0.0) } else { one(&OursT { strong: 0, misstep: false, daze: false, swat: 0, c: 0, ..o }) };
        Some((lv * under.0 + (1.0 - lv) * base.0, lv * under.1 + (1.0 - lv) * base.1))
    }
}
/// research/30, --typed: `<dump>.bow`, per game the chance (f32) that the attempt resolves with Orcish Bowmasters in play to
/// hold Griselbrand to two activations (resolves minus resolves uncapped). Without --typed no file is written.
fn write_bow(dump: &str, words: &[u32]) {
    if TYPED.get().is_none() { return; }
    let mut bytes = Vec::with_capacity(4 * words.len());
    for &b in words { let (r, k) = resolves2(b); bytes.extend_from_slice(&(((r - k).max(0.0)) as f32).to_le_bytes()); }
    std::fs::write(format!("{dump}.bow"), bytes).expect("write bow");
}
/// research/30: with --typed, (resolves, resolves uncapped) of a word; else the table of before for both
fn resolves2(b: u32) -> (f64, f64) {
    if let Some(t) = TYPED.get() { if let Some(r) = t.word(b) { return r; } }
    let r = resolves(b);
    (r, r)
}

fn val(b: u32) -> f64 {
    if (b & 3) != 0 && (b & 8) == 0 {
        let (w, nw, nb) = weights();
        let mut v = w[(b & 3) as usize];
        if b & 4 != 0 && *nw != 1.0 { v *= nw; }
        if resist().is_some() { v *= resolves(b); }
        else if (b >> 5) & 3 == 0 && *nb != 1.0 { v *= nb; }
        v
    } else { 0.0 }
}

/// The numbers of one list: shares of games, as fractions.
struct St { n: usize, res_necro: [f64; 3], res_breach: [f64; 3], res: [f64; 3], by: [f64; 3], win: [f64; 3], necro: [f64; 3], breach: [f64; 3], stuck: [f64; 3], free: [f64; 3], any: [f64; 3], fail: f64, score: f64 }
fn stats(buf: &[u32]) -> St {
    let n = buf.len();
    let (mut t_, mut win, mut necro, mut stuck, mut free, mut any, mut breach) = ([0i64; 4], [0i64; 4], [0i64; 4], [0i64; 4], [0i64; 4], [0i64; 4], [0i64; 4]);
    let (mut fail, mut score, mut res, mut res_n, mut res_b) = (0i64, 0.0f64, [0.0f64; 4], [0.0f64; 4], [0.0f64; 4]);
    for &b in buf {
        let t = (b & 3) as usize;
        if b & 16 != 0 { fail += 1; }
        if t == 0 { continue; }
        if b & 8 != 0 { stuck[t] += 1; continue; }
        t_[t] += 1;
        if b & 4 != 0 { necro[t] += 1; } else { win[t] += 1; }
        if (b >> 5) & 3 == 2 { free[t] += 1; }
        if (b >> 5) & 3 != 0 { any[t] += 1; }
        score += val(b);
        res[t] += resolves(b);
        if b & 4 != 0 { res_n[t] += resolves(b); }
        if b & (1 << 16) != 0 { breach[t] += 1; res_b[t] += resolves(b); }
    }
    let nf = n as f64;
    let cum = |a: &[i64; 4]| [a[1] as f64 / nf, (a[1] + a[2]) as f64 / nf, (a[1] + a[2] + a[3]) as f64 / nf];
    let cumf = |a: &[f64; 4]| [a[1] / nf, (a[1] + a[2]) / nf, (a[1] + a[2] + a[3]) / nf];
    St { n, res_necro: [res_n[1] / nf, (res_n[1] + res_n[2]) / nf, (res_n[1] + res_n[2] + res_n[3]) / nf], res_breach: cumf(&res_b), breach: cum(&breach), res: [res[1] / nf, (res[1] + res[2]) / nf, (res[1] + res[2] + res[3]) / nf], by: cum(&t_), win: cum(&win), necro: cum(&necro), stuck: cum(&stuck), free: cum(&free), any: cum(&any), fail: fail as f64 / nf, score: score / nf }
}

/// Paired difference a - b of the score and of the three "by turn" shares.
struct Diff { n: usize, d: f64, se: f64, by: [f64; 3], se_by: [f64; 3] }
fn diff(a: &[u32], b: &[u32]) -> Diff {
    let n = a.len();
    let nf = n as f64;
    let (mut s, mut s2) = (0.0f64, 0.0f64);
    let (mut sb, mut sb2) = ([0.0f64; 3], [0.0f64; 3]);
    for i in 0..n {
        let x = val(a[i]) - val(b[i]);
        s += x;
        s2 += x * x;
        let ta = if (a[i] & 3) != 0 && (a[i] & 8) == 0 { a[i] & 3 } else { 9 };
        let tb = if (b[i] & 3) != 0 && (b[i] & 8) == 0 { b[i] & 3 } else { 9 };
        for t in 1..=3u32 {
            let y = (if ta <= t { 1.0 } else { 0.0 }) - (if tb <= t { 1.0 } else { 0.0 });
            sb[t as usize - 1] += y;
            sb2[t as usize - 1] += y * y;
        }
    }
    let se = |sum: f64, sq: f64| ((sq / nf - (sum / nf) * (sum / nf)).max(0.0) / nf).sqrt();
    Diff { n, d: s / nf, se: se(s, s2), by: sb.map(|x| x / nf), se_by: [se(sb[0], sb2[0]), se(sb[1], sb2[1]), se(sb[2], sb2[2])] }
}

/// Turn of the attempt in a game's byte: 1..3, or 0 for none (or a polymorph that cannot find Griselbrand).
fn turn_of(b: u32) -> usize { if (b & 3) != 0 && (b & 8) == 0 { (b & 3) as usize } else { 0 } }
/// Games by turn in `a` (rows) and in `b` (columns): 1, 2, 3, none.
fn moves(a: &[u32], b: &[u32]) -> [[i64; 4]; 4] {
    let mut m = [[0i64; 4]; 4];
    for i in 0..a.len().min(b.len()) { m[(turn_of(a[i]) + 3) % 4][(turn_of(b[i]) + 3) % 4] += 1; }
    m
}
fn print_moves(m: &[[i64; 4]; 4], from: &str, to: &str) {
    let n: i64 = m.iter().flatten().sum();
    let names = ["turn 1", "turn 2", "turn 3", "none"];
    println!("  Games by turn of the attempt: rows {from}, columns {to}");
    println!("  {}{}", pad_end("", 10), names.iter().map(|x| pad_start(x, 10)).collect::<String>());
    for r in 0..4 { println!("  {}{}", pad_end(names[r], 10), (0..4).map(|c| pad_start(&locale_int(m[r][c]), 10)).collect::<String>()); }
    let (mut fast, mut slow) = (0i64, 0i64);
    for r in 0..4 { for c in 0..4 { if c < r { fast += m[r][c]; } else if c > r { slow += m[r][c]; } } }
    println!("  earlier in the second: {} ({}%)   later: {} ({}%)   same turn: {}%", locale_int(fast), to_fixed(100.0 * fast as f64 / n as f64, 2),
        locale_int(slow), to_fixed(100.0 * slow as f64 / n as f64, 2), to_fixed(100.0 * (n - fast - slow) as f64 / n as f64, 2));
}
fn moves_json(m: &[[i64; 4]; 4]) -> Value { Value::Array(m.iter().map(|r| json!(r.to_vec())).collect()) }
/// One game again, with its log.
fn replay(deck: &Deck, cfg: &Cfg, seed: u32, g: usize) -> (i32, Vec<String>) {
    let mut ctx = sim::make_ctx(deck, cfg);
    let mut game = Game::new(deck, cfg, &mut ctx, Rng::new(seed_of(seed, g)));
    game.log = Some(Vec::new());
    game.namer = sim::Namer::for_deck(deck);
    let r = game.run();
    (r.turn as i32, game.log.take().unwrap_or_default())
}

/// --show N: the first N games whose attempt comes earlier in the second run (--showDir later: later), replayed with their logs.
/// --showFrom g starts at game g; --showTurn t keeps the games whose earlier attempt is on turn t.
#[allow(clippy::too_many_arguments)]
fn show_games(opts: &[(String, String)], a: &[u32], b: &[u32], da: &Deck, ca: &Cfg, db_: &Deck, cb: &Cfg, seed: u32, la: &str, lb: &str) {
    let show = pool::opt_num(opts, "show", 0.0) as usize;
    if show == 0 { return; }
    let later = pool::opt(opts, "showDir") == Some("later");
    let from = pool::opt_num(opts, "showFrom", 0.0) as usize;
    let want_t = pool::opt_num(opts, "showTurn", 0.0) as usize;
    let names = ["turn 1", "turn 2", "turn 3", "no attempt"];
    let mut left = show;
    for g in from..a.len().min(b.len()) {
        let (ta, tb) = ((turn_of(a[g]) + 3) % 4, (turn_of(b[g]) + 3) % 4);
        if ta == tb || (tb > ta) != later || (want_t != 0 && ta.min(tb) + 1 != want_t) { continue; }
        let (_, xa) = replay(da, ca, seed, g);
        let (_, xb) = replay(db_, cb, seed, g);
        println!("\n=== game {g}: {} {la}, {} {lb}\n--- {la}\n  {}\n--- {lb}\n  {}", names[ta], names[tb], xa.join("\n  "), xb.join("\n  "));
        left -= 1;
        if left == 0 { break; }
    }
}

/// A JavaScript number as JSON.stringify writes it (whole numbers without ".0").
fn jn(x: f64) -> Value { if x.fract() == 0.0 && x.abs() < 9e15 { json!(x as i64) } else { json!(x) } }
fn jn3(a: &[f64; 3]) -> Value { Value::Array(a.iter().map(|&x| jn(x)).collect()) }
fn st_json(s: &St) -> Value {
    let mut m = Map::new();
    m.insert("n".into(), json!(s.n));
    m.insert("by".into(), jn3(&s.by));
    m.insert("win".into(), jn3(&s.win));
    m.insert("necro".into(), jn3(&s.necro));
    m.insert("breach".into(), jn3(&s.breach)); // natural Underworld Breach attempts (counted in "win" too)
    m.insert("stuck".into(), jn3(&s.stuck));
    m.insert("free".into(), jn3(&s.free));
    m.insert("any".into(), jn3(&s.any));
    m.insert("fail".into(), jn(s.fail));
    m.insert("score".into(), jn(s.score));
    if resist().is_some() { m.insert("resolves".into(), jn3(&s.res)); m.insert("resolvesNecro".into(), jn3(&s.res_necro)); m.insert("resolvesBreach".into(), jn3(&s.res_breach)); }
    Value::Object(m)
}
fn diff_json(x: &Diff) -> Value {
    let mut m = Map::new();
    m.insert("d".into(), jn(x.d));
    m.insert("se".into(), jn(x.se));
    m.insert("by".into(), jn3(&x.by));
    m.insert("seBy".into(), jn3(&x.se_by));
    Value::Object(m)
}

fn swap(names: &[String], out: &str, inn: &str) -> Vec<String> {
    let i = names.iter().position(|n| n == out).unwrap_or_else(|| { eprintln!("{out} is not in the list"); std::process::exit(1) });
    let mut c = names.to_vec();
    c[i] = inn.to_string();
    c
}
fn pc(x: f64, w: usize) -> String { pad_start(&to_fixed(100.0 * x, 1), w) }
fn sg(x: f64) -> String { format!("{}{}", if x >= 0.0 { "+" } else { "" }, to_fixed(100.0 * x, 2)) }
fn line(st: &St) -> String {
    // with --noBackup the line also gives the share of games with any protection at the attempt (free or paid)
    let any = if weights().2 != 1.0 || resist().is_some() { format!(", any backup T1 {} by T2 {} by T3 {}", pc(st.any[0], 5), pc(st.any[1], 5), pc(st.any[2], 5)) } else { String::new() };
    let any = if resist().is_some() { format!("{any}; resolves T1 {} by T2 {} by T3 {}", pc(st.res[0], 5), pc(st.res[1], 5), pc(st.res[2], 5)) } else { any };
    format!("T1 {}   by T2 {}   by T3 {}   score {}   (win {}/{}/{}, Necro {}/{}/{}; not found {}, free backup by T2 {}{})",
        pc(st.by[0], 5), pc(st.by[1], 5), pc(st.by[2], 5), pc(st.score, 5), pc(st.win[0], 5), pc(st.win[1], 5), pc(st.win[2], 5),
        pc(st.necro[0], 5), pc(st.necro[1], 5), pc(st.necro[2], 5), pc(st.stuck[2], 4), pc(st.free[1], 5), any)
        + &if st.breach[2] > 0.0 { format!("   (natural Breach T1 {} by T2 {} by T3 {}, % of games)", pc(st.breach[0], 5), pc(st.breach[1], 5), pc(st.breach[2], 5)) } else { String::new() }
}
/// A plain list of names: "4 Dark Ritual" or "Dark Ritual", # comments, ~~ headers skipped, #KIND kept.
fn read_list(file: &Path) -> Vec<String> {
    let txt = std::fs::read_to_string(file).unwrap_or_else(|e| { eprintln!("{}: {e}", file.display()); std::process::exit(1) });
    let comment = regex::Regex::new(r"\s+#.*$").unwrap();
    let kind = regex::Regex::new(r"^#[A-Z0-9_]+$").unwrap();
    let counted = regex::Regex::new(r"^(\d+)\s+(.+)$").unwrap();
    let mut out = Vec::new();
    for raw in txt.split('\n') {
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        let l = comment.replace(raw, "");
        let l = l.trim();
        if l.is_empty() || l.starts_with("~~") || (l.starts_with('#') && !kind.is_match(l)) { continue; }
        let name = match counted.captures(l) { Some(m) => m.get(2).unwrap().as_str().to_string(), None => l.to_string() };
        out.push(name.split(" // ").next().unwrap().trim().to_string());
    }
    out
}
fn load_names(file: &Path, db: &CardDb) -> Vec<String> {
    sim::load_deck(file, db).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(1) }).names
}
fn uniq(v: &[String]) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    v.iter().filter(|n| seen.insert(n.as_str())).cloned().collect()
}

struct ClimbOpts { games: usize, verify: usize, z: f64, rounds: usize }
/// See the notes at the top of the file. Returns the final list and a log of the swaps kept.
fn climb(lab: &mut Lab, base: &[String], cands: &[String], keep: &[String], o: &ClimbOpts) -> (Vec<String>, Vec<Value>) {
    let mut cur = base.to_vec();
    let mut pool: Vec<String> = cands.iter().filter(|n| !cur.contains(n)).cloned().collect();
    let mut log: Vec<Value> = Vec::new();
    let locked = |n: &str| n == "Griselbrand" || keep.iter().any(|k| k == n);
    for round in 1..=o.rounds {
        let b0 = lab.one(&cur, o.games);
        let free: Vec<String> = uniq(&cur).into_iter().filter(|n| !locked(n)).collect();
        if free.is_empty() || pool.is_empty() { break; }
        let cut_lists: Vec<Vec<String>> = free.iter().map(|n| swap(&cur, n, BLANK)).collect();
        let cut_res = lab.run(&cut_lists, o.games);
        let mut cuts: Vec<(String, f64)> = free.iter().zip(&cut_res).map(|(n, r)| (n.clone(), diff(&b0, r).d)).collect();
        cuts.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        let slot = cuts[0].0.clone();
        let empty = lab.one(&swap(&cur, &slot, BLANK), o.games);
        let add_lists: Vec<Vec<String>> = pool.iter().map(|n| swap(&cur, &slot, n)).collect();
        let add_res = lab.run(&add_lists, o.games);
        let mut adds: Vec<(String, f64)> = pool.iter().zip(&add_res).map(|(n, r)| (n.clone(), diff(r, &empty).d)).collect();
        adds.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        println!("round {round}: {}", line(&stats(&lab.one(&cur, o.verify))));
        let (mut kept, mut misses, mut ci) = (0, 0, 0);
        for (a, av) in &adds {
            if ci >= cuts.len() || misses >= 4 { break; }
            let (c, cv) = &cuts[ci];
            if av - cv <= 0.0003 { break; }
            let next = swap(&cur, c, a);
            let x = diff(&lab.one(&next, o.verify), &lab.one(&cur, o.verify));
            let ok = x.d > o.z * x.se;
            println!("  {} {} -> {}   expected {} ({} - {}), measured {} +/- {}   by T2 {}", if ok { "swap" } else { "    no" }, c, a, sg(av - cv), sg(*av), sg(*cv),
                sg(x.d), to_fixed(100.0 * x.se, 2), sg(x.by[1]));
            if ok {
                log.push(json!({ "round": round, "out": c, "in": a, "x": diff_json(&x) }));
                pool.retain(|n| n != a);
                if !c.starts_with('#') { pool.push(c.clone()); }
                cur = next;
                kept += 1; misses = 0; ci += 1;
            } else { misses += 1; }
        }
        if kept == 0 { break; }
    }
    (cur, log)
}

/// research/26_verify_mull: the kind of a kept hand by the line of its keep (`optimize guide` / `calib`): the attempt's turn,
/// its kind (polymorph, reanimation, Necropotence) and its protection at the attempt as the planner sees it. With V.
fn hand_key(g: &mut Game, k: &[u8]) -> Option<(f64, String)> {
    let (v, line) = g.line_v(k)?;
    let a = line.last();
    let turn = sim::line_turn(&line, &sim::mk_state(k));
    let win = if a.k == sim::BESEECH as i32 { a.x } else { a.k };
    let kind = if line.necro || win == sim::NECRO as i32 { "Necropotence" }
        else if [sim::REANIMATE, sim::ANIMATE, sim::EXHUME, sim::SHALLOW, sim::GORYO, sim::NECROMANCY].iter().any(|&x| x as i32 == win) { "reanimation" }
        else { "polymorph" };
    let bk = a.bk;
    let free = (bk & (sim::P_FOW | sim::P_PACT | sim::P_FIERCE | sim::P_SWAT | sim::P_MISDIR | sim::P_CMDR | sim::P_FON | sim::P_SHOAL)).count_ones();
    let soft = (bk & (sim::P_CTRU | sim::P_BLAST | sim::P_DAZE | sim::P_MISSTEP | sim::P_GRID | sim::P_FLAIL | sim::P_BAUBLE)).count_ones();
    let prot = if bk & sim::P_UNC != 0 { "uncounterable" } else if free + soft == 0 { "bare" } else if free == 0 { "paid/Daze/Misstep only" } else if free + soft == 1 { "1 free" } else { "free + more" };
    Some((v, format!("turn {turn} {kind}, {prot}")))
}

fn usage() -> ! {
    println!("{}", include_str!("optimize.rs").lines().take_while(|l| l.starts_with("//!")).map(|l| l.trim_start_matches("//!").strip_prefix(' ').unwrap_or("")).collect::<Vec<_>>().join("\n"));
    std::process::exit(1)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = args.first().cloned().unwrap_or_default();
    let opts = pool::parse_args(&args[args.len().min(1)..]);
    if !["stats", "cuts", "adds", "cmp", "climb", "packs", "whatif", "rescore", "weights", "mull", "guide", "calib"].contains(&mode.as_str()) || (mode != "weights" && pool::opt(&opts, "deck").is_none()) { usage(); }
    let mut cfg = Cfg::default();
    for k in Cfg::KEYS { if let Some(v) = pool::opt(&opts, k) { cfg.set(k, v); } }
    if mode != "weights" && mode != "rescore" { sim::default_win_weights(&mut cfg, pool::opt(&opts, "winWeights").is_some()); } // research/25: on unless --winWeights false
    if pool::opt(&opts, "weights").is_some() || pool::opt(&opts, "necroWeight").is_some() || pool::opt(&opts, "noBackup").is_some() {
        let mut w = DEFAULT_WEIGHTS;
        if let Some(t) = pool::opt(&opts, "weights") {
            let v: Vec<f64> = t.split(',').map(|x| x.trim().parse().unwrap_or(f64::NAN)).collect();
            if v.len() != 3 || v.iter().any(|x| x.is_nan()) { eprintln!("--weights takes three numbers, for example 1,1,0.25"); std::process::exit(1); }
            w = [0.0, v[0], v[1], v[2]];
        }
        WEIGHTS.set((w, pool::opt_num(&opts, "necroWeight", 1.0), pool::opt_num(&opts, "noBackup", 1.0))).ok();
    }
    let classes = pool::opt(&opts, "attemptClasses") != Some("false");
    if let Some(f) = pool::opt(&opts, "resist") {
        let sw = pool::opt(&opts, "staffWarned").unwrap_or("central");
        let key = match sw { "central" | "true" => Some("staff_warned"), "low" => Some("staff_warned_low"), "high" => Some("staff_warned_high"), "false" => None,
            _ => { eprintln!("--staffWarned takes central, low, high or false"); std::process::exit(1) } };
        let v0: Value = serde_json::from_str(&std::fs::read_to_string(f).unwrap()).unwrap();
        let on = classes && key.map_or(false, |k| v0.get(k).is_some());
        if on { STAFF_WARNED_KEY.set(key.unwrap().to_string()).ok(); }
        STAFF_WARNED.set(on).ok();
        RESIST.set(Some(resist_table(f, classes))).ok();
        if pool::opt(&opts, "typed") == Some("true") { TYPED.set(typed_load(f, classes, pool::opt_num(&opts, "symGift", 0.5))).ok(); }
        let v: Value = serde_json::from_str(&std::fs::read_to_string(f).unwrap()).unwrap();
        STAFF_UNC.set(classes && v["pods"].get("cls_staff_bf").is_some() && v.get("pods_unc").is_some()).ok();
    }
    // weights (research/25_win_weights): V's table for the engine. P(resolve) for every (uncounterable, class, turn, protection
    // cell) exactly as `stats` scores an attempt with this --resist file (Staff models included); the after-attempt values of
    // one pod from `rogsim-after rate ... --values`.
    if mode == "weights" {
        if resist().is_none() { eprintln!("weights needs --resist <scn.json>"); std::process::exit(1); }
        let (Some(af), Some(out)) = (pool::opt(&opts, "after"), pool::opt(&opts, "out")) else { eprintln!("weights needs --after <values.json> and --out <file>"); std::process::exit(1) };
        let pod = pool::opt(&opts, "pod").unwrap_or("3farm_removal");
        let av: Value = serde_json::from_str(&std::fs::read_to_string(af).unwrap_or_else(|e| { eprintln!("--after {af}: {e}"); std::process::exit(1) })).expect("--after: not JSON");
        let pv = av["pods"].get(pod).unwrap_or_else(|| { eprintln!("--after {af}: no pod {pod}"); std::process::exit(1) });
        let round = |x: f64| (x * 1e6).round() / 1e6;
        let mut res = Vec::new();
        for unc in 0..2u32 {
            let mut cl = Vec::new();
            for c in 0..WW_NCLS as u32 {
                let mut tt = Vec::new();
                for turn in 1..=3u32 {
                    let necro = c == 1 || c == 9;
                    let row: Vec<Value> = (0..256u32).map(|cell| json!(round(resolves(turn | if necro { 4 } else { 0 } | if unc == 1 { 128 } else { 0 } | (cell << 8) | (c << 17))))).collect();
                    tt.push(Value::Array(row));
                }
                cl.push(Value::Array(tt));
            }
            res.push(Value::Array(cl));
        }
        let ww = json!({ "pod": pod, "resist": pool::opt(&opts, "resist").unwrap(), "after_from": af, "list": av["list"], "cycle": av["cycle"],
            "classes": CLASS_KEYS[..WW_NCLS].to_vec(), "gris": pv["gris"], "necro": pv["necro"], "breach": pv["breach"], "late": pv["late"],
            "before": pv.get("before").cloned().unwrap_or(Value::Null), "resolve": Value::Array(res) });
        std::fs::write(out, serde_json::to_string(&ww).unwrap()).expect("write weights");
        let w = sim::WinWeights::load(out).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(1) });
        // a small summary: V by turn and protection for the main classes
        let cells: [(&str, sim::Bk); 7] = [("none", 0), ("1-mana", sim::P_CTRU), ("Daze", sim::P_DAZE), ("Misstep", sim::P_MISSTEP), ("1 free", sim::P_FOW), ("1 free+1-mana", sim::P_FOW | sim::P_CTRU), ("2 free", sim::P_FOW | sim::P_PACT)];
        for (name, c, br) in [("Polymorph (blue)", 2u32, false), ("Transmogrify (red)", 3, false), ("Reanimate", 7, false), ("Necropotence", 1, false)] {
            println!("V {name}:  {}", cells.iter().map(|(n, _)| format!("{n:>14}")).collect::<String>());
            for t in 1..=3 { println!("  turn {t}          {}", cells.iter().map(|(_, b)| format!("{:>14.3}", w.value(c, br, t, *b))).collect::<String>()); }
        }
        println!("written to {out}");
        return;
    }
    // rescore (research/18_overnight): the games of a stats --dump file scored against another --resist file, without playing
    // them again. The result words do not depend on the opponents' table, so this gives what `stats` with that table would
    // (the same "base", and the same --dump bytes). --from dump.bin; --deck and --seed are only written into the JSON.
    if mode == "rescore" {
        let Some(from) = pool::opt(&opts, "from") else { eprintln!("rescore needs --from <dump.bin>"); std::process::exit(1) };
        let raw = std::fs::read(from).unwrap_or_else(|e| { eprintln!("--from {from}: {e}"); std::process::exit(1) });
        if raw.len() % 8 != 0 { eprintln!("--from {from}: not a dump file"); std::process::exit(1); }
        let buf: Vec<u32> = raw.chunks_exact(8).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
        let s0 = stats(&buf);
        let mut json = Map::new();
        json.insert("mode".into(), json!("stats"));
        json.insert("deck".into(), json!(pool::opt(&opts, "deck").unwrap()));
        json.insert("games".into(), json!(buf.len()));
        json.insert("seed".into(), json!(js_to_u32(pool::opt_num(&opts, "seed", 777.0))));
        json.insert("base".into(), st_json(&s0));
        println!("{} games rescored\n  {}", locale_int(buf.len() as i64), line(&s0));
        if let Some(f) = pool::opt(&opts, "dump") {
            let mut bytes = Vec::with_capacity(8 * buf.len());
            for &b in buf.iter() { bytes.extend_from_slice(&b.to_le_bytes()); bytes.extend_from_slice(&(resolves(b) as f32).to_le_bytes()); }
            std::fs::write(f, bytes).expect("write dump");
            write_bow(f, &buf);
        }
        if let Some(f) = pool::opt(&opts, "json") { std::fs::write(f, pool::json_pretty(&Value::Object(json), 1)).expect("write json"); }
        return;
    }
    let games = pool::opt_num(&opts, "games", 4000.0) as usize;
    let seed = js_to_u32(pool::opt_num(&opts, "seed", 777.0));
    let threads = pool::opt_num(&opts, "threads", pool::default_threads() as f64) as usize;
    let deck_arg = pool::opt(&opts, "deck").unwrap().to_string();
    let db = sim::load_cards();
    let base = load_names(&std::path::absolute(&deck_arg).unwrap(), &db);
    let t0 = Instant::now();
    let mut json = Map::new();
    json.insert("mode".into(), json!(mode));
    json.insert("deck".into(), json!(deck_arg));
    json.insert("games".into(), json!(games));
    json.insert("seed".into(), json!(seed));

    if mode == "mull" {
        let deck = to_deck(&base, &db, &cfg).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(1) });
        if cfg.win_weights.is_none() { eprintln!("mull needs --winWeights <file>"); std::process::exit(1); }
        let m = sim::mull_values_for(&deck, &cfg);
        println!("{}", m.iter().map(|x| format!("{x:.6}")).collect::<Vec<_>>().join(","));
        eprintln!("({} s)", to_fixed(t0.elapsed().as_secs_f64(), 1));
        if let Some(f) = pool::opt(&opts, "json") { std::fs::write(f, serde_json::to_string(&json!({ "deck": deck_arg, "mull_values": m })).unwrap()).expect("write json"); }
        return;
    }
    // guide (research/26_verify_mull): what the mulligans by V keep and throw back, by kind of hand. Random sevens at each
    // mulligan level (the first seven, the free mulligan's, then keep 6, 5, 4), each sorted by the line of its best keep:
    // the attempt's turn, its kind and its protection. Per kind: share, kept %, mean V; then example hands.
    // calib (research/26_verify_mull): is V of a hand what the game then makes of it? Every first seven is kept (no
    // mulligan), V of it is taken as the mulligan would, the game is played as usual, and the game's worth is scored with
    // the same table: r x after + (1 - r) x late for its attempt (late without one), as rogsim-after rate scores it.
    // Per kind of hand (see hand_key): games, mean V, mean worth.
    if mode == "calib" {
        let deck = to_deck(&base, &db, &cfg).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(1) });
        let Some(ww) = cfg.win_weights.clone() else { eprintln!("calib needs win weights"); std::process::exit(1) };
        let games = pool::opt_num(&opts, "games", 20000.0) as usize;
        let keep_n = pool::opt_num(&opts, "keepN", 7.0) as usize;
        let per = games.div_ceil(threads.max(1));
        let parts: Vec<Vec<(String, f64, f64)>> = std::thread::scope(|sc| {
            let hs: Vec<_> = (0..threads.max(1)).map(|ti| { let (deck, cfg, ww) = (&deck, &cfg, &ww); sc.spawn(move || {
                let mut ctx = sim::make_ctx(deck, cfg);
                let mut out = Vec::new();
                for i in ti * per..((ti + 1) * per).min(games) {
                    let mut g = Game::new(deck, cfg, &mut ctx, Rng::new(seed_of(seed, i)));
                    let seven: Vec<u8> = (0..7).map(|_| { let k = g.lib[g.rng.below(g.lib.len())]; g.take(k); k }).collect();
                    // --keepN n < 7: the best n by V (the rule's bottoming); a seven with no sure line keeps the n of highest
                    // card priority (as the floor does); the rest go to the bottom
                    let hand: Vec<u8> = if keep_n >= 7 { seven.clone() } else {
                        match g.keep_v(&seven, keep_n) { Some((k, _)) => k, None => { let mut o = seven.clone(); o.sort_by_key(|&k| -(sim::KEEP_PRI[k as usize] as i32)); o.truncate(keep_n); o } }
                    };
                    let (v, key) = hand_key(&mut g, &hand).unwrap_or((ww.late, "no sure line by turn 3".to_string()));
                    let mut rec = sim::Rec::default();
                    g.ctx.want_backup = cfg.prefer_backup;
                    g.play(&hand, &mut rec);
                    let w = if rec.turn >= 1 && rec.turn <= 3 && !rec.gris_stuck {
                        ww.value(sim::attempt_class_of(rec.win, rec.beseech, rec.staff_new, rec.breach), rec.breach, rec.turn, rec.bk)
                    } else { ww.late };
                    out.push((key, v, w));
                }
                out
            }) }).collect();
            hs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        let mut cat: std::collections::BTreeMap<String, (usize, f64, f64, f64)> = Default::default();
        let (mut tv, mut tw) = (0.0, 0.0);
        for (k, v, w) in parts.into_iter().flatten() { let e = cat.entry(k).or_insert((0, 0.0, 0.0, 0.0)); e.0 += 1; e.1 += v; e.2 += w; e.3 += w * w; tv += v; tw += w; }
        println!("{games} first sevens, {keep_n} kept and played; worth by the table {}", ww.file);
        println!("  {:<48} {:>7} {:>8} {:>8} {:>8} {:>7}", "kind of hand (line of the seven)", "share", "mean V", "worth", "w - V", "+/-");
        let mut rows: Vec<_> = cat.iter().collect();
        rows.sort_by(|a, b| b.1 .0.cmp(&a.1 .0));
        for (k, (n, sv, sw, sw2)) in rows {
            let n_ = *n as f64; let mw = sw / n_; let se = ((sw2 / n_ - mw * mw).max(0.0) / n_).sqrt();
            println!("  {:<48} {:6.1}% {:8.3} {:8.3} {:+8.3} {:7.3}", k, 100.0 * n_ / games as f64, sv / n_, mw, mw - sv / n_, se);
        }
        println!("  {:<48} {:6.1}% {:8.3} {:8.3} {:+8.3}", "all", 100.0, tv / games as f64, tw / games as f64, (tw - tv) / games as f64);
        return;
    }
    if mode == "guide" {
        let deck = to_deck(&base, &db, &cfg).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(1) });
        if cfg.win_weights.is_none() { eprintln!("guide needs win weights"); std::process::exit(1); }
        let hands = pool::opt_num(&opts, "hands", 20000.0) as usize;
        let shown = pool::opt_num(&opts, "show", 3.0) as usize;
        let m = sim::mull_values_for(&deck, &cfg);
        let namer = sim::Namer::for_deck(&deck);
        let nm = |v: &[u8]| v.iter().map(|&k| namer.name(k as i32)).collect::<Vec<_>>().join(", ");
        println!("thresholds (expected V of mulliganing again): {}", m.iter().map(|x| format!("{x:.3}")).collect::<Vec<_>>().join(" / "));
        for l in 0..=4i32 {
            let keep_n = Game::keep_size(l);
            let thr = m.get(l as usize + 1).copied().unwrap_or(f64::NEG_INFINITY);
            // (category -> (n, kept, sum V, examples kept, examples thrown))
            let mut cat: std::collections::BTreeMap<String, (usize, usize, f64, Vec<String>, Vec<String>)> = Default::default();
            let mut ctx = sim::make_ctx(&deck, &cfg);
            for i in 0..hands {
                let mut g = Game::new(&deck, &cfg, &mut ctx, Rng::new(seed ^ ((i as u32).wrapping_add(1)).wrapping_mul(0x9E37_79B1) ^ ((l as u32) << 24)));
                let seven: Vec<u8> = (0..7).map(|_| { let k = g.lib[g.rng.below(g.lib.len())]; g.take(k); k }).collect();
                let kv = g.keep_v(&seven, keep_n);
                let (key, v, kept, text) = match kv {
                    None => ("no sure line by turn 3".to_string(), 0.0, false, nm(&seven)),
                    Some((k, v)) => {
                        let (_, key) = hand_key(&mut g, &k).expect("the keep has a line");
                        let out: Vec<u8> = { let mut r = seven.clone(); for x in &k { if let Some(p) = r.iter().position(|y| y == x) { r.remove(p); } } r };
                        let text = if out.is_empty() { nm(&k) } else { format!("{}  | bottom: {}", nm(&k), nm(&out)) };
                        (key, v, v >= thr || keep_n <= cfg.floor as usize, text)
                    }
                };
                let e = cat.entry(key).or_insert((0, 0, 0.0, vec![], vec![]));
                e.0 += 1; e.2 += v;
                if kept { e.1 += 1; if e.3.len() < shown { e.3.push(format!("V {v:.3}: {text}")); } } else if e.4.len() < shown { e.4.push(format!("V {v:.3}: {text}")); }
            }
            let label = ["first seven", "free mulligan, seven", "keep 6", "keep 5", "keep 4"][l as usize];
            println!("\n=== {label} (keep {keep_n}); kept when V >= {thr:.3}");
            let mut rows: Vec<_> = cat.iter().collect();
            rows.sort_by(|a, b| b.1 .0.cmp(&a.1 .0));
            let kept_all: usize = rows.iter().map(|r| r.1 .1).sum();
            println!("  kept overall: {:.1}%", 100.0 * kept_all as f64 / hands as f64);
            for (k, (n, kept, sv, _, _)) in &rows {
                println!("  {:<48} {:5.1}% of hands   kept {:5.1}%   mean V {:.3}", k, 100.0 * *n as f64 / hands as f64, 100.0 * *kept as f64 / *n as f64, sv / *n as f64);
            }
            for (k, (n, _, _, ek, et)) in &rows {
                if (*n as f64) < 0.01 * hands as f64 { continue; }
                println!("  -- {k}");
                for x in ek { println!("     KEEP      {x}"); }
                for x in et { println!("     MULLIGAN  {x}"); }
            }
        }
        return;
    }
    if mode == "whatif" {
        let Some(alt) = pool::opt(&opts, "alt") else { eprintln!("whatif needs --alt key=value[,key=value]"); std::process::exit(1) };
        let mut cfg2 = cfg.clone();
        for kv in alt.split(',') {
            let ok = kv.split_once('=').map(|(k, v)| Cfg::KEYS.contains(&k.trim()) && cfg2.set(k.trim(), v.trim())).unwrap_or(false);
            if !ok { eprintln!("--alt: not a setting: {kv}"); std::process::exit(1); }
        }
        let a = run_lists(&[base.clone()], &db, &cfg, seed, games, threads).pop().unwrap();
        let b = run_lists(&[base.clone()], &db, &cfg2, seed, games, threads).pop().unwrap();
        let (sa, sb, x, m) = (stats(&a), stats(&b), diff(&b, &a), moves(&a, &b));
        println!("{deck_arg}  ({} cards, {} games)\n  as set:      {}\n  {}:  {}\n\n  second minus first: score {} +/- {}   T1 {} +/- {}   by T2 {} +/- {}   by T3 {} +/- {}\n", base.len(), locale_int(a.len() as i64),
            line(&sa), alt, line(&sb), sg(x.d), to_fixed(100.0 * x.se, 2), sg(x.by[0]), to_fixed(100.0 * x.se_by[0], 2), sg(x.by[1]), to_fixed(100.0 * x.se_by[1], 2),
            sg(x.by[2]), to_fixed(100.0 * x.se_by[2], 2));
        print_moves(&m, "as set", alt);
        show_games(&opts, &a, &b, &to_deck(&base, &db, &cfg).unwrap(), &cfg, &to_deck(&base, &db, &cfg2).unwrap(), &cfg2, seed, "as set", alt);
        json.insert("base".into(), st_json(&sa));
        json.insert("alt".into(), json!(alt));
        json.insert("other".into(), st_json(&sb));
        json.insert("diff".into(), diff_json(&x));
        json.insert("moves".into(), moves_json(&m));
        if let Some(f) = pool::opt(&opts, "json") { std::fs::write(f, pool::json_pretty(&Value::Object(json), 1)).expect("write json"); }
        println!("\n({} s, {} games simulated on {threads} threads)", to_fixed(t0.elapsed().as_secs_f64(), 0), locale_int(2 * a.len() as i64));
        return;
    }
    if mode == "climb" {
        let Some(cands) = pool::opt(&opts, "cands") else { eprintln!("climb needs --cands <file>"); std::process::exit(1) };
        let cands = uniq(&read_list(&std::path::absolute(cands).unwrap()));
        let keep = pool::opt(&opts, "keep").map(|f| read_list(&std::path::absolute(f).unwrap())).unwrap_or_default();
        for n in cands.iter().chain(&keep) { if !n.starts_with('#') && !db.contains_key(n) { eprintln!("Unknown card: {n}"); std::process::exit(1); } }
        let o = ClimbOpts { games, verify: pool::opt_num(&opts, "verify", 20000.0) as usize, z: pool::opt_num(&opts, "z", 1.5), rounds: pool::opt_num(&opts, "rounds", 12.0) as usize };
        let mut lab = Lab { db: &db, cfg: &cfg, seed, threads, memo: HashMap::new(), sims: 0 };
        println!("{deck_arg}  ({} cards; {} games to rank, {} to check each swap)", base.len(), locale_int(o.games as i64), locale_int(o.verify as i64));
        let (fin, log) = climb(&mut lab, &base, &cands, &keep, &o);
        let (b0, b1) = (lab.one(&base, o.verify), lab.one(&fin, o.verify));
        let x = diff(&b1, &b0);
        println!("\nbefore: {}\nafter:  {}\n  after minus before: score {} +/- {}   T1 {}   by T2 {}   by T3 {}", line(&stats(&b0)), line(&stats(&b1)), sg(x.d), to_fixed(100.0 * x.se, 2),
            sg(x.by[0]), sg(x.by[1]), sg(x.by[2]));
        let out_cards: Vec<&String> = base.iter().filter(|n| !fin.contains(n)).collect();
        let in_cards: Vec<&String> = fin.iter().filter(|n| !base.contains(n)).collect();
        println!("\nout ({}): {}\nin  ({}): {}", out_cards.len(), out_cards.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "), in_cards.len(),
            in_cards.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "));
        if let Some(out) = pool::opt(&opts, "out") {
            let title = pool::opt(&opts, "title").unwrap_or("Climbed list").to_string();
            let cmd = sim::load_deck(&std::path::absolute(&deck_arg).unwrap(), &db).map(|d| d.commanders).unwrap_or_default();
            let mut sorted = fin.clone();
            sorted.sort();
            let mut txt = format!("# {title}\n~~Commanders~~\n");
            for c in &cmd { txt += &format!("1 {c}\n"); }
            txt += "\n~~Mainboard~~\n";
            for c in &sorted { txt += &format!("1 {c}\n"); }
            if let Some(dir) = Path::new(out).parent() { std::fs::create_dir_all(dir).ok(); }
            std::fs::write(out, txt).expect("write list");
            println!("\nwritten to {out}");
        }
        json.insert("base".into(), st_json(&stats(&b0)));
        json.insert("final".into(), st_json(&stats(&b1)));
        json.insert("diff".into(), diff_json(&x));
        json.insert("swaps".into(), Value::Array(log));
        json.insert("list".into(), json!(fin));
        if let Some(f) = pool::opt(&opts, "json") { std::fs::write(f, pool::json_pretty(&Value::Object(json), 1)).expect("write json"); }
        println!("\n({} s, {} games simulated on {threads} threads)", to_fixed(t0.elapsed().as_secs_f64(), 0), locale_int(lab.sims as i64));
        return;
    }
    // every list this mode needs, deduplicated, then one parallel run over all of them
    let mut lists: Vec<Vec<String>> = Vec::new();
    let mut index: HashMap<Vec<String>, usize> = HashMap::new();
    let mut want = |l: Vec<String>| -> usize { *index.entry(l.clone()).or_insert_with(|| { lists.push(l); lists.len() - 1 }) };
    let i_base = want(base.clone());
    enum Plan { Stats, Cuts(Vec<(String, usize)>), Adds(String, usize, Vec<(String, usize)>), Cmp(String, usize), Packs(Vec<(String, bool, usize)>) }
    let plan = match mode.as_str() {
        "cuts" => {
            let keep = pool::opt(&opts, "keep").map(|f| read_list(&std::path::absolute(f).unwrap())).unwrap_or_default();
            for n in &keep { if !base.contains(n) { eprintln!("(--keep: {n} is not in the list)"); } }
            let rows: Vec<String> = uniq(&base).into_iter().filter(|n| !keep.contains(n)).collect();
            if !keep.is_empty() { println!("{} cards measured, {} kept without measuring", rows.len(), uniq(&base).len() - rows.len()); }
            Plan::Cuts(rows.into_iter().map(|n| { let i = want(swap(&base, &n, BLANK)); (n, i) }).collect())
        }
        "adds" => {
            let (Some(cands), Some(slot)) = (pool::opt(&opts, "cands"), pool::opt(&opts, "slot")) else {
                eprintln!("adds needs --cands <file> and --slot \"<card in the list>\""); std::process::exit(1)
            };
            let empty = want(swap(&base, slot, BLANK));
            let cands: Vec<String> = uniq(&read_list(&std::path::absolute(cands).unwrap())).into_iter().filter(|n| !base.contains(n)).collect();
            let rows = cands.into_iter().map(|n| { let i = want(swap(&base, slot, &n)); (n, i) }).collect();
            Plan::Adds(slot.to_string(), empty, rows)
        }
        "cmp" => {
            let with = pool::opt(&opts, "with").unwrap_or_else(|| { eprintln!("cmp needs --with <file>"); std::process::exit(1) }).to_string();
            let other = load_names(&std::path::absolute(&with).unwrap(), &db);
            if other.len() != base.len() { eprintln!("the two lists are not the same size"); std::process::exit(1); }
            // line the second list up with the first: shared cards keep their position, so the same shuffle deals them the same way
            let mut left = other.clone();
            let mut aligned: Vec<Option<String>> = base.iter().map(|n| left.iter().position(|x| x == n).map(|i| left.remove(i))).collect();
            for a in aligned.iter_mut() { if a.is_none() { *a = Some(left.remove(0)); } }
            let aligned: Vec<String> = aligned.into_iter().map(|a| a.unwrap()).collect();
            Plan::Cmp(with, want(aligned))
        }
        "packs" => {
            let file = pool::opt(&opts, "packs").unwrap_or_else(|| { eprintln!("packs needs --packs <file>"); std::process::exit(1) });
            let txt = std::fs::read_to_string(file).unwrap_or_else(|e| { eprintln!("{file}: {e}"); std::process::exit(1) });
            let bad = |l: &str, why: &str| -> ! { eprintln!("{file}: {why}: {l}"); std::process::exit(1) };
            let names = |t: &str| -> Vec<String> { t.split(';').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect() };
            let mut rows = Vec::new();
            for raw in txt.lines() {
                let l = raw.trim();
                if l.is_empty() || l.starts_with('#') { continue; }
                let Some((kind, rest)) = l.split_once(' ') else { bad(l, "expected \"cut Name: cards\" or \"add Name: cards => cards\"") };
                let Some((label, spec)) = rest.split_once(':') else { bad(l, "no colon after the name") };
                if kind != "cut" && kind != "add" { bad(l, "a line starts with cut or add"); }
                let (outs, ins) = match spec.split_once("=>") { Some((a, b)) => (names(a), names(b)), None => (names(spec), Vec::new()) };
                if ins.len() > outs.len() || (kind == "add" && ins.is_empty()) { bad(l, "more cards in than out, or nothing to add"); }
                let mut v = base.clone();
                for o in &outs { if !v.contains(o) { bad(l, &format!("{o} is not in the list")); } }
                for n in &ins { if !n.starts_with('#') && (!db.contains_key(n) || (base.contains(n) && !outs.contains(n))) { bad(l, &format!("{n} is unknown or already in the list")); } }
                for (j, o) in outs.iter().enumerate() { v = swap(&v, o, ins.get(j).map_or(BLANK, |x| x.as_str())); }
                rows.push((label.trim().to_string(), kind == "add", want(v)));
            }
            Plan::Packs(rows)
        }
        _ => Plan::Stats,
    };
    // --stop (cuts and adds): rounds of games; a card whose value is known well enough gets no more of them
    let early = pool::opt(&opts, "stop").is_some() && matches!(plan, Plan::Cuts(_) | Plan::Adds(..));
    let mut sims = lists.len() * games;
    let res = if !early { run_lists(&lists, &db, &cfg, seed, games, threads) } else {
        let (round, tol, rel) = ((pool::opt_num(&opts, "round", 2000.0) as usize).max(CHUNK), pool::opt_num(&opts, "tol", 0.04) / 100.0, pool::opt_num(&opts, "rel", 0.1));
        // each row is a pair of lists (with the card, without it); a list is played for as long as a row needs it
        let pairs: Vec<(usize, usize)> = match &plan {
            Plan::Cuts(r) => r.iter().map(|(_, i)| (i_base, *i)).collect(),
            Plan::Adds(_, empty, r) => r.iter().map(|(_, i)| (*i, *empty)).collect(),
            _ => unreachable!(),
        };
        let wmax = weights().0.iter().cloned().fold(0.0, f64::max);
        let mut res: Vec<Vec<u32>> = vec![Vec::new(); lists.len()];
        let mut open = vec![true; pairs.len()];
        let mut done = 0;
        sims = 0;
        while done < games && (open.iter().any(|&o| o) || done == 0) {
            let to = (done + round).min(games);
            let mut need = vec![false; lists.len()];
            need[i_base] = done == 0; // the list's own numbers come from the first round at least
            for (j, &(a, b)) in pairs.iter().enumerate() { if open[j] { need[a] = true; need[b] = true; } }
            let idx: Vec<usize> = (0..lists.len()).filter(|&i| need[i]).collect();
            let part = run_range(&idx.iter().map(|&i| lists[i].clone()).collect::<Vec<_>>(), &db, &cfg, seed, done, to, threads);
            sims += idx.len() * (to - done);
            for (i, p) in idx.into_iter().zip(part) { res[i].extend(p); }
            done = to;
            for (j, &(a, b)) in pairs.iter().enumerate() {
                if !open[j] { continue; }
                let x = diff(&res[a][..done], &res[b][..done]);
                // a card that changed no game so far has a +/- of zero, which says nothing yet: count it as if three games had changed
                let floor = 3f64.sqrt() * wmax / done as f64;
                if x.se.max(floor) <= tol.max(rel * x.d.abs()) { open[j] = false; }
            }
        }
        res
    };
    let b0 = &res[i_base];
    let s0 = stats(b0);
    println!("{deck_arg}  ({} cards, {} games)\n  {}\n", base.len(), locale_int(b0.len() as i64), line(&s0));
    json.insert("base".into(), st_json(&s0));
    // --dump file (stats): every game of the list, 8 bytes each: the result word (u32, see sim_chunk) and the chance that its
    // attempt resolves (f32; 1 without --resist), little-endian, in game order. For standard errors from one run, and paired
    // ones between lists run on the same --seed.
    if let (Plan::Stats, Some(f)) = (&plan, pool::opt(&opts, "dump")) {
        let mut bytes = Vec::with_capacity(8 * b0.len());
        for &b in b0.iter() { bytes.extend_from_slice(&b.to_le_bytes()); bytes.extend_from_slice(&(resolves(b) as f32).to_le_bytes()); }
        std::fs::write(f, bytes).expect("write dump");
        write_bow(f, &b0);
    }
    match plan {
        Plan::Stats => {}
        Plan::Cuts(_) | Plan::Adds(..) => {
            let mut rows: Vec<(String, Diff)> = match plan {
                Plan::Cuts(r) => {
                    println!("What each card adds (the list as it is, minus the list with that card replaced by a blank), percentage points:");
                    r.into_iter().map(|(n, i)| { let m = b0.len().min(res[i].len()); (n, diff(&b0[..m], &res[i][..m])) }).collect()
                }
                Plan::Adds(slot, empty, r) => {
                    println!("What each candidate adds in the slot of {slot} (against a blank there), percentage points:");
                    r.into_iter().map(|(n, i)| { let m = res[i].len().min(res[empty].len()); (n, diff(&res[i][..m], &res[empty][..m])) }).collect()
                }
                _ => unreachable!(),
            };
            // (b.d - a.d) as a JavaScript comparator: stable, NaN counts as equal
            rows.sort_by(|a, b| b.1.d.partial_cmp(&a.1.d).unwrap_or(std::cmp::Ordering::Equal));
            println!("  card                              score    +/-      T1    by T2   by T3{}", if early { "    games" } else { "" });
            for (name, x) in &rows {
                println!("  {}{}{}{}{}{}{}", pad_end(name, 32), pad_start(&sg(x.d), 7), pad_start(&to_fixed(100.0 * x.se, 2), 7),
                    pad_start(&sg(x.by[0]), 8), pad_start(&sg(x.by[1]), 8), pad_start(&sg(x.by[2]), 8), if early { pad_start(&locale_int(x.n as i64), 9) } else { String::new() });
            }
            json.insert("rows".into(), Value::Array(rows.iter().map(|(n, x)| if early { json!({ "name": n, "x": diff_json(x), "games": x.n }) } else { json!({ "name": n, "x": diff_json(x) }) }).collect()));
        }
        Plan::Cmp(with, i1) => {
            let b1 = &res[i1];
            let x = diff(b1, b0);
            let s1 = stats(b1);
            println!("{with}\n  {}\n\n  second minus first: score {} +/- {}   T1 {} +/- {}   by T2 {} +/- {}   by T3 {} +/- {}", line(&s1),
                sg(x.d), to_fixed(100.0 * x.se, 2), sg(x.by[0]), to_fixed(100.0 * x.se_by[0], 2), sg(x.by[1]), to_fixed(100.0 * x.se_by[1], 2),
                sg(x.by[2]), to_fixed(100.0 * x.se_by[2], 2));
            let m = moves(b0, b1);
            println!();
            print_moves(&m, "the first list", "the second");
            show_games(&opts, b0, b1, &to_deck(&lists[i_base], &db, &cfg).unwrap(), &cfg, &to_deck(&lists[i1], &db, &cfg).unwrap(), &cfg, seed, "first list", "second list");
            json.insert("other".into(), st_json(&s1));
            json.insert("diff".into(), diff_json(&x));
            json.insert("moves".into(), moves_json(&m));
        }
        Plan::Packs(rows) => {
            println!("What each group is worth (the list with it, minus the list without it), percentage points.\nbackup: share of games with an attempt by turn 2 that has protection.");
            println!("  {}  score    +/-      T1    by T2   by T3   backup   earlier    later", pad_end("group", 58));
            let mut out = Vec::new();
            for (label, add, i) in rows {
                let (w, wo): (&[u32], &[u32]) = if add { (&res[i], b0) } else { (b0, &res[i]) };
                let x = diff(w, wo);
                let bk = stats(w).any[1] - stats(wo).any[1];
                // games whose attempt comes earlier, and later, with the group than without it
                let m = moves(wo, w);
                let (mut fast, mut slow) = (0i64, 0i64);
                for r in 0..4 { for c in 0..4 { if c < r { fast += m[r][c]; } else if c > r { slow += m[r][c]; } } }
                let nf = w.len() as f64;
                println!("  {}{}{}{}{}{}{}{}{}", pad_end(&label, 58), pad_start(&sg(x.d), 7), pad_start(&to_fixed(100.0 * x.se, 2), 7),
                    pad_start(&sg(x.by[0]), 8), pad_start(&sg(x.by[1]), 8), pad_start(&sg(x.by[2]), 8), pad_start(&sg(bk), 9),
                    pad_start(&to_fixed(100.0 * fast as f64 / nf, 2), 10), pad_start(&to_fixed(100.0 * slow as f64 / nf, 2), 9));
                out.push(json!({ "name": label, "x": diff_json(&x), "backup": jn(bk), "moves": moves_json(&m) }));
            }
            json.insert("rows".into(), Value::Array(out));
        }
    }
    if let Some(f) = pool::opt(&opts, "json") { std::fs::write(f, pool::json_pretty(&Value::Object(json), 1)).expect("write json"); }
    println!("\n({} s, {} games simulated on {threads} threads)", to_fixed(t0.elapsed().as_secs_f64(), 0), locale_int(sims as i64));
}

#[cfg(test)]
mod tests {
    //! research/17_audit_fixes: the opponents' model reads one table per kind of attempt.
    use super::*;
    fn root() -> std::path::PathBuf { sim::repo_root() }
    fn word(turn: u32, necro: bool, class: u32, strong: u32, unc: bool) -> u32 { turn | if necro { 4 } else { 0 } | if unc { 128 } else { 0 } | (strong << 8) | (class << 17) }
    fn rec(win: u8, beseech: bool, staff_new: bool) -> sim::Rec { sim::Rec { win: win as i32, beseech, necro: win == sim::NECRO, staff_new, ..Default::default() } }

    #[test]
    fn attempt_classes() {
        use sim::*;
        assert_eq!(attempt_class(&rec(POLY, false, false)), 2);
        assert_eq!(attempt_class(&rec(CHAOS, false, false)), 2);
        assert_eq!(attempt_class(&rec(TRANSMOG, false, false)), 3);
        assert_eq!(attempt_class(&rec(DIVERGENT, false, false)), 4);
        assert_eq!(attempt_class(&rec(SCRAMBLE, false, false)), 5);
        assert_eq!(attempt_class(&rec(LUKKA, false, false)), 6);
        assert_eq!(attempt_class(&rec(REANIMATE, false, false)), 7);
        assert_eq!(attempt_class(&rec(POLY, true, false)), 8, "Beseech the Mirror casting Polymorph");
        assert_eq!(attempt_class(&rec(NECRO, true, false)), 9, "Beseech the Mirror casting Necropotence");
        assert_eq!(attempt_class(&rec(NECRO, false, false)), 1);
        assert_eq!(attempt_class(&rec(PSTAFF, false, true)), 10, "Proteus Staff cast this turn");
        assert_eq!(attempt_class(&rec(PSTAFF, false, false)), 11, "Proteus Staff already in play");
        let mut r = rec(BREACH, false, false); r.breach = true;
        assert_eq!(attempt_class(&r), 1, "the natural Breach keeps the Necropotence table");
    }

    #[test]
    fn staff_warned_table() {
        // research/18_overnight: a Proteus Staff already in play resolves only if it was not countered when it was cast (the
        // cast-this-turn table, one turn earlier) and was not answered over the warned turn cycle
        let f = root().join("research/18_overnight/pods/scn_3farm_removal.json");
        STAFF_WARNED_KEY.set("staff_warned".to_string()).ok();
        let t = resist_table(f.to_str().unwrap(), true);
        for turn in 2..=3u32 { for strong in 0..=2u32 {
            let b = word(turn, false, 11, strong, false);
            let new = lookup_w(&t, b, true, true);
            let old = lookup_w(&t, b, true, false);
            let cast = lookup_w(&t, word(turn - 1, false, 10, strong, false), true, false);
            assert!(new > 0.0 && new < 1.0, "T{turn} strong {strong}: {new}");
            assert!((new - cast * t[2][11][turn as usize][(strong << 0) as usize]).abs() < 1e-12);
            assert!(new < old, "warned Staff is answered more often than the attempt-turn table: {new} vs {old}");
            if strong > 0 { assert!(new > lookup_w(&t, word(turn, false, 11, 0, false), true, true), "backup helps"); }
        } }
    }

    #[test]
    fn class_tables() {
        let new = root().join("research/17_audit_fixes/pods/scn_3farm_removal.json");
        let old = root().join("research/10_opponents/scn_3farm_removal.json");
        let tn = resist_table(new.to_str().unwrap(), true);
        let tn_off = resist_table(new.to_str().unwrap(), false);
        let to = resist_table(old.to_str().unwrap(), true);
        for turn in 1..=3u32 { for strong in 0..=1u32 {
            let p = |t: &Resist, c: u32, staff: bool| lookup(t, word(turn, c == 1 || c == 9, c, strong, false), staff);
            // an old file (no class tables), or --attemptClasses false: every class is scored with its table of before
            for c in 0..NCLS as u32 {
                let want = if CLASS_OLD[c as usize] == 1 { p(&to, 1, false) } else { p(&to, 0, false) };
                assert_eq!(p(&to, c, false), want, "old file, class {c}");
                let want = if CLASS_OLD[c as usize] == 1 { p(&tn_off, 1, false) } else { p(&tn_off, 0, false) };
                assert_eq!(p(&tn_off, c, false), want, "--attemptClasses false, class {c}");
            }
            // Lukka: Swan Song, Flusterstorm and Miscast cannot target a planeswalker spell, so it resolves more often than a
            // Polymorph, which faces all of them and the red blasts
            assert!(p(&tn, 6, false) > p(&tn, 2, false), "Lukka vs Polymorph, T{turn}");
            // Beseech the Mirror casting Necropotence is a sorcery: Flusterstorm and Miscast hit it
            assert!(p(&tn, 9, false) < p(&tn, 1, false), "Beseech->Necropotence vs Necropotence, T{turn}");
            // Proteus Staff in play: only removal on Rograkh stops it; more often through than the Staff cast this turn
            assert!(p(&tn, 11, true) > p(&tn, 10, false), "Staff in play vs Staff cast, T{turn}");
            // Reanimate does not target Rograkh: removal does not stop it (in a pod without removal it is the same spell class)
            assert!(p(&tn, 7, false) != p(&tn, 3, false));
        } }
        // in a pod without removal nothing stops Proteus Staff's ability
        let t3 = resist_table(root().join("research/17_audit_fixes/pods/scn_3farm.json").to_str().unwrap(), true);
        for turn in 1..=3u32 { assert_eq!(lookup(&t3, word(turn, false, 11, 0, false), true), 1.0); }
    }

    // research/20_adversarial: Animate Dead, Necromancy, Goryo's Vengeance, Exhume and Shallow Grave are class 12. With a pod
    // file that has no table for it (research/18) they are scored exactly as before ("poly"); with one, removal on Rograkh no
    // longer stops them, so in the removal pod they resolve more often than a polymorph and, having no Misstep row, at least as
    // often as Reanimate.
    #[test]
    fn reanimate2_class() {
        use sim::*;
        for k in [ANIMATE, GORYO, NECROMANCY, EXHUME, SHALLOW] { assert_eq!(attempt_class(&rec(k, false, false)), 12); }
        assert_eq!(attempt_class(&rec(REANIMATE, false, false)), 7);
        let old = resist_table(root().join("research/18_overnight/pods_ota/scn_3farm_removal.json").to_str().unwrap(), true);
        let new = resist_table(root().join("research/20_adversarial/pods_ota13/scn_3farm_removal.json").to_str().unwrap(), true);
        for turn in 1..=3u32 { for strong in 0..=2u32 {
            assert_eq!(lookup(&old, word(turn, false, 12, strong, false), false), lookup(&old, word(turn, false, 0, strong, false), false));
            let r2 = lookup(&new, word(turn, false, 12, strong, false), false);
            assert!(r2 > lookup(&new, word(turn, false, 2, strong, false), false), "T{turn} s{strong}");
            assert!(r2 >= lookup(&new, word(turn, false, 7, strong, false), false) - 1e-12, "T{turn} s{strong}");
        } }
    }

    /// research/30_engine_fixes: on a pod file of before (no typed counts) the typed model gives the table of before exactly
    #[test]
    fn typed_reduces_to_the_table_of_before() {
        let f = root().join("research/20_adversarial/pods_otacost/scn_3farm_removal.json");
        let t = resist_table(f.to_str().unwrap(), true);
        let ty = typed_load(f.to_str().unwrap(), true, 0.5);
        for c in [0u32, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12] { for turn in 1..=3u32 { for cell in 0..256u32 {
            let b = turn | if c == 1 || c == 9 { 4 } else { 0 } | (cell << 8) | (c << 17);
            let (r, k) = ty.word(b).unwrap();
            let old = lookup_w(&t, b, true, true);
            assert!((r - old).abs() < 1e-9, "class {c} T{turn} cell {cell}: {r} vs {old}");
            assert!((k - r).abs() < 1e-12);
        } } }
        assert!(ty.word(1 | (11 << 17)).is_none() && ty.word(1 | 128).is_none());
    }

    /// research/30_engine_fixes: which protection answers what, on the typed tables
    #[test]
    fn typed_answers() {
        let f = root().join("research/30_engine_fixes/pods/scn_3farm_removal.json");
        if !f.exists() { return; }
        let ty = typed_load(f.to_str().unwrap(), true, 0.5);
        let w = |turn: u32, c: u32, strong: u32, swat: u32, fp: u32| turn | (strong << 8) | (c << 17) | (swat << 21) | (fp << 23) | (3 << 26);
        for turn in 2..=3u32 {
            // a polymorph with one strong counterspell: Deflecting Swat (Otawara) and Force of Will (Bowmasters) beat Fierce Guardianship
            let fierce = ty.word(w(turn, 2, 1, 0, 0)).unwrap();
            let swat = ty.word(w(turn, 2, 1, 1, 0)).unwrap();
            let fow = ty.word(w(turn, 2, 1, 0, 1)).unwrap();
            assert!(swat.0 > fierce.0 && fow.0 > fierce.0, "T{turn}: {fierce:?} {swat:?} {fow:?}");
            // Swat redirects Bowmasters' trigger: it resolves, capped; Force of Will counters it: not capped
            assert!(fow.0 - fow.1 < swat.0 - swat.1 + 1e-12);
            // Reanimate: Bowmasters never stops it, but caps it unless a counterspell is left
            let bare = ty.word(w(turn, 7, 0, 0, 0)).unwrap();
            let pact = ty.word(w(turn, 7, 1, 0, 1)).unwrap();
            assert!(bare.0 - bare.1 > 0.0, "T{turn}: some reanimations are capped");
            assert!(pact.1 > bare.1);
            // Necropotence is never capped
            let n = ty.word(w(turn, 1, 0, 0, 0) | 4).unwrap();
            assert_eq!(n.0, n.1);
            // Opposition Agent: a search on the attempt turn costs a polymorph without Force / Pact
            let s0 = ty.word(w(turn, 2, 0, 0, 0)).unwrap();
            let s1 = ty.word(w(turn, 2, 0, 0, 0) | (1 << 25)).unwrap();
            assert!(s1.0 < s0.0);
            // Scheming Symmetry on an earlier turn: one free counterspell more with chance 1/2
            let y = ty.word(w(turn, 2, 1, 0, 0) | (1 << 29)).unwrap();
            assert!(y.0 < fierce.0);
        }
        // Lavinia: a polymorph is above our lands (blocked when she is out), Reanimate is not
        assert!(ty.lav[3] > 0.0);
        let p3 = ty.word(w(3, 2, 0, 0, 0)).unwrap().0;
        let p3_free = ty.word(w(3, 2, 0, 0, 0) | (1 << 28)).unwrap().0;
        assert!((p3 - p3_free).abs() < 1e-12, "a polymorph is blocked by Lavinia either way");
        let r3 = ty.word(w(3, 7, 0, 0, 0)).unwrap().0;
        let r3_free = ty.word(w(3, 7, 0, 0, 0) | (1 << 28)).unwrap().0;
        assert!(r3_free < r3, "a spell cast for no mana under Lavinia stops Reanimate too");
    }
}

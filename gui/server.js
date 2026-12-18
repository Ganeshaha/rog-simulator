'use strict';
/*
 * Deck lab: a local page for the Rograkh/Silas lists. Tabs: Overview (the best list and the ranking), Lists (card images
 * grouped by role, kept in data/images/), Results (gui/findings.json, built by tools/build_findings.js), Simulator (edit a
 * list and see what the change does to its speed) and Guide. List names come from gui/lists.json.
 *
 *   node gui/server.js     then open http://localhost:4517  (opened for you; --no-open to skip, --port N, --threads N)
 *
 * The games are played by the Rust engine: this server starts target/release/lab (src/bin/lab.rs; built here when it
 * is missing or older than the sources) and talks to it over its standard input and output, one JSON object per line.
 *
 * Lists come from decks/ (your two lists), decks/tournament/ (tools/import_edhtop16.js) and decks/custom/ (saved here).
 * Card data comes from data/cards.json; a card that is not there yet is looked up on Scryfall by name.
 * Every comparison plays the same numbered games with both lists (same shuffles, swapped cards in the same slots),
 * so a one-card change is measured on the games where that card actually mattered.
 */
const http = require('http');
const fs = require('fs');
const path = require('path');
const os = require('os');
const crypto = require('crypto');
const { spawn, spawnSync } = require('child_process');
const readline = require('readline');
const SF = require('../tools/scryfall.js');
const KINDS = require('../tools/kinds.js');

const ROOT = path.join(__dirname, '..');
const CACHE = path.join(ROOT, 'data', 'cache');
const CUSTOM = path.join(ROOT, 'decks', 'custom');
const SEED = 777;
const EXE = path.join(ROOT, 'target', 'release', process.platform === 'win32' ? 'lab.exe' : 'lab');
let ENGINE = ''; // a hash of the simulator program: saved results belong to the version that played them
const REC = 3; // bytes the simulator sends back per game (see src/bin/lab.rs)
let db = SF.loadDb();

// ---------------------------------------------------------------- lists
const MINE = [
  ['mine:A', 'decks/rogsi_classic.txt', 'Rogsi Classic (Ad Nauseam / Necropotence)'],
  ['mine:B', 'decks/poly_rog.txt', 'Poly Rog (polymorph into Griselbrand)'],
];
const ord = (n) => n === 1 ? '1st' : n === 2 ? '2nd' : n === 3 ? '3rd' : n + 'th';
// Names for the lists in decks/custom (gui/lists.json): "Our lists" first, in that order, then the older ones, then any other
// saved list under the first line of its comment.
function listNames() { try { return JSON.parse(fs.readFileSync(path.join(__dirname, 'lists.json'), 'utf8')); } catch (e) { return { ours: [], older: [] }; } }
function listDecks() {
  const out = [], N = listNames(), named = new Map();
  N.ours.forEach((x, i) => named.set(x.file, { ...x, group: 'Our lists', order: i }));
  N.older.forEach((x, i) => named.set(x.file, { ...x, group: 'Older lists', order: 100 + i }));
  const custom = fs.existsSync(CUSTOM) ? fs.readdirSync(CUSTOM).filter(f => f.endsWith('.txt')).sort() : [];
  const rows = custom.map((f) => {
    const n = named.get(f), first = fs.readFileSync(path.join(CUSTOM, f), 'utf8').split(/\r?\n/)[0] || '';
    const note = first.startsWith('# ') ? first.slice(2) : '';
    return n ? { id: 'custom:' + f, group: n.group, title: n.name, tag: n.tag || '', about: n.about || note, file: 'decks/custom/' + f, order: n.order }
      : { id: 'custom:' + f, group: 'Saved lists', title: note ? note.replace(/\s*\(.*$/, '').slice(0, 90) : f.replace(/\.txt$/, ''), about: note, file: 'decks/custom/' + f, order: 1000 };
  }).sort((a, b) => a.order - b.order || a.title.localeCompare(b.title));
  for (const { order, ...r } of rows) out.push(r);
  for (const [id, file, title] of MINE) if (fs.existsSync(path.join(ROOT, file))) out.push({ id, group: 'Starting lists', title, file });
  const idx = path.join(ROOT, 'decks', 'tournament', 'index.json');
  if (fs.existsSync(idx)) for (const e of JSON.parse(fs.readFileSync(idx, 'utf8')))
    out.push({ id: 'tour:' + e.id, group: 'Tournament lists', title: `${ord(e.standing)} of ${e.players} · ${e.player} · ${e.date}`, file: e.file,
      meta: { player: e.player, event: e.event, date: e.date, standing: e.standing, players: e.players, wins: e.wins, losses: e.losses, draws: e.draws, url: e.url } });
  return out;
}
function readList(file) {
  const names = [], commanders = []; let section = 'main';
  for (const line of fs.readFileSync(path.join(ROOT, file), 'utf8').split(/\r?\n/)) {
    if (/^~~\s*Commanders/i.test(line)) { section = 'cmd'; continue; }
    if (/^~~\s*Mainboard/i.test(line)) { section = 'main'; continue; }
    const m = line.match(/^(\d+)\s+(.+?)\s*$/); if (!m) continue;
    const name = SF.front(m[2]);
    if (section === 'cmd') commanders.push(name); else for (let i = 0; i < +m[1]; i++) names.push(name);
  }
  return { names, commanders };
}

// ---------------------------------------------------------------- what each card is to the simulator
// Stand-ins used by the card-impact view: "[blank UB]" is a card of those colours that does nothing.
const BLANKS = {};
for (let m = 0; m < 8; m++) { const cols = ['U', 'B', 'R'].filter((c, i) => m & (1 << i)); BLANKS['[blank' + (m ? ' ' + cols.join('') : '') + ']'] = { name: '[blank]', mana_cost: '', cmc: 0, type_line: 'Stand-in', colors: cols, oracle_text: '' }; }
const info = (name) => BLANKS[name] || db[name];
const KEY_NOTE = {
  VART2: 'only counts as an artifact (Mox Opal, Beseech the Mirror)', GRISEL: 'what the polymorphs find', ORACLE: 'wins with Demonic Consultation or Tainted Pact',
  ORCHARD: 'assumed to make any colour', FELLWAR: 'assumed to make any colour', WORKSHOP: 'three mana a turn, artifact spells only',
  GATES: 'colourless, or {1} for any colour', ISLT_UB: 'enters tapped; surveil is not simulated', ISLT_UR: 'enters tapped; surveil is not simulated',
  STAR: 'filters mana; the card it draws is not simulated', MOONSNARE: 'taps a creature for colourless', KEY: 'untaps Mana Vault, Grim Monolith or Sol Ring',
  RELIC: 'also taps each legendary creature for mana', WINDFALL: 'draws as many as the fullest opposing hand', TWISTER: 'the graveyard is not shuffled back in',
  JESKA: 'makes red equal to the "Jeska\'s Will" setting', GAMBLE: 'odds follow the hand size',
  CONSULT: 'as a tutor it exiles the top six and every card above the named one; if the named card is in the top six the game is lost; with consultSafe (default) only cast for Necropotence or a Breach piece',
  PACT: 'as a tutor it exiles every card above the one it takes; if that includes Griselbrand, only Necropotence is left', GLIMMER: 'sacrificed at end of turn if you control no artifact', SPIRE: 'colourless; any colour only while you control an artifact', QUARRY: 'sacrificed at end of turn if you control no creature',
  OFFER: 'a one-mana counter; it can also counter one of our own free spells for two Treasures', ROLLICK: 'only something free for An Offer You Can\'t Refuse to counter', ART0: 'a free artifact (metalcraft, bargain, the Offer); otherwise cracked for a card by our next turn',
  BAUBLE: 'protects the attempt while in play, if a mana is left to sacrifice it afterwards; while in play nothing of ours is cast for free either',
  FLAIL: 'protects the attempt once equipped (2 to cast, 2 to equip)',
  BOSEIJU: 'enters tapped; an instant or sorcery attempt paid with its mana cannot be countered', VILLAGE: 'enters tapped without a Mountain or Forest; one blue more and the attempt cannot be countered',
  ENCAMP: 'colourless, or tap an untapped creature for any colour', OVERMASTER: 'counted like a red blast when the attempt is an instant or sorcery',
  SHADOW: 'cast on Rograkh; counted as a win in the next upkeep, when it turns him into Griselbrand', PSTAFF: 'counted as a win when it is activated ({2}{U}, at sorcery speed); once on the battlefield its ability cannot be countered',
  DIVERGENT: 'second target: an opponent\'s creature when there is one (30% / 70% / 90% of games on turns 1 / 2 / 3), else a second creature of ours',
  REVERSAL: 'untaps the mana rocks', STRINGS: 'untaps the two permanents that give the most mana (cipher is not simulated)', TWIDDLE: 'untaps the permanent that gives the most mana',
  CHAIN: 'returns our own tapped Mana Vault / Grim Monolith / Sol Ring / moxen to hand to cast again untapped; each copy after the first sacrifices a tapped land (bouncing opponents\' permanents is not simulated)',
  SNAP: 'returns Rograkh (recast for free) and untaps two lands', INFERNAL: "only as a tutor with an empty hand (Lion's Eye Diamond in response)",
  PERSONAL: 'a sorcery to the top of the library', LDVAULT: 'treated as: any card to the top of the library, in your own main phase',
  DEPL_B: 'enters tapped, two uses of BB; can pay for Vampiric Tutor in the upkeep (the second B is lost)', DEPL_U: 'enters tapped, two uses of UU', SACL_U: 'enters tapped; can be sacrificed for UU', SACL_B: 'enters tapped; can be sacrificed for BB, also for Vampiric Tutor in the upkeep (the second B is lost)', SACL_R: 'enters tapped; can be sacrificed for RR',
  BRAINSTORM: 'cast with spare mana; puts back the two least useful cards (Griselbrand first)', PONDER: 'cast with spare mana', PREORDAIN: 'cast with spare mana', PROBE: 'cast for free when the turn is about to be passed',
  LOOTING: 'cast with spare mana, or to discard Griselbrand for a reanimation spell; flashback is not simulated', DRAW2: 'cast with spare mana',
  STUDY: 'cast with spare mana, or to discard Griselbrand for a reanimation spell',
  ENTOMB: 'puts Griselbrand in the graveyard for a reanimation spell', BURIED: 'puts Griselbrand in the graveyard for a reanimation spell',
  REANIMATE: 'counted as a win when it returns Griselbrand', ANIMATE: 'counted as a win when it returns Griselbrand', GORYO: 'counted as a win when it returns Griselbrand',
  EXHUME: 'counted as a win when it returns Griselbrand', SHALLOW: 'counted as a win when it returns Griselbrand', NECROMANCY: 'counted as a win when it returns Griselbrand',
  LAND_NIL: 'makes no mana here', FLARE: 'copies a ritual by sacrificing a red creature (Rograkh: recast for {2} more)', POWDER: 'used in mulligans: exiles the cards left after the bottoming and draws as many',
  BREACH: 'the natural Breach win: Breach, Lion\'s Eye Diamond and Brain Freeze with 6 graveyard cards to spare; also used after Griselbrand',
  BFREEZE: 'a piece of the natural Breach win', BETRAYAL: 'finishes the natural Breach win (casts an opposing Thassa\'s Oracle)',
  GRASP: 'finishes the natural Breach win (casts an opposing Thassa\'s Oracle)',
};
const NAME_NOTE = { 'Necrodominance': 'counted the same as Necropotence', "Urza's Saga": 'colourless mana only; chapter III is not simulated',
  'Emergence Zone': 'colourless mana only', 'Scheming Symmetry': 'treated like Imperial Seal', 'Redirect Lightning': 'counted as one-mana red backup (it changes a counterspell\'s target to itself)' };
// What the simulator makes of each card (kind, how it was recognised, a note, the group the page files it under), asked
// of the simulator once per card name.
const classes = new Map();
async function classify(names) {
  const sub = {}; let any = false;
  for (const nm of names) if (!classes.has(nm) && info(nm)) { sub[nm] = info(nm); any = true; }
  if (!any) return;
  const r = await ask({ op: 'classify', cards: sub });
  for (const nm of Object.keys(r.cards)) classes.set(nm, r.cards[nm]);
}
function cardView(name) {
  const card = info(name); const c = classes.get(name);
  const ci = card.color_identity || card.colors || [];
  const plain = /Land|Artifact/.test(card.type_line || '');
  return { name, role: c.role, how: c.how, note: NAME_NOTE[name] || c.note || KEY_NOTE[c.key] || '', cost: card.mana_cost || '', type: card.type_line || '',
    offColour: ci.some(x => x === 'W' || x === 'G'), blank: '[blank' + (plain ? '' : (() => { const m = ['U', 'B', 'R'].filter(x => (card.colors || []).includes(x)).join(''); return m ? ' ' + m : ''; })()) + ']' };
}

// ---------------------------------------------------------------- settings -> engine configuration
// Only the settings the page can change; the simulator has its own defaults for the rest.
function cfgOf(st) {
  st = st || {};
  const int = (v, lo, hi, d) => { v = Math.round(+v); return Number.isFinite(v) && v >= lo && v <= hi ? v : d; };
  const wheel = int(st.wheel, 0, 2, 0);
  return { wheel, wheelKeep: wheel ? int(st.wheelKeep, 0, 2, 0) : 0, oppHand: int(st.jeska, 1, 7, labInfo.defaults.oppHand), intentLED: st.intentLED !== false, usePowder: st.usePowder !== false };
}
const cfgKey = (cfg) => [cfg.wheel, cfg.wheelKeep, cfg.oppHand, cfg.intentLED ? 1 : 0, cfg.usePowder ? 1 : 0].join('.');
const sideKey = (names, cfg) => crypto.createHash('sha1').update(JSON.stringify([ENGINE, SEED, cfgKey(cfg), names])).digest('hex').slice(0, 20);
// Results are kept per engine version: the file name starts with the engine's hash, and files from older engines are removed at start-up.
const cacheFile = (key) => path.join(CACHE, ENGINE + '_' + key + '.json');
function pruneCache() {
  let gone = 0;
  try { for (const f of fs.readdirSync(CACHE)) if (f.endsWith('.json') && !f.startsWith(ENGINE + '_')) { fs.unlinkSync(path.join(CACHE, f)); gone++; } } catch (e) { /* no cache yet */ }
  return gone;
}
function cacheRead(key) {
  try { const j = JSON.parse(fs.readFileSync(cacheFile(key), 'utf8')); return { n: j.n, res: new Uint8Array(Buffer.from(j.b64, 'base64')) }; } catch (e) { return null; }
}
function cacheWrite(key, n, res) {
  fs.mkdirSync(CACHE, { recursive: true });
  fs.writeFileSync(cacheFile(key), JSON.stringify({ n, b64: Buffer.from(res.buffer, res.byteOffset, REC * n).toString('base64') }));
}
/** The edited list laid out so that every unchanged card keeps its place and each added card takes the place of a removed one. */
function pairedNames(base, edit) {
  const need = new Map(); for (const n of edit) need.set(n, (need.get(n) || 0) + 1);
  const out = base.slice(), holes = [];
  for (let i = 0; i < out.length; i++) { const c = need.get(out[i]) || 0; if (c > 0) need.set(out[i], c - 1); else { holes.push(i); out[i] = null; } }
  const added = []; for (const [n, c] of need) for (let i = 0; i < c; i++) added.push(n);
  for (const n of added) { if (holes.length) out[holes.shift()] = n; else out.push(n); }
  return out.filter(x => x !== null);
}

// ---------------------------------------------------------------- statistics
function tally(res, have, n) {
  const z = () => [0, 0, 0];
  const t = { n: 0, att: z(), win: z(), solid: z(), noGris: z(), necro: z(), bk: z(), bkFree: z(), bkWin: z(), bkNecro: z(), kept: 0, keptDist: [0, 0, 0, 0, 0, 0], wheelGames: 0, keptForWheel: 0, powder: 0, pactLoss: 0,
    wheel: { cast: z(), same: z(), by3: z(), cfBy3: z() }, noWheel: z() };
  for (let g = 0; g < n; g++) {
    if (!have[g]) continue;
    const a = res[REC * g], b = res[REC * g + 1], turn = a & 3, necro = (a >> 2) & 1, bk = (a >> 3) & 3, miss = res[REC * g + 2] & 1;
    const kept = 3 + (a >> 5);
    t.n++; t.kept += kept; t.keptDist[kept === 7 ? ((b & 64) ? 0 : 1) : 8 - kept]++; // 7 first, 7 after the free mulligan, 6, 5, 4, 3
    for (let i = 0; i < 3; i++) if (turn && turn <= i + 1) { t.att[i]++; if (necro) t.necro[i]++; else { t.win[i]++; if (miss) t.noGris[i]++; else t.solid[i]++; } if (bk) { t.bk[i]++; if (necro) t.bkNecro[i]++; else t.bkWin[i]++; } if (bk === 2) t.bkFree[i]++; }
    const wt = b & 3, cft = (b >> 2) & 3;
    if (b & 128) t.keptForWheel++;
    if (b & 32) t.powder++;
    if (res[REC * g + 2] & 2) t.pactLoss++;
    if (wt) {
      t.wheelGames++; t.wheel.cast[wt - 1]++;
      if (turn === wt) t.wheel.same[wt - 1]++;
      if (turn) t.wheel.by3[wt - 1]++;
      if (cft) t.wheel.cfBy3[wt - 1]++;
    }
    const nt = wt ? cft : turn; // the same game with the wheel left in hand
    for (let i = 0; i < 3; i++) if (nt && nt <= i + 1) t.noWheel[i]++;
  }
  return t;
}
function statsOf(job) {
  const n = job.n, sides = job.sides, both = new Uint8Array(n);
  for (let g = 0; g < n; g++) { let ok = 1; for (const s of sides) if (!s.have[g]) ok = 0; both[g] = ok; }
  const out = { sides: sides.map(s => Object.assign({ label: s.label }, tally(s.res, both, n))) };
  if (sides.length === 2) {
    const A = sides[0].res, B = sides[1].res; const d = {};
    const MS = ['att', 'win', 'necro', 'bk', 'solid'];
    for (const m of MS) d[m] = [0, 1, 2].map(() => ({ sum: 0, sq: 0 }));
    let cnt = 0;
    const flags = (R, g, i) => { const a = R[REC * g], turn = a & 3, on = turn && turn <= i + 1, necro = (a >> 2) & 1, bk = (a >> 3) & 3; return [on ? 1 : 0, on && !necro ? 1 : 0, on && necro ? 1 : 0, on && bk ? 1 : 0, on && !necro && !(R[REC * g + 2] & 1) ? 1 : 0]; };
    for (let g = 0; g < n; g++) {
      if (!both[g]) continue; cnt++;
      for (let i = 0; i < 3; i++) { const x = flags(A, g, i), y = flags(B, g, i); MS.forEach((m, j) => { const v = y[j] - x[j]; d[m][i].sum += v; d[m][i].sq += v * v; }); }
    }
    out.diff = {};
    for (const m of Object.keys(d)) out.diff[m] = d[m].map(({ sum, sq }) => { const mean = cnt ? sum / cnt : 0; const v = cnt > 1 ? (sq - cnt * mean * mean) / (cnt - 1) : 0; return { d: mean, se: cnt ? Math.sqrt(Math.max(0, v) / cnt) : 0 }; });
  }
  return out;
}

// ---------------------------------------------------------------- the simulator process and jobs
const jobs = new Map(); let nextJob = 1;
let lab = null, labArgs = [], closing = false;
let labInfo = { threads: 0, defaults: { oppHand: 6 } };
const asked = new Map(); let nextAsk = 1;
const subDb = (names) => { const sub = {}; for (const nm of names) sub[nm] = info(nm); return sub; };
/** Build target/release/lab when it is missing or older than the Rust sources. */
function buildLab() {
  const newest = (dir) => { let t = 0; for (const e of fs.readdirSync(dir, { withFileTypes: true })) { const p = path.join(dir, e.name); t = Math.max(t, e.isDirectory() ? newest(p) : fs.statSync(p).mtimeMs); } return t; };
  const have = fs.existsSync(EXE);
  if (have && fs.statSync(EXE).mtimeMs >= Math.max(newest(path.join(ROOT, 'src')), fs.statSync(path.join(ROOT, 'Cargo.toml')).mtimeMs)) return;
  const exe = process.platform === 'win32' ? 'cargo.exe' : 'cargo', home = path.join(os.homedir(), '.cargo', 'bin', exe);
  console.log(have ? 'The simulator sources have changed; building it again...' : 'Building the simulator (once; about a minute)...');
  let r = spawnSync('cargo', ['build', '--release', '--bin', 'lab'], { cwd: ROOT, stdio: 'inherit' });
  if (r.error && fs.existsSync(home)) r = spawnSync(home, ['build', '--release', '--bin', 'lab'], { cwd: ROOT, stdio: 'inherit' });
  if (!r.error && r.status === 0) return;
  if (have) { console.log('Could not build it (is Rust installed? https://rustup.rs); using the simulator that is already there.'); return; }
  console.error('The deck lab needs the simulator built: install Rust from https://rustup.rs, then run "cargo build --release" in ' + ROOT);
  process.exit(1);
}
function startLab() {
  lab = spawn(EXE, labArgs, { cwd: ROOT, stdio: ['pipe', 'pipe', 'inherit'], windowsHide: true });
  const me = lab;
  readline.createInterface({ input: me.stdout }).on('line', (line) => {
    let m; try { m = JSON.parse(line); } catch (e) { return console.error('simulator said: ' + line); }
    if (m.op === 'chunk') return onChunk(m);
    if (m.op === 'error') return console.error('simulator: ' + m.error);
    const key = m.op === 'hello' ? 'hello' : m.id, done = asked.get(key);
    if (done) { asked.delete(key); done.resolve(m); }
  });
  me.on('error', (e) => console.error('could not start the simulator:', e.message));
  me.on('exit', (code) => {
    if (closing || lab !== me) return;
    console.error(`The simulator stopped (code ${code}); starting it again.`);
    for (const [, a] of asked) a.reject(new Error('The simulator stopped; try again.')); asked.clear();
    for (const [, j] of jobs) if (j.status === 'running') { j.status = 'stopped'; j.t1 = Date.now(); j.errors++; if (!j.firstError) j.firstError = 'The simulator stopped.'; }
    startLab();
  });
  return new Promise((resolve, reject) => { asked.set('hello', { resolve, reject }); tell({ op: 'hello' }); }).then((m) => { labInfo = { threads: m.threads, defaults: m.defaults }; });
}
const tell = (m) => { if (!lab) throw new Error('No simulator running (started with --no-lab).'); lab.stdin.write(JSON.stringify(m) + '\n'); };
/** A request with one answer (classify, trace). */
const ask = (m) => new Promise((resolve, reject) => { m.id = nextAsk++; asked.set(m.id, { resolve, reject }); tell(m); });
function onChunk(m) {
  const job = jobs.get(m.job); if (!job) return;
  const side = job.sides[m.side];
  side.res.set(Buffer.from(m.b64, 'base64'), REC * m.start); side.have.fill(1, m.start, m.start + m.count); side.done += m.count;
  if (m.errors) { job.errors += m.errors; if (!job.firstError) job.firstError = m.firstError; }
  if (job.status === 'running' && job.sides.every(s => s.done >= job.n)) {
    job.status = 'done'; job.t1 = Date.now();
    if (!job.errors) for (const s of job.sides) if (s.fresh) cacheWrite(s.key, job.n, s.res);
  }
}
function startJob(sideDefs, n) {
  const id = String(nextJob++);
  const job = { id, n, status: 'running', t0: Date.now(), t1: 0, errors: 0, firstError: '', sides: [] };
  for (const def of sideDefs) {
    const key = sideKey(def.names, def.cfg), res = new Uint8Array(REC * n), have = new Uint8Array(n);
    const sub = subDb(def.names);
    const c = cacheRead(key); let done = 0;
    if (c) { done = Math.min(n, c.n); res.set(c.res.subarray(0, REC * done)); have.fill(1, 0, done); }
    job.sides.push({ label: def.label, key, names: def.names, cfg: def.cfg, db: sub, res, have, done, cached: done, fresh: done < n });
  }
  jobs.set(id, job);
  if (job.sides.every(s => s.done >= n)) { job.status = 'done'; job.t1 = Date.now(); }
  for (const [k, j] of jobs) if (jobs.size > 30 && j.status !== 'running') jobs.delete(k);
  // the simulator plays the sides in turn, so that paired results build up from the first second
  if (job.status === 'running') tell({ op: 'run', job: id, n, seed: SEED, sides: job.sides.map(s => ({ names: s.names, cards: s.db, cfg: s.cfg, from: s.cached })) });
  return job;
}
function jobView(job) {
  const total = job.sides.reduce((a, s) => a + job.n - s.cached, 0), done = job.sides.reduce((a, s) => a + s.done - s.cached, 0);
  return { id: job.id, status: job.status, n: job.n, done, total, elapsed: ((job.t1 || Date.now()) - job.t0) / 1000, errors: job.errors, firstError: job.firstError,
    fromCache: job.sides.map(s => s.cached), stats: statsOf(job) };
}

// ---------------------------------------------------------------- http
function send(res, code, body, type) {
  const data = typeof body === 'string' || Buffer.isBuffer(body) ? body : JSON.stringify(body);
  res.writeHead(code, { 'Content-Type': type || 'application/json; charset=utf-8', 'Cache-Control': 'no-store' }); res.end(data);
}
function readBody(req) {
  return new Promise((resolve, reject) => {
    let size = 0; const parts = [];
    req.on('data', (c) => { size += c.length; if (size > 300000) { reject(new Error('request too large')); req.destroy(); } else parts.push(c); });
    req.on('end', () => { try { resolve(parts.length ? JSON.parse(Buffer.concat(parts).toString('utf8')) : {}); } catch (e) { reject(new Error('bad JSON')); } });
    req.on('error', reject);
  });
}
const findDeck = (id) => listDecks().find(d => d.id === id);
async function ensureNames(names) {
  const missing = [...new Set(names)].filter(n => !info(n));
  if (!missing.length) return [];
  const r = await SF.ensureCards(missing, db); db = r.db;
  return missing.filter(n => !db[n]);
}
async function api(req, res, url) {
  const p = url.pathname;
  if (p === '/api/findings') { // the studies' results, gathered by tools/build_findings.js
    const f = path.join(__dirname, 'findings.json');
    return fs.existsSync(f) ? send(res, 200, fs.readFileSync(f), 'application/json; charset=utf-8') : send(res, 404, { error: 'No results file yet.' });
  }
  if (p === '/api/decks') return send(res, 200, { decks: listDecks().map(({ file, ...d }) => d), threads: labInfo.threads, defaults: { jeska: labInfo.defaults.oppHand } });
  if (p === '/api/deck') {
    const d = findDeck(url.searchParams.get('id')); if (!d) return send(res, 404, { error: 'No such list.' });
    const { names, commanders } = readList(d.file);
    const bad = await ensureNames(names);
    if (bad.length) return send(res, 500, { error: 'No card data for: ' + bad.join(', ') });
    await classify(names);
    return send(res, 200, { id: d.id, title: d.title, group: d.group, meta: d.meta || null, commanders, cards: names.map(cardView) });
  }
  if (p === '/api/gallery') { // the Card gallery tab: a list's cards with their kind, no simulation needed
    const d = findDeck(url.searchParams.get('id')); if (!d) return send(res, 404, { error: 'No such list.' });
    const { names, commanders } = readList(d.file);
    let bad = []; try { bad = await ensureNames(names.concat(commanders)); } catch (e) { /* offline: show what we have */ }
    const counts = new Map(); for (const n of names) counts.set(n, (counts.get(n) || 0) + 1);
    const view = (n, count) => { const c = info(n) || {}; return { name: n, count, key: KINDS.NAME2KEY[n] || null, type: c.type_line || '', cost: c.mana_cost || '',
      cmc: c.cmc || 0, text: c.oracle_text || '', produces: c.produced_mana || [], note: NAME_NOTE[n] || KEY_NOTE[KINDS.NAME2KEY[n]] || '' }; };
    return send(res, 200, { id: d.id, title: d.title, group: d.group, missing: bad,
      commanders: commanders.map(n => view(n, 1)), cards: [...counts].map(([n, k]) => view(n, k)) });
  }
  if (p === '/api/suggest') {
    const q = (url.searchParams.get('q') || '').trim().toLowerCase(); if (q.length < 2) return send(res, 200, { names: [] });
    const local = Object.keys(db).filter(n => n.toLowerCase().includes(q)).sort((a, b) => (a.toLowerCase().startsWith(q) ? 0 : 1) - (b.toLowerCase().startsWith(q) ? 0 : 1) || a.localeCompare(b)).slice(0, 6);
    let remote = []; try { remote = await SF.autocomplete(q); } catch (e) { /* offline: local names only */ }
    return send(res, 200, { names: [...new Set(local.concat(remote))].slice(0, 12) });
  }
  if (p === '/api/card' && req.method === 'POST') {
    const body = await readBody(req); const name = SF.front(String(body.name || '').trim()); if (!name) return send(res, 400, { error: 'Type a card name.' });
    let bad; try { bad = await ensureNames([name]); } catch (e) { return send(res, 502, { error: 'Could not reach Scryfall: ' + e.message }); }
    // Scryfall matches names without regard to case; find the stored spelling
    const hit = db[name] ? name : Object.keys(db).find(n => n.toLowerCase() === name.toLowerCase());
    if (!hit || (bad.length && !hit)) return send(res, 404, { error: `Scryfall has no card called "${name}".` });
    await classify([hit]);
    return send(res, 200, { card: cardView(hit) });
  }
  if (p === '/api/run' && req.method === 'POST') {
    const body = await readBody(req); const d = findDeck(body.deckId); if (!d) return send(res, 404, { error: 'No such list.' });
    const n = Math.max(100, Math.min(20000, Math.round(+body.games) || 2500));
    const clean = (a) => Array.isArray(a) ? a.map(x => SF.front(String(x))) : null;
    // baseCards: compare against this list instead of the saved one (the card-impact view measures an edited list against itself)
    const base = clean(body.baseCards) || readList(d.file).names, cfg = cfgOf(body.settings);
    const edit = clean(body.cards);
    const bad = await ensureNames(base.concat(edit || [])); if (bad.length) return send(res, 400, { error: 'No card data for: ' + bad.join(', ') });
    const changed = edit && (edit.length !== base.length || edit.slice().sort().join('|') !== base.slice().sort().join('|'));
    // what the result is compared with: the original list under the same settings, or with one thing switched off
    let plain = cfg, off = '', on = '';
    if (body.baseline === 'nowheel' && cfg.wheel) { plain = cfgOf(Object.assign({}, body.settings, { wheel: 0 })); off = 'wheels never cast'; on = 'wheels cast'; }
    else if (body.baseline === 'nopowder' && cfg.usePowder) { plain = cfgOf(Object.assign({}, body.settings, { usePowder: false })); off = 'Serum Powder not used'; on = 'Serum Powder used'; }
    const sides = [{ label: off ? 'Original, ' + off : 'Original', names: base, cfg: plain }];
    if (changed || off) sides.push({ label: (changed ? 'Edited' : 'Same list') + (off ? ', ' + on : ''), names: changed ? pairedNames(base, edit) : base, cfg });
    return send(res, 200, jobView(startJob(sides, n)));
  }
  if (p === '/api/job') { const j = jobs.get(url.searchParams.get('id')); return j ? send(res, 200, jobView(j)) : send(res, 404, { error: 'That run is gone; start it again.' }); }
  if (p === '/api/stop' && req.method === 'POST') { const body = await readBody(req); const j = jobs.get(String(body.id)); if (j && j.status === 'running') { j.status = 'stopped'; j.t1 = Date.now(); tell({ op: 'stop', job: j.id }); } return send(res, 200, { ok: true }); }
  if (p === '/api/summary' && req.method === 'POST') {
    const body = await readBody(req); const cfg = cfgOf(body.settings); const rows = [];
    const lists = listDecks().map(d => [d, readList(d.file).names]);
    await classify([].concat(...lists.map(l => l[1])));
    for (const [d, names] of lists) {
      const row = { id: d.id, group: d.group, title: d.title, meta: d.meta || null, cards: names.length, n: 0 };
      if (names.every(nm => db[nm])) {
        row.blank = names.filter(nm => classes.get(nm).how === 'blank').length;
        const c = cacheRead(sideKey(names, cfg));
        if (c) { const have = new Uint8Array(c.n).fill(1); Object.assign(row, tally(c.res, have, c.n)); }
      }
      rows.push(row);
    }
    return send(res, 200, { rows });
  }
  if (p === '/api/trace' && req.method === 'POST') {
    const body = await readBody(req); const d = findDeck(body.deckId); if (!d) return send(res, 404, { error: 'No such list.' });
    const names = Array.isArray(body.cards) ? body.cards.map(x => SF.front(String(x))) : readList(d.file).names;
    const bad = await ensureNames(names); if (bad.length) return send(res, 400, { error: 'No card data for: ' + bad.join(', ') });
    const out = await ask({ op: 'trace', names, cards: subDb(names), cfg: cfgOf(body.settings), seed: SEED, start: Math.max(0, Math.round(+body.start) || 0), max: 1500,
      count: Math.max(1, Math.min(10, Math.round(+body.count) || 3)), filter: String(body.filter || 'any') });
    return send(res, out.error ? 500 : 200, out.error ? { error: out.error } : { games: out.games, next: out.next, scanned: out.scanned });
  }
  if (p === '/api/import' && req.method === 'POST') {
    const body = await readBody(req); const title = String(body.title || '').replace(/[\r\n]/g, ' ').trim().slice(0, 80);
    if (!title) return send(res, 400, { error: 'Give the list a name.' });
    const names = []; const skip = /^(rograkh, son of rohgahh|silas renn, seeker adept)$/i;
    for (const line of String(body.text || '').split(/\r?\n/)) {
      const t = line.replace(/\s*\([A-Z0-9]{2,6}\)\s*[\w-]*\s*(\*[A-Z]\*)?\s*$/, '').trim(); // drop "(SET) 123" printing details
      const m = t.match(/^(\d+)x?\s+(.+)$/) || (t && !/^[~#\/]|^(commander|deck|mainboard|sideboard|maybeboard|companion)s?:?$/i.test(t) ? [0, '1', t] : null);
      if (!m) continue; const name = SF.front(m[2].trim()); if (skip.test(name)) continue;
      for (let i = 0; i < Math.min(40, +m[1]); i++) names.push(name);
    }
    if (!names.length) return send(res, 400, { error: 'No cards found. Paste one card per line, like "1 Dark Ritual".' });
    if (names.length > 250) return send(res, 400, { error: 'That is more than 250 cards.' });
    let bad; try { bad = await ensureNames(names); } catch (e) { return send(res, 502, { error: 'Could not reach Scryfall: ' + e.message }); }
    const fix = (n) => db[n] ? n : Object.keys(db).find(x => x.toLowerCase() === n.toLowerCase());
    const cards = names.map(fix), missing = [...new Set(names.filter((n, i) => !cards[i]))];
    if (missing.length) return send(res, 400, { error: 'Scryfall does not know: ' + missing.join(', ') });
    return send(res, 200, { id: saveList(title, cards), cards: cards.length });
  }
  if (p === '/api/delete' && req.method === 'POST') {
    const body = await readBody(req); const d = findDeck(body.deckId);
    if (!d || d.group !== 'Saved lists') return send(res, 400, { error: 'Only lists saved here can be deleted.' });
    fs.unlinkSync(path.join(ROOT, d.file));
    return send(res, 200, { ok: true });
  }
  if (p === '/api/save' && req.method === 'POST') {
    const body = await readBody(req); const title = String(body.title || '').replace(/[\r\n]/g, ' ').trim().slice(0, 80);
    const cards = Array.isArray(body.cards) ? body.cards.map(x => SF.front(String(x))) : [];
    if (!title || !cards.length) return send(res, 400, { error: 'Give the list a name.' });
    const bad = [...new Set(cards.filter(nm => !db[nm]))]; if (bad.length) return send(res, 400, { error: 'No card data for: ' + bad.join(', ') });
    return send(res, 200, { id: saveList(title, cards) });
  }
  return send(res, 404, { error: 'Not found.' });
}
function saveList(title, cards) {
  const slug = title.replace(/[^A-Za-z0-9]+/g, '-').replace(/^-+|-+$/g, '').toLowerCase().slice(0, 50) || 'list';
  fs.mkdirSync(CUSTOM, { recursive: true });
  fs.writeFileSync(path.join(CUSTOM, slug + '.txt'), ['# ' + title, '~~Commanders~~', '1 Rograkh, Son of Rohgahh', '1 Silas Renn, Seeker Adept', '', '~~Mainboard~~'].concat(cards.map(nm => '1 ' + nm)).join('\n') + '\n');
  return 'custom:' + slug + '.txt';
}
// ---------------------------------------------------------------- card images (Card gallery tab, card previews)
// Scryfall's image for a card, fetched once by exact name and kept in data/images/ (gitignored). Only the card name is sent.
const IMAGES = path.join(ROOT, 'data', 'images');
let noLab = false;
let imgQueue = Promise.resolve();
const imgFile = (name) => path.join(IMAGES, name.replace(/[^A-Za-z0-9]+/g, '_').replace(/^_|_$/g, '') + '.jpg');
async function cardImage(res, name) {
  name = SF.front(name).slice(0, 200); if (!name) return send(res, 400, 'No card name.', 'text/plain');
  const file = imgFile(name);
  if (!fs.existsSync(file)) {
    // one download at a time, about two a second, backing off when Scryfall says to slow down
    const job = imgQueue.then(async () => {
      if (fs.existsSync(file)) return;
      const wait = (ms) => new Promise((ok) => setTimeout(ok, ms));
      let r;
      for (let tries = 0; tries < 4; tries++) {
        r = await fetch('https://api.scryfall.com/cards/named?format=image&version=normal&exact=' + encodeURIComponent(name), { headers: { 'User-Agent': 'rog-simulator/1.0', Accept: 'image/*' } });
        await wait(600);                       // the card-name endpoint allows about two requests a second
        if (r.status !== 429) break;
        await wait(3000 * (tries + 1));        // rate limited: back off and try again
      }
      if (!r.ok) throw new Error('Scryfall has no image for ' + name + ' (HTTP ' + r.status + ')');
      fs.mkdirSync(IMAGES, { recursive: true });
      fs.writeFileSync(file, Buffer.from(await r.arrayBuffer()));
    });
    imgQueue = job.catch(() => {});
    await job;
  }
  res.writeHead(200, { 'Content-Type': 'image/jpeg', 'Cache-Control': 'max-age=604800' });
  res.end(fs.readFileSync(file));
}
async function main() {
  const args = process.argv.slice(2); const pi = args.indexOf('--port'); const port = pi >= 0 ? +args[pi + 1] : 4517;
  const ti = args.indexOf('--threads'); if (ti >= 0 && +args[ti + 1] > 0) labArgs = ['--threads', String(Math.round(+args[ti + 1]))];
  noLab = args.includes('--no-lab'); // for working on the page: no simulator is built or started (runs fail; the card gallery works)
  if (!noLab) {
    buildLab();
    ENGINE = crypto.createHash('sha1').update(fs.readFileSync(EXE)).digest('hex').slice(0, 12);
    await startLab();
    process.on('exit', () => { closing = true; try { lab.kill(); } catch (e) { /* already gone */ } });
    const stale = pruneCache(); if (stale) console.log(`Removed ${stale} saved results from an older version of the simulator.`);
  }
  const server = http.createServer((req, res) => {
    const url = new URL(req.url, 'http://localhost');
    if (url.pathname === '/' || url.pathname === '/index.html') return send(res, 200, fs.readFileSync(path.join(__dirname, 'index.html')), 'text/html; charset=utf-8');
    if (url.pathname === '/img') return cardImage(res, String(url.searchParams.get('n') || '')).catch((e) => { if (!res.headersSent) send(res, 502, String(e && e.message || e), 'text/plain'); });
    if (!url.pathname.startsWith('/api/')) return send(res, 404, 'Not found', 'text/plain');
    api(req, res, url).catch((e) => { console.error(e); if (!res.headersSent) send(res, 500, { error: String(e && e.message || e) }); });
  });
  server.listen(port, '127.0.0.1', () => {
    const link = `http://localhost:${port}`;
    console.log(`Deck lab running at ${link}   (${noLab ? 'no simulator: --no-lab' : labInfo.threads + ' simulation threads'}; Ctrl+C to stop)`);
    if (!args.includes('--no-open')) require('child_process').exec(process.platform === 'win32' ? `start "" "${link}"` : process.platform === 'darwin' ? `open "${link}"` : `xdg-open "${link}"`, () => {});
  });
}
if (require.main === module) main().catch((e) => { console.error(e); process.exit(1); });
module.exports = { pairedNames, tally, cfgOf };

// Collects the results of the studies in research/ into gui/findings.json, which the deck lab's "Guide and findings"
// tab shows. Run it again after a study finishes:   node tools/build_findings.js
// Nothing is simulated here: it only reads result files, and skips the ones that do not exist yet.
'use strict';
const fs = require('fs'), path = require('path');
const ROOT = path.join(__dirname, '..'), R = (...p) => path.join(ROOT, 'research', ...p);
const json = (f) => { try { return JSON.parse(fs.readFileSync(f, 'utf8')); } catch (e) { return null; } };
const text = (f) => { try { return fs.readFileSync(f, 'utf8').replace(/\r/g, ''); } catch (e) { return null; } };
const cardsOf = (f) => { const t = text(f); return t ? t.split('\n').map(l => /^1 (.+?)\s*$/.exec(l)).filter(Boolean).map(m => m[1]).slice(2) : null; };
const OLD = 'Score: 1.25 × turn 1 + 1 × turn 2 + 0.25 × turn 3; an attempt without protection counts half.';
const NEW = 'Score: 1.5 × turn 1 + 1 × turn 2 + 0.1 × turn 3; each attempt counts for its chance to resolve against three Blue Farm decks.';

// ---- card packages
function packs(file, title, blurb, measure) {
  const j = json(file); if (!j) return null;
  return { title, blurb, measure, deck: j.deck, games: j.games, rows: j.rows.map(r => ({ name: r.name, d: 100 * r.x.d, moe: 196 * r.x.se, t1: 100 * r.x.by[0], by2: 100 * r.x.by[1], backup: 100 * r.backup })) };
}
const packSets = [
  packs(R('12_variants', 'groups.json'), 'Packages of the final list, against empty slots', 'Each package is taken out of the final list and the same games are played again. This says whether a package does anything; whether it earns its slots is the "Variants" section.', NEW),
  packs(R('12_variants', 'powder_keeps.json'), 'Serum Powder (never exiling Griselbrand, Underworld Breach or Brain Freeze)', 'Serum Powder in its slot against an empty slot and against other cards, when a hand holding one of the three cards is not exiled.', NEW),
  packs(R('12_variants', 'powder.json'), 'Serum Powder (only Griselbrand is safe)', 'The same test with the engine\'s default rule.', NEW),
  packs(R('03_card_groups', 'first', 'result.json'), 'Packages of the first best list', 'Against empty slots ("against blanks") and against the best other cards for the same slots.', OLD),
  packs(R('03_card_groups', 'second', 'result.json'), 'Packages that are not in the list', 'Untap effects, Mox Opal with more artifacts, mana rocks instead of the tapped two-mana lands. A positive number means the list gets better with the package in.', OLD),
  packs(R('07_tapped_lands', 'packs.json'), 'Two-mana lands that enter tapped', 'The four lands against ordinary lands.', OLD),
  packs(R('06_rocks_and_draw', 'rocks_list.json'), 'Mana rocks in the weakest land slot', 'Each rock instead of the weakest land of the list.', OLD),
  packs(R('06_rocks_and_draw', 'rocks_no_burst.json'), 'Mana rocks, in a list without the tapped two-mana lands', '', OLD),
].filter(Boolean);

// ---- the lists of every stage on the same games
const LIST_NAMES = { '1_hand_built': 'Hand-built list ("THE BIG G")', '2_protected_light': 'Hand-tuned, protected', '3_first_search': 'First search', '4_recheck': 'Re-check (Vexing Bauble in)',
  '5_fast_search': 'Speed-first search', '6_resolve_search': 'Final: best against three Blue Farm decks' };
const lists = Object.keys(LIST_NAMES).map(k => { const j = json(R('summary', 'lists', k + '.json')); return j && { key: k, name: LIST_NAMES[k], deck: j.deck, games: j.games, ...j.base }; }).filter(Boolean);

// ---- what three opponents hold, and what each kind of backup is worth
const pod = (() => {
  const j = json(R('10_opponents', 'result.json')); if (!j) return null;
  const key = Object.keys(j).find(k => k.startsWith('engine:') && k.endsWith('|1|trap')); if (!key) return null;
  const label = key.split('|')[0];
  return [1, 2].flatMap(T => [['trap', 'Free counterspells (Force of Will, Force of Negation, Pact, a live Mindbreak Trap)'], ['paid', '…plus one-mana stops, if the mana is held']].map(([tier, name]) => ({ turn: T, name, p: j[`${label}|${T}|${tier}`] })));
})();
const backup = (() => {
  const v = json(R('10_opponents', 'resist.json')); if (!v) return null;
  const choose = (n, k) => { let c = 1; for (let i = 0; i < k; i++) c = c * (n - i) / (i + 1); return c; };
  const fight = (o, free, paid, mis) => {
    const left = (d) => { const k = free + paid - o.s - d; if (k <= 0) return 1; const own = o.m && (paid >= 1 || mis >= 1) ? 1 : 0; return k + mis <= o.c + own ? 1 : 0; };
    return o.d ? v.daze * left(1) + (1 - v.daze) * left(0) : left(0);
  };
  const stand = (o, free, paid, mis, grid, bau) => {
    if (grid) return free >= 1 ? v.answer * stand(o, free - 1, paid, mis, false, bau) + (1 - v.answer) : 1;
    if (bau) { const thr = fight(o, 0, paid, 0); return mis >= 1 ? v.answer * fight(o, free, paid, mis - 1) + (1 - v.answer) * thr : free >= 1 ? v.answer * fight(o, free - 1, paid, mis) + (1 - v.answer) * thr : thr; }
    return fight(o, free, paid, mis);
  };
  const p = (win, T, o) => { const q = v.q[T]; let tot = 0; for (const [f, m, x, pr] of v.pods[win][T]) for (let j = 0; j <= m; j++) tot += pr * choose(m, j) * q ** j * (1 - q) ** (m - j) * stand({ s: 0, c: 0, ...o }, f, j, x, !!o.grid, !!o.bau); return tot; };
  const rows = [['Nothing', {}], ['Mental Misstep', { m: true }], ['Vexing Bauble in play', { bau: true }], ['Daze', { d: true }], ['A one-mana counterspell', { c: 1 }], ['Force of Will or Pact of Negation', { s: 1 }],
    ['Force of Will and a one-mana counterspell', { s: 1, c: 1 }], ['Defense Grid or an equipped Conqueror\'s Flail', { grid: true }], ['Two free counterspells', { s: 2 }]];
  return { q: v.q, daze: v.daze, answer: v.answer, rows: rows.map(([name, o]) => ({ name, poly: [1, 2, 3].map(T => p('poly', T, o)), necro: [1, 2, 3].map(T => p('necro', T, o)) })) };
})();

// ---- land count
const lands = (() => {
  const t = text(R('05_land_count', 'report.txt')); if (!t) return null;
  const rows = [];
  for (const l of t.split('\n')) { const m = /^\s+(\d\d)\s+([\d.]+)\s+([\d.]+)\s+([\d.]+)\s+([\d.]+)\s+\(\s*([\d.]+)\)\s+([\d.]+)\s+(\S+)/.exec(l); if (m) rows.push({ lands: +m[1], t1: +m[2], by2: +m[3], by3: +m[4], backup: +m[5], score: +m[7], vs: m[8] === '-' ? 0 : +m[8] }); }
  return rows.length ? rows : null;
})();

// ---- variants of the final list
const VARIANTS = { no_necro: 'No Necropotence line', no_reanimation: 'No reanimation', no_risky_tutors: 'No risky tutors (Demonic Consultation, Tainted Pact, Gamble)', all_in: 'All-in: no protection' };
const finalCards = cardsOf(R('11_resolve_search', 'final', 'list.txt'));
const variants = Object.keys(VARIANTS).map(k => {
  const j = json(R('12_variants', k + '_vs_final.json')), now = cardsOf(R('12_variants', k + '.txt')); if (!j || !now || !finalCards) return null;
  const count = (a, c) => a.filter(x => x === c).length, uniq = (a) => [...new Set(a)];
  return { key: k, name: VARIANTS[k], out: uniq(finalCards).filter(c => count(finalCards, c) > count(now, c)).sort(), in: uniq(now).filter(c => count(now, c) > count(finalCards, c)).sort(),
    games: j.games, d: 100 * j.diff.d, moe: 196 * j.diff.se, by: j.diff.by.map(x => 100 * x), base: j.base, other: j.other };
}).filter(Boolean);

// ---- win rate against a pod
const winrate = (() => {
  const w = json(R('13_win_rate', 'winrate.json')), c = json(R('13_win_rate', 'convert.json')); if (!w || !c) return null;
  const pods = Object.entries(w.pods).map(([key, p]) => ({ key, label: p.label, ...p.central, low: p.low ? p.low.win_rate : null, high: p.high ? p.high.win_rate : null }));
  const NAMES = { final: 'Final list', previous_best: 'Previous best (re-check)', fast: 'Speed-first search', no_necro: 'No Necropotence line', no_reanimation: 'No reanimation', no_risky_tutors: 'No risky tutors', all_in: 'All-in: no protection' };
  const l = json(R('13_win_rate', 'lists.json'));
  const lists = l ? Object.entries(l).map(([k, v]) => ({ key: k, name: NAMES[k] || k, spot: v.griselbrand.wins, ...v['3farm_removal'], two: v['2farm_removal'].win_rate })) : [];
  return { pods, lists, judgment: w.judgment, worth: w.griselbrand_worth, outcomes: c.outcomes.full, positions: c.positions };
})();

const whatif = (file, title) => { const t = text(file); return t ? { title, text: t.split('\n').filter(l => l.trim()).slice(0, 12).join('\n') } : null; };
const out = { built: new Date().toISOString().slice(0, 10), measure: NEW, finalList: finalCards, lists, winrate, pod, backup, lands, packSets, variants,
  notes: [whatif(R('12_variants', 'powder_mulligan_only.txt'), 'Serum Powder: mulligans only (the list with Powder used in mulligans, against the same list never using it)')].filter(Boolean) };
fs.writeFileSync(path.join(ROOT, 'gui', 'findings.json'), JSON.stringify(out));
console.log(`gui/findings.json: ${lists.length} lists, ${packSets.length} package sets (${packSets.reduce((a, s) => a + s.rows.length, 0)} rows), ${variants.length} variants, land count ${lands ? lands.length : 0} rows`);

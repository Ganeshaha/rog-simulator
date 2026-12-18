// Collects the results of the studies in research/ into gui/findings.json, which the deck lab's "Overview" and "Results"
// tabs show. Run it again after a study finishes:   node tools/build_findings.js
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

// ---- the current picture: ranking, card decisions, the field, the timeline (the "Overview" and "Results" tabs)
// A ranking source is a `rogsim-after rate` table (one row per run label) with its paired differences; the newest study
// that has one is used. Run labels are named here (research/CONTEXT.md section 6); a label that is not named is left out.
const RANK_SOURCES = [
  { dir: R('28_field'), study: 'research/28_field', date: '2026-12-18', central: 'rerank_central.txt', race: 'rerank_race.txt', diff: 'rerank_diff.txt', diffRace: 'rerank_diff_race.txt',
    model: 'Before the engine fixes of research/30: tutors never fetch protection, Bowmasters and Opposition Agent are not modelled.' },
  { dir: R('30_engine_fixes'), study: 'research/30_engine_fixes', date: '2026-12-18', central: 'rank_central.txt', race: 'rank_race.txt', diff: 'rough_diffs.txt', diffRace: 'rank_race_diff.txt',
    model: 'After the engine fixes of research/30: tutors may fetch protection, Bowmasters caps Griselbrand, only Swat or a redirect answers Otawara, Opposition Agent / Lavinia / Dispel modelled. Card swaps are rough screens (20,000 games). Poly-Reanimator + Ad Nauseam is left out: these runs still overrate Ad Nauseam (research/34: it costs 1.1 to 2.3 points).' },
];
const RUN_NAMES = {
  F28_TPa: { name: 'Poly-Reanimator + Tainted Pact', deck: 'custom:poly_rog_final_v3_pact.txt' },
  F28_CPb: { name: 'Poly-Reanimator + Tainted Pact + Flare', deck: 'custom:poly_rog_final_v3_pact_flare.txt' },
  P7a_ww: { name: 'Poly-Reanimator', deck: 'custom:poly_rog_final_v2.txt' },
  P0_ww: { name: 'Pure Poly' },
  P8d_ww: { name: 'Poly-Reanimator + Ad Nauseam' },
  NF_ww: { name: 'Hybrid', deck: 'custom:poly_rog_final.txt' },
  ND_held_ww: { name: 'Hybrid, no depletion lands', deck: 'custom:poly_rog_final_no_depletion.txt' },
  N0_ww: { name: 'Poly + Necro' },
  // research/30 labels (P8d, + Ad Nauseam, left out on purpose: overstated, see RANK_SOURCES)
  TPa: { name: 'Poly-Reanimator + Tainted Pact', deck: 'custom:poly_rog_final_v3_pact.txt' },
  CPb: { name: 'Poly-Reanimator + Tainted Pact + Flare', deck: 'custom:poly_rog_final_v3_pact_flare.txt' },
  P7a: { name: 'Poly-Reanimator', deck: 'custom:poly_rog_final_v2.txt' },
  NF: { name: 'Hybrid', deck: 'custom:poly_rog_final.txt' },
  NDh: { name: 'Hybrid, no depletion lands', deck: 'custom:poly_rog_final_no_depletion.txt' },
  R_TPa: { name: 'Poly-Reanimator + Tainted Pact' }, R_CPb: { name: 'Poly-Reanimator + Tainted Pact + Flare' }, R_NF: { name: 'Hybrid' },
};
// single swaps and pairs measured against a list (the label on the left of a difference row)
const SWAP_NAMES = {
  F28_TPa: 'Steam Vents → Tainted Pact', F28_TPc: 'Proteus Staff → Tainted Pact', F28_HPa: 'Steam Vents → Tainted Pact, only ever held',
  F28_FPa: 'Steam Vents → Flare of Duplication', F28_FPd: 'Proteus Staff → Flare of Duplication',
  F28_CPb: 'Steam Vents → Tainted Pact and Luxury Suite → Flare', F28_CPd: 'Steam Vents → Tainted Pact and Proteus Staff → Flare',
  F28_FNe: 'Dispel → Flare of Duplication',
  // research/30 rough screens (the Ad Nauseam ones left out: overstated)
  R_TPa_a: 'Scheming Symmetry → Dispel', R_TPa_b: 'Proteus Staff → Dispel', R_TPa_c: 'Scheming Symmetry → Force of Negation', R_TPa_d: 'Luxury Suite → Dispel',
  R_TPa_e: 'Mental Misstep → Dispel', R_TPa_f: 'Scheming Symmetry → Flare of Duplication', R_TPa_g: 'Proteus Staff → Grim Tutor', R_TPa_h: 'Ricochet Trap → Dispel',
  R_CPb_a: 'Scheming Symmetry → Dispel', R_CPb_b: 'Proteus Staff → Dispel', R_CPb_c: 'Ricochet Trap → Dispel', R_CPb_d: 'Mental Misstep → Dispel', R_CPb_e: 'Scheming Symmetry → Force of Negation',
  R_NF_a: 'Scheming Symmetry → Spell Pierce', R_NF_b: 'Dispel → Flare of Duplication', R_NF_c: 'Scheming Symmetry → Flare of Duplication', R_NF_d: 'Ricochet Trap → Spell Pierce',
  R_NF_e: 'Mental Misstep → Spell Pierce', R_NF_f: 'Scheming Symmetry → Force of Negation',
};
// a swap measured against a list that already has part of it: what is left of the change
const SWAP_VS = { 'F28_CPb|F28_TPa': 'Luxury Suite → Flare of Duplication', 'F28_CPd|F28_TPa': 'Proteus Staff → Flare of Duplication' };
const POD_NAMES = { field_removal: 'TopDeck field', '3farm_removal': '3 Blue Farm', '2farm_removal': '2 Blue Farm + 1 other', '3farm': '3 Blue Farm, counterspells only', field_removal_x: 'TopDeck field, harsher reading' };
function rateTable(file) {
  const t = text(file); if (!t) return null;
  const lines = t.split('\n').filter(l => l.trim()); const head = lines.shift();
  const pods = head.split('|').pop().trim().split(/\s+/);
  const rows = {};
  for (const l of lines) {
    const parts = l.split('|'), lab = parts[0].trim().split(/\s+/), cells = [...parts[parts.length - 1].matchAll(/(-?[\d.]+) \+\/- ([\d.]+)/g)];
    if (!cells.length) continue;
    rows[lab[0]] = { t1: +lab[1], by2: +lab[2], by3: +lab[3], spot: +(parts[2] || '').trim().split(/\s+/)[0], pods: Object.fromEntries(pods.map((p, i) => [p, cells[i] ? { v: +cells[i][1], moe: +cells[i][2] } : null])) };
  }
  return { pods, rows };
}
function diffTable(file) {
  const t = text(file); if (!t) return null;
  const lines = t.split('\n').filter(l => l.trim()); const head = lines.shift();
  const pods = head.replace(/^difference \(win rate, points\)/, '').trim().split(/\s+/);
  return lines.map(l => { const m = /^(\S+) - (\S+)\s+(.*)$/.exec(l.trim()); if (!m) return null; const c = [...m[3].matchAll(/([+-]?[\d.]+) \+\/- ([\d.]+)/g)];
    return { a: m[1], b: m[2], pods: Object.fromEntries(pods.map((p, i) => [p, c[i] ? { d: +c[i][1], moe: +c[i][2] } : null])) }; }).filter(Boolean);
}
const current = (() => {
  const src = RANK_SOURCES.slice().reverse().find(s => fs.existsSync(path.join(s.dir, s.central))); if (!src) return null;
  const C = rateTable(path.join(src.dir, src.central)), RC = rateTable(path.join(src.dir, src.race));
  const ranking = Object.entries(RUN_NAMES).filter(([k]) => C.rows[k]).map(([k, v]) => ({ key: k, ...v, ...C.rows[k], race: RC && RC.rows[k] ? RC.rows[k].pods : null }));
  const named = (k) => (RUN_NAMES[k] || {}).name;
  const decisions = (diffTable(path.join(src.dir, src.diff)) || []).filter(d => SWAP_NAMES[d.a] && named(d.b)).map(d => ({ swap: SWAP_VS[d.a + '|' + d.b] || SWAP_NAMES[d.a], into: named(d.b), result: named(d.a) || null, pods: d.pods }));
  const field = json(R('27_topdeck', 'field_summary.json'));
  return { source: src.study, date: src.date, model: src.model, pods: C.pods.map(p => ({ key: p, name: POD_NAMES[p] || p })), ranking, decisions,
    field: field && { blue: field.blue_share, bf: field.bf_share, oppBlue: field.opp_blue, oppBf: field.opp_bf, table: field.table_interaction_mean } };
})();
// what happened, newest first: one line each, for people who have not followed the work (curated from research/CONTEXT.md)
// pending: the study is still running (set it to false once its ranking is in RANK_SOURCES)
const TIMELINE = [
  { date: '18 Dec', study: 'research/34_ad_nauseam', title: 'Lion\'s Eye Diamond loop in the win check', text: 'With Breach in play the Diamond escapes again and again, so Breach + Diamond + any tutor wins: the model only counted one crack. Fixed for every line; worth +0.01 to +0.02, the ranking does not move.' },
  { date: '18 Dec', study: 'research/35_caverns_turn0', title: 'Gemstone Caverns tutor before turn 1', text: 'Not going first, a pregame Caverns pays for Mystical or Vampiric Tutor on an opponent\'s turn and untaps for our turn 1: turn-1 wins 6.2% → 6.8%, +0.02 to +0.06. Now on in every test.' },
  { date: '18 Dec', study: 'research/34_ad_nauseam', title: 'Ad Nauseam, paying life card by card', text: 'An Ad Nauseam turn wins on the spot about 25% of the time, not 80%: the hand usually has the pieces but no mana left for Breach. Adding it costs 1.1 to 2.3 points. No slot.' },
  { date: '18 Dec', study: 'research/33_staff_cut', title: 'Is Proteus Staff worth its slot?', text: 'Barely: about +0.13 against the field, nothing against Blue Farm; if opponents answer a waiting Staff more often, cutting it gains 0.15 there. A coin flip; it stays cuttable.' },
  { date: '18 Dec', study: 'research/32_chain_of_vapor', title: 'Chain of Vapor as fast mana', text: 'Modelled (bounce tapped rocks, sacrifice lands for copies): it loses 0.2 to 0.4 in every slot tried. Cast in 0.1% of games. Its value as interaction is not modelled.' },
  { date: '18 Dec', study: 'research/31_consult_cut', title: 'Is Demonic Consultation still needed?', text: 'Yes. Cutting it from Poly-Reanimator + Tainted Pact costs about half a point against the TopDeck field (for Steam Vents or Flusterstorm alike); cutting Pact instead costs a quarter. After Griselbrand most turns have one mana spare, not two, so the one-mana card is the one that finishes.' },
  { date: '18 Dec', study: 'research/30_engine_fixes', title: 'Engine fixes and a re-rank',
    text: 'Tutors may now fetch protection (+1 point for every list); Orcish Bowmasters limits Griselbrand to two activations; only Deflecting Swat or a redirect answers Otawara; Opposition Agent, Lavinia and Dispel join the Blue Farm model. Every list drops about 2 points, the order barely moves: Poly-Reanimator + Tainted Pact stays best, + Flare level with it. Best swap found: Scheming Symmetry → Flare in the Hybrid (+0.33).' },
  { date: '18 Dec', study: 'research/29_audit', title: 'Audit of the model', text: 'Sixteen places where the model is too kind or too harsh. Most of them favour the Hybrid, so read its gap to the Poly-Reanimator as close to a tie until the fixes are in.' },
  { date: '18 Dec', study: 'research/28_field', title: 'Real tables; Tainted Pact; Flare', text: 'Lists are now also scored against 25,461 real TopDeck tables. The Poly-Reanimator stays best. Steam Vents → Tainted Pact gains +0.2 there; Flare of Duplication helps against Blue Farm only.' },
  { date: '18 Dec', study: 'research/27_topdeck', title: 'What the tournament field looks like', text: '222 TopDeck events of the last two months, 8,585 lists. At our table sit on average 2.2 blue opponents but only 0.33 Blue Farm decks; the field is softer than three Blue Farm seats.' },
  { date: '18 Dec', study: 'research/26_verify_mull', title: 'Mulligans checked; Poly-Reanimator ahead', text: 'The new mulligans hold up. Under them the list without Necropotence (Poly-Reanimator) beats the Hybrid by 0.4 points.' },
  { date: '18 Dec', study: 'research/25_win_weights', title: 'Mulligans by win rate', text: 'Hands are now kept by what they add to the win rate, not by speed alone: +3 to +4 points for every list. Bare sevens go back more often; protected sixes are kept.' },
  { date: '18 Dec', study: 'research/21_exploration', title: 'Necropotence modelled; Hybrid', text: 'Necropotence valued by a turn-cycle model instead of a flat factor; the Hybrid (polymorph + Necropotence + reanimation) was the best list until the new mulligans.' },
  { date: '18 Dec', study: 'research/20_adversarial', title: 'Review: Otawara, reanimation', text: 'Otawara\'s real cost, and reanimation spells no longer stopped by removal on Rograkh: about +1 point for every list.' },
  { date: '18 Dec', study: 'research/18_overnight', title: 'Overnight study', text: 'Entomb + Reanimate +1.0; Rain of Filth and Paradise Mantle stay; Otawara counted as removal (−1.5 for everyone).' },
];
const OPEN = [
  'Packages to test as a whole later: the depletion lands, and the treasure cards (Curse of Opulence, Guild Artisan, the Talismans, Strike It Rich).',
  'A seven with Griselbrand, Lion\'s Eye Diamond and Exhume or Shallow Grave: keep it in the Poly-Reanimator? (about 1 in 100 sevens)',
  'Scheming Symmetry: what does an opponent fetch with it, and how often does it beat our attempt? Every Symmetry swap turns on this (research/30 guessed half the time).',
  'Flare of Duplication copying Entomb or a tutor is not modelled; copying a counterspell is.',
];

const whatif = (file, title) => { const t = text(file); return t ? { title, text: t.split('\n').filter(l => l.trim()).slice(0, 12).join('\n') } : null; };
const out = { built: new Date().toISOString().slice(0, 10), current, timeline: TIMELINE, open: OPEN, measure: NEW, finalList: finalCards, lists, winrate, pod, backup, lands, packSets, variants,
  notes: [whatif(R('12_variants', 'powder_mulligan_only.txt'), 'Serum Powder: mulligans only (the list with Powder used in mulligans, against the same list never using it)')].filter(Boolean) };
fs.writeFileSync(path.join(ROOT, 'gui', 'findings.json'), JSON.stringify(out));
console.log(`gui/findings.json: ${lists.length} lists, ${packSets.length} package sets (${packSets.reduce((a, s) => a + s.rows.length, 0)} rows), ${variants.length} variants, land count ${lands ? lands.length : 0} rows`);

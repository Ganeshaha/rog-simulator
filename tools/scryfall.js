'use strict';
/*
 * Card data from Scryfall, cached in data/cards.json (one record per card, keyed by its front-face name).
 * Only card names are ever sent. Scryfall asks for a User-Agent, an Accept header and no more than ten requests a second.
 */
const fs = require('fs');
const path = require('path');

const DB_PATH = path.join(__dirname, '..', 'data', 'cards.json');
const HEADERS = { 'User-Agent': 'rog-simulator/1.0', Accept: 'application/json' };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const front = (name) => String(name).split(' // ')[0].trim();

function loadDb() { return JSON.parse(fs.readFileSync(DB_PATH, 'utf8')); }
function saveDb(db) {
  const sorted = {}; for (const k of Object.keys(db).sort()) sorted[k] = db[k];
  fs.writeFileSync(DB_PATH, JSON.stringify(sorted, null, 1));
}
/** The fields the simulator and the GUI read, taken from the front face where the card has two. */
function slim(card) {
  const f = (card.card_faces && card.card_faces[0]) || {};
  const pick = (k) => (card[k] !== undefined && card[k] !== null && card[k] !== '' ? card[k] : f[k]);
  const out = {
    name: front(card.name), mana_cost: pick('mana_cost') || '', cmc: card.cmc || 0,
    type_line: front(card.type_line || f.type_line || ''), colors: pick('colors') || [], oracle_text: pick('oracle_text') || '',
  };
  if (card.produced_mana) out.produced_mana = card.produced_mana;
  if (card.color_identity) out.color_identity = card.color_identity;
  if (card.name !== out.name) out.full_name = card.name;
  return out;
}
/** Make sure every name is in the cache. Returns { db, added, notFound }. */
async function ensureCards(names, db) {
  db = db || loadDb();
  const want = [...new Set(names.map(front))].filter((n) => !db[n]);
  const added = [], notFound = [];
  for (let i = 0; i < want.length; i += 75) {
    const batch = want.slice(i, i + 75);
    const res = await fetch('https://api.scryfall.com/cards/collection', {
      method: 'POST', headers: Object.assign({ 'Content-Type': 'application/json' }, HEADERS),
      body: JSON.stringify({ identifiers: batch.map((name) => ({ name })) }),
    });
    if (!res.ok) throw new Error('Scryfall answered ' + res.status + ' for a card lookup');
    const body = await res.json();
    for (const card of body.data || []) { const s = slim(card); db[s.name] = s; added.push(s.name); }
    for (const nf of body.not_found || []) notFound.push(nf.name);
    if (i + 75 < want.length) await sleep(150);
  }
  // a name Scryfall files differently (an alternate spelling, a back face) is still wanted under the name asked for
  for (const n of want) if (!db[n] && !notFound.includes(n)) notFound.push(n);
  if (added.length) saveDb(db);
  return { db, added, notFound };
}
/** Card names that start with or contain the text, for the "add a card" box. */
async function autocomplete(q) {
  const res = await fetch('https://api.scryfall.com/cards/autocomplete?q=' + encodeURIComponent(q), { headers: HEADERS });
  if (!res.ok) return [];
  return ((await res.json()).data || []).map(front);
}

module.exports = { loadDb, saveDb, ensureCards, autocomplete, front, DB_PATH };

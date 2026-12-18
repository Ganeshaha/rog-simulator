#!/usr/bin/env node
/**
 * Every Magic card's name and rules (Oracle) text, from Scryfall's "Oracle Cards" bulk file: one record per card,
 * whatever its printings. Nothing about this project is sent: two plain downloads with a generic User-Agent.
 *   node tools/fetch_all_cards.js            -> data/all_cards.json  ({ name: rules text }), data/all_cards.txt (readable)
 *                                               data/grixis_noncreature.json / .txt: the ones a Rograkh / Silas polymorph list
 *                                               may play (legal in Commander, colour identity within blue / black / red,
 *                                               front face not a creature, so a polymorph cannot find it);
 *                                               grixis_noncreature_detail.json adds mana cost, mana value and type line
 * The download is about 25 MB compressed and is not kept; the two files written are about 10 MB each and are not in the repository.
 * A card with two faces is filed under its full name ("Fire // Ice") with both texts, each headed by its face's name.
 * Tokens, emblems, art cards and other non-cards are left out. Card names and rules text are property of Wizards of the Coast.
 */
'use strict';
const fs = require('fs'), path = require('path');
const HEAD = { 'User-Agent': 'rog-simulator/1.0', Accept: 'application/json' };
const SKIP = new Set(['token', 'double_faced_token', 'emblem', 'art_series', 'vanguard', 'scheme', 'planar', 'minigame', 'reversible_card']);

(async () => {
  const list = await (await fetch('https://api.scryfall.com/bulk-data', { headers: HEAD })).json();
  const item = list.data.find(d => d.type === 'oracle_cards');
  if (!item) throw new Error('Scryfall lists no "oracle_cards" bulk file');
  // Scryfall serves the file as gzipped JSON lines (one card a line); older listings gave a plain JSON array
  const url = item.jsonl_download_uri || item.download_uri;
  console.log(`downloading ${url} (${Math.round((item.compressed_size || item.size) / 1e6)} MB, updated ${item.updated_at.slice(0, 10)})`);
  let buf = Buffer.from(await (await fetch(url, { headers: { 'User-Agent': HEAD['User-Agent'] } })).arrayBuffer());
  if (buf[0] === 0x1f && buf[1] === 0x8b) buf = require('zlib').gunzipSync(buf);
  const body = buf.toString('utf8');
  const cards = body.trimStart().startsWith('[') ? JSON.parse(body) : body.split('\n').filter(l => l.trim()).map(l => JSON.parse(l));
  const out = {}, ours = new Set(), detail = {};
  for (const c of cards) {
    if (SKIP.has(c.layout) || (c.set_type === 'memorabilia' && !c.oracle_text && !c.card_faces)) continue;
    const text = c.card_faces && c.oracle_text == null ? c.card_faces.map(f => `${f.name}: ${f.oracle_text || ''}`.trim()).join('\n//\n') : (c.oracle_text || '');
    if (!(c.name in out) || text.length > out[c.name].length) out[c.name] = text;
    const front = (c.type_line || '').split(' // ')[0];
    if (c.legalities && c.legalities.commander === 'legal' && (c.color_identity || []).every(x => 'UBR'.includes(x)) && !/\bCreature\b/.test(front)) {
      ours.add(c.name);
      const f = c.card_faces && c.mana_cost == null ? c.card_faces[0] : c;
      detail[c.name] = { name: c.name, cost: f.mana_cost || '', mv: c.cmc || 0, type: c.type_line || '', text };
    }
  }
  const names = Object.keys(out).sort((a, b) => a.localeCompare(b, 'en'));
  const sorted = {}; for (const n of names) sorted[n] = out[n];
  const dir = path.join(__dirname, '..', 'data');
  fs.writeFileSync(path.join(dir, 'all_cards.json'), JSON.stringify(sorted, null, 0).replace(/","/g, '",\n"'));
  fs.writeFileSync(path.join(dir, 'all_cards.txt'), names.map(n => `${n}\n${sorted[n] || '(no rules text)'}\n`).join('\n'));
  console.log(`${names.length} cards written to data/all_cards.json and data/all_cards.txt (Scryfall data of ${item.updated_at.slice(0, 10)})`);
  const mine = names.filter(n => ours.has(n)), g = {}; for (const n of mine) g[n] = sorted[n];
  fs.writeFileSync(path.join(dir, 'grixis_noncreature.json'), JSON.stringify(g, null, 0).replace(/","/g, '",\n"'));
  fs.writeFileSync(path.join(dir, 'grixis_noncreature.txt'), mine.map(n => `${n}\n${g[n] || '(no rules text)'}\n`).join('\n'));
  // the same cards with mana cost, mana value and type line, for going through them
  fs.writeFileSync(path.join(dir, 'grixis_noncreature_detail.json'), '[\n' + mine.map(n => JSON.stringify(detail[n])).join(',\n') + '\n]\n');
  console.log(`${mine.length} of them are legal in Commander, within blue / black / red and not creatures: data/grixis_noncreature.json and .txt`);
})().catch(e => { console.error(e.message); process.exit(1); });

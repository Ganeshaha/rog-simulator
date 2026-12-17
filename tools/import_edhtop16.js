'use strict';
/*
 * Download tournament decklists listed on a saved EDHTop16 commander page.
 *
 *   node tools/import_edhtop16.js "<saved page.html>" [--since YYYY-MM-DD] [--months 3]
 *
 * Reads the entries on the saved page (player, event, date, standing), keeps the ones on or after --since
 * (default: three months back from today), fetches each entry's decklist page from edhtop16.com and writes
 *   decks/tournament/<date>_<standing>_<player>.txt   one file per list, in the format the simulator reads
 *   decks/tournament/index.json                       what each file is
 * It then makes sure data/cards.json has Scryfall data for every card in those lists.
 */
const fs = require('fs');
const path = require('path');
const { ensureCards } = require('./scryfall.js');

const MONTHS = ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'];
const OUT = path.join(__dirname, '..', 'decks', 'tournament');
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const ENT = { amp: '&', lt: '<', gt: '>', quot: '"', apos: "'", nbsp: ' ' };
const unhtml = (t) => t.replace(/<[^>]+>/g, '').replace(/&#x([0-9a-f]+);/gi, (_, h) => String.fromCodePoint(parseInt(h, 16)))
  .replace(/&#(\d+);/g, (_, d) => String.fromCodePoint(+d)).replace(/&(\w+);/g, (m, n) => ENT[n] || m).replace(/ /g, ' ').trim();

function parseEntries(html) {
  const out = [];
  const re = /<a [^>]*href="(https:\/\/edhtop16\.com\/tournament\/([^"\/]+)\/decklist\/([^"\/]+))"[^>]*>([\s\S]*?)<\/a>\s*<a [^>]*>([\s\S]*?)<\/a>\s*<span[^>]*>([\s\S]*?)<\/span>([\s\S]*?)(?=<div data-slot="card"|<button|$)/g;
  let m;
  while ((m = re.exec(html))) {
    const [, url, tournament, profile, player, event, dateTxt, rest] = m;
    const d = unhtml(dateTxt).match(/(\w+) (\d+)\w* (\d{4})/);
    const tail = unhtml(rest);
    const st = tail.match(/(\d+)\w*\s*\/\s*(\d+) players/), rec = tail.match(/Wins: (\d+) \/ Losses: (\d+) \/ Draws: (\d+)/);
    out.push({
      player: unhtml(player).replace(/^[^\p{L}\p{N}\[]+/u, '').trim(), event: unhtml(event).replace(/\s+/g, ' '),
      date: d ? `${d[3]}-${String(MONTHS.indexOf(d[1]) + 1).padStart(2, '0')}-${String(d[2]).padStart(2, '0')}` : null,
      standing: st ? +st[1] : null, players: st ? +st[2] : null,
      wins: rec ? +rec[1] : null, losses: rec ? +rec[2] : null, draws: rec ? +rec[3] : null, url, tournament, profile,
    });
  }
  return out;
}
/** The 98 cards and the commanders, from the data the decklist page carries. */
function parseDecklist(html) {
  const cards = [];
  const re = /\{"count":(\d+),"spice":[^,]*,"commanderPlayRate":[^,]*,"card":\{"id":"[^"]*","name":("(?:[^"\\]|\\.)*")/g;
  let m;
  while ((m = re.exec(html))) cards.push({ count: +m[1], name: JSON.parse(m[2]) });
  return cards;
}
const slug = (t) => t.normalize('NFKD').replace(/[^\x20-\x7e]/g, '').replace(/[^A-Za-z0-9]+/g, '-').replace(/^-+|-+$/g, '').toLowerCase().slice(0, 40) || 'player';

async function main() {
  const args = process.argv.slice(2);
  const file = args.find((a) => !a.startsWith('--'));
  if (!file) { console.error('usage: node tools/import_edhtop16.js "<saved page.html>" [--since YYYY-MM-DD] [--months 3]'); process.exit(1); }
  const opt = (k) => { const i = args.indexOf('--' + k); return i >= 0 ? args[i + 1] : undefined; };
  let since = opt('since');
  if (!since) { const d = new Date(); d.setMonth(d.getMonth() - +(opt('months') || 3)); since = d.toISOString().slice(0, 10); }
  const entries = parseEntries(fs.readFileSync(file, 'utf8')).filter((e) => e.date && e.date >= since)
    .sort((a, b) => a.standing - b.standing || b.players - a.players || (a.date < b.date ? 1 : -1));
  console.log(`${entries.length} entries on or after ${since}`);
  fs.mkdirSync(OUT, { recursive: true });
  const index = [], names = new Set();
  for (const e of entries) {
    const res = await fetch(e.url, { headers: { 'User-Agent': 'rog-simulator/1.0' } });
    if (!res.ok) { console.log(`  skipped (${res.status}): ${e.player}, ${e.event}`); continue; }
    const cards = parseDecklist(await res.text());
    const total = cards.reduce((a, c) => a + c.count, 0);
    if (!total) { console.log(`  skipped (no list on the page): ${e.player}, ${e.event}`); await sleep(800); continue; }
    const id = `${e.date}_${e.standing}of${e.players}_${slug(e.player)}`;
    const lines = [`# ${e.player}: ${e.standing === 1 ? '1st' : e.standing === 2 ? '2nd' : e.standing + 'th'} of ${e.players}, ${e.event}, ${e.date}`, `# ${e.url}`,
      '~~Commanders~~', '1 Rograkh, Son of Rohgahh', '1 Silas Renn, Seeker Adept', '', '~~Mainboard~~'];
    for (const c of cards) { lines.push(`${c.count} ${c.name}`); names.add(c.name); }
    fs.writeFileSync(path.join(OUT, id + '.txt'), lines.join('\n') + '\n');
    index.push(Object.assign({ id, file: `decks/tournament/${id}.txt`, cards: total }, e));
    console.log(`  ${String(total).padStart(3)} cards  ${e.date}  ${e.standing}/${e.players}  ${e.event}`);
    await sleep(800);
  }
  fs.writeFileSync(path.join(OUT, 'index.json'), JSON.stringify(index, null, 1));
  const r = await ensureCards([...names]);
  console.log(`${index.length} lists written to decks/tournament; ${r.added.length} cards added to data/cards.json` + (r.notFound.length ? `; not found on Scryfall: ${r.notFound.join(', ')}` : ''));
}
main().catch((e) => { console.error(e); process.exit(1); });

// Writes src/sim/tables.rs from tools/kinds.js: card kind ids, costs and per-kind tables. Run it after adding a card kind:
//     node tools/gen_tables.js > src/sim/tables.rs
const S = require('./kinds.js'), T = S;
const out = [];
out.push('// Generated from tools/kinds.js by tools/gen_tables.js: do not edit by hand. Card kind ids, costs and per-kind tables.');
out.push('#![allow(dead_code)]');
out.push(`pub const NK: usize = ${S.NK};`);
S.KN.forEach((k, i) => out.push(`pub const ${k}: u8 = ${i};`));
out.push(`pub const NEW0: u8 = ${T.NEW0};\npub const LANDT0: u8 = ${T.LANDT0};\npub const ROCK0: u8 = ${T.ROCK0};\npub const BLANK0: u8 = ${T.BLANK0};`);
const arr = (name, ty, a) => out.push(`pub static ${name}: [${ty}; ${a.length}] = [${Array.from(a).join(', ')}];`);
out.push(`pub static KN: [&str; NK] = [${S.KN.map(k => JSON.stringify(k)).join(', ')}];`);
arr('KT', 'u16', S.KT); arr('KM', 'u8', S.KM); out.push(`pub static KC: [[u8; 4]; NK] = [${S.KC.map(c => '[' + c.join(', ') + ']').join(', ')}];`); arr('KV', 'u8', S.KV);
arr('LAND_ORDER', 'u8', T.LAND_ORDER); arr('LAND_RANK', 'i8', T.LAND_RANK); arr('FORCED_FREE', 'u8', T.FORCED_FREE); arr('IS_TUTOR', 'u8', T.IS_TUTOR);
arr('WANY_ORDER', 'u8', T.WANY_ORDER); arr('WIS_ORDER', 'u8', T.WIS_ORDER); arr('KEEP_PRI', 'i16', T.KEEP_PRI); arr('AUTO_MASK', 'i8', T.AUTO_MASK); arr('AUTO_N', 'u8', T.AUTO_N);
arr('ENTERS_TAPPED', 'u8', T.ENTERS_TAPPED); arr('IS_ISLAND', 'u8', T.IS_ISLAND); arr('IS_ROCK', 'u8', T.IS_ROCK); arr('DEPL_COL', 'i8', T.DEPL_COL); arr('SACL_COL', 'i8', T.SACL_COL);
arr('PB', 'u16', T.PB); arr('KEEP_BONUS', 'i16', T.KEEP_BONUS); arr('CANON', 'u8', T.CANON); arr('CANTRIPS', 'u8', T.CANTRIPS); arr('IS_WHEEL', 'u8', T.IS_WHEEL);
arr('NEED_GY', 'u8', T.NEED_GY); arr('REANIMATORS', 'u8', T.REANIMATORS);
// FILTER_OUT and FETCH_TARGETS as per-kind tables
const fo = new Array(S.NK).fill(null); for (const [k, v] of Object.entries(T.FILTER_OUT)) fo[+k] = v;
out.push(`pub static FILTER_OUT: [[u8; 2]; NK] = [${fo.map(v => v ? `[${v[0]}, ${v[1]}]` : '[0, 0]').join(', ')}];`);
const ft = new Array(S.NK).fill(null); for (const [k, v] of Object.entries(T.FETCH_TARGETS)) ft[+k] = v;
out.push(`pub static FETCH_TARGETS: [&[u8]; NK] = [${ft.map(v => v ? `&[${v.join(', ')}]` : '&[]').join(', ')}];`);
out.push(`pub static NAME2KEY: &[(&str, &str)] = &[${Object.entries(S.NAME2KEY).map(([a, b]) => `(${JSON.stringify(a)}, ${JSON.stringify(b)})`).join(', ')}];`);
out.push(`pub static GENERIC_NAME: &[(&str, &str)] = &[${Object.entries(T.GENERIC_NAME).map(([a, b]) => `(${JSON.stringify(a)}, ${JSON.stringify(b)})`).join(', ')}];`);
out.push(`pub static COLOUR_WORD: [&str; 8] = [${T.COLOUR_WORD.map(x => JSON.stringify(x)).join(', ')}];`);
out.push(`pub static PROT_NAMES: [&str; ${T.PROT_NAMES.length}] = [${T.PROT_NAMES.map(x => JSON.stringify(x)).join(', ')}];`);
process.stdout.write(out.join('\n') + '\n');

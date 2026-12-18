'use strict';
/*
 * Card kinds: what every card the simulator knows is (type, colours, cost) and the per-kind tables the Rust engine
 * reads. This file is the place to add a card kind. It holds no rules: the engine is src/sim/*.rs.
 *
 * After changing it, write the Rust tables again and rebuild:
 *     node tools/gen_tables.js > src/sim/tables.rs
 *     cargo build --release
 * Add new kinds after the existing ones (before `const NK`), so that the ids of the others do not move. A new kind
 * usually also needs: its card name in NAME2KEY, a keep priority in KEEP_PRI, a place in WANY_ORDER / WIS_ORDER if a
 * tutor may fetch it, and the rule itself in src/sim/expand.rs (and src/sim/game.rs if it does something when played).
 */
const U = 1, B = 2, R = 4;
const T_LAND = 1, T_ART = 2, T_CRE = 4, T_INST = 8, T_SORC = 16, T_ENCH = 32, T_PW = 64, T_LEG = 128, T_TOK = 256;

// ---------------------------------------------------------------- card kinds
const KN = [], KT = [], KM = [], KC = [], KV = [], KID = {};
function def(key, types, mask, cost, mv) {
  const id = KN.length;
  KN.push(key); KT.push(types); KM.push(mask || 0);
  const c = cost || [0, 0, 0, 0];
  KC.push(c); KV.push(mv === undefined ? c[0] + c[1] + c[2] + c[3] : mv); KID[key] = id;
  return id;
}
// lands
const TOMB = def('TOMB', T_LAND), CITY = def('CITY', T_LAND), CAVERNS = def('CAVERNS', T_LAND), TOWER = def('TOWER', T_LAND),
  VEIN = def('VEIN', T_LAND), NEEDLE = def('NEEDLE', T_LAND), LAND_U = def('LAND_U', T_LAND), RAINBOW = def('RAINBOW', T_LAND),
  ORCHARD = def('ORCHARD', T_LAND), DUAL_BR = def('DUAL_BR', T_LAND), DUAL_UB = def('DUAL_UB', T_LAND), DUAL_UR = def('DUAL_UR', T_LAND),
  FETCH_ALL = def('FETCH_ALL', T_LAND), FETCH_BRUR = def('FETCH_BRUR', T_LAND), FETCH_UBUR = def('FETCH_UBUR', T_LAND), FETCH_BRUB = def('FETCH_BRUB', T_LAND);
// artifacts
const CHROME = def('CHROME', T_ART), DIAMOND = def('DIAMOND', T_ART), OPAL = def('OPAL', T_ART | T_LEG), AMBER = def('AMBER', T_ART | T_LEG),
  PETAL = def('PETAL', T_ART), LED = def('LED', T_ART), SOLRING = def('SOLRING', T_ART, 0, [1, 0, 0, 0]), VAULT = def('VAULT', T_ART, 0, [1, 0, 0, 0]),
  MONOLITH = def('MONOLITH', T_ART, 0, [2, 0, 0, 0]), SIGNET = def('SIGNET', T_ART, 0, [2, 0, 0, 0]), FELLWAR = def('FELLWAR', T_ART, 0, [2, 0, 0, 0]), DRUM = def('DRUM', T_ART, 0, [1, 0, 0, 0]),
  MANTLE = def('MANTLE', T_ART), AMULET = def('AMULET', T_ART), POWDER = def('POWDER', T_ART, 0, [3, 0, 0, 0]),
  WISHCLAW = def('WISHCLAW', T_ART, B, [1, 0, 1, 0]), VART2 = def('VART2', T_ART, 0, [2, 0, 0, 0]), BLANK_ART = def('BLANK_ART', T_ART);
// mana spells
const DARKRIT = def('DARKRIT', T_INST, B, [0, 0, 1, 0]), CABAL = def('CABAL', T_INST, B, [1, 0, 1, 0]), CULLING = def('CULLING', T_INST, B, [0, 0, 1, 0]),
  RITE = def('RITE', T_SORC, R, [0, 0, 0, 1]), PLUNGE = def('PLUNGE', T_SORC, R, [0, 0, 0, 1]), RAIN = def('RAIN', T_INST, B, [0, 0, 1, 0]),
  SSG = def('SSG', T_CRE, R, [2, 0, 0, 1]), JESKA = def('JESKA', T_SORC, R, [2, 0, 0, 1]), RIT3R = def('RIT3R', T_INST, R, [1, 0, 0, 1]),
  STRIKE = def('STRIKE', T_SORC, R, [0, 0, 0, 1]), FLARE = def('FLARE', T_INST, R, [1, 0, 0, 2]);
// tutors
const VAMP = def('VAMP', T_INST, B, [0, 0, 1, 0]), MYSTICAL = def('MYSTICAL', T_INST, U, [0, 1, 0, 0]), SEAL = def('SEAL', T_SORC, B, [0, 0, 1, 0]),
  DT = def('DT', T_SORC, B, [1, 0, 1, 0]), INTENT = def('INTENT', T_SORC, B, [1, 0, 1, 0]), PACT = def('PACT', T_INST, B, [1, 0, 1, 0]),
  CONSULT = def('CONSULT', T_INST, B, [0, 0, 1, 0]), GAMBLE = def('GAMBLE', T_SORC, R, [0, 0, 0, 1]), BESEECH = def('BESEECH', T_SORC, B, [1, 0, 3, 0]);
// win attempts
const NECRO = def('NECRO', T_ENCH, B, [0, 0, 3, 0]), ADN = def('ADN', T_INST, B, [3, 0, 2, 0]),
  POLY = def('POLY', T_SORC, U, [3, 1, 0, 0]), TRANSMOG = def('TRANSMOG', T_SORC, R, [3, 0, 0, 1]), SCRAMBLE = def('SCRAMBLE', T_SORC, R, [2, 0, 0, 2]),
  CHAOS = def('CHAOS', T_INST, U | R, [3, 1, 0, 1]), DIVERGENT = def('DIVERGENT', T_INST, R, [3, 0, 0, 1], 7 /* undaunted: 6R-3; MV stays 7 */),
  LUKKA = def('LUKKA', T_PW | T_LEG, R, [3, 0, 0, 2]);
// attack payoffs, creatures
const CURSE = def('CURSE', T_ENCH, R, [0, 0, 0, 1]), ARTISAN = def('ARTISAN', T_ENCH | T_LEG, R, [1, 0, 0, 1]),
  RAGAVAN = def('RAGAVAN', T_CRE | T_LEG, R, [0, 0, 0, 1]), BIRGI = def('BIRGI', T_CRE | T_LEG, R, [2, 0, 0, 1]), GEIST = def('GEIST', T_CRE | T_LEG, U, [1, 1, 0, 0]),
  GRISEL = def('GRISEL', T_CRE | T_LEG, B, [4, 0, 4, 0]), ORACLE = def('ORACLE', T_CRE, U, [0, 2, 0, 0]);
// tokens, commanders, tutor wildcards, blanks
const TREASURE = def('TREASURE', T_ART | T_TOK), ROG = def('ROG', T_CRE | T_LEG, R), SILAS = def('SILAS', T_CRE | T_ART | T_LEG, U | B, [1, 1, 1, 0]),
  W_ANY = def('W_ANY', 0), W_IS = def('W_IS', 0);
const BLANK0 = def('BLANK_0', 0, 0);
for (let m = 1; m < 8; m++) def('BLANK_' + m, 0, m);
// Stack protection ("backup"). To the planner these are blanks of their colour; they are only read when an attempt is cast.
const FOW = def('FOW', T_INST, U), PACTNEG = def('PACTNEG', T_INST, U), FIERCE = def('FIERCE', T_INST, U), SWAT = def('SWAT', T_INST, R),
  DAZE = def('DAZE', T_INST, U), MISDIR = def('MISDIR', T_INST, U), COMMANDEER = def('COMMANDEER', T_INST, U), MISSTEP = def('MISSTEP', T_INST, U),
  CTR_U = def('CTR_U', T_INST, U), BLAST_R = def('BLAST_R', T_INST, R), FON = def('FON', T_INST, U);
// Kinds added for imported lists. They are appended so that the ids of everything above never change.
const NEW0 = KN.length;
const LAND_B = def('LAND_B', T_LAND), LAND_R = def('LAND_R', T_LAND), LAND_C = def('LAND_C', T_LAND), LAND_NIL = def('LAND_NIL', T_LAND),
  LANDG_UB = def('LANDG_UB', T_LAND), LANDG_UR = def('LANDG_UR', T_LAND), LANDG_BR = def('LANDG_BR', T_LAND), // two colours, no basic land types (not fetchable)
  ISLT_UB = def('ISLT_UB', T_LAND), ISLT_UR = def('ISLT_UR', T_LAND),                                         // Islands that enter tapped
  WORKSHOP = def('WORKSHOP', T_LAND), GATES = def('GATES', T_LAND), FLAND_UB = def('FLAND_UB', T_LAND), FLAND_BR = def('FLAND_BR', T_LAND);
const LANDT0 = KN.length; for (let m = 0; m < 8; m++) def('LANDT_' + m, T_LAND);                              // enters tapped, then one mana of colours m
const ROCK0 = KN.length; for (let c = 1; c <= 3; c++) for (let m = 0; m < 8; m++) def('ROCK_' + c + '_' + m, T_ART, 0, [c, 0, 0, 0]); // costs c, taps for one mana of colours m
const SIG_UB = def('SIG_UB', T_ART, 0, [2, 0, 0, 0]), SIG_UR = def('SIG_UR', T_ART, 0, [2, 0, 0, 0]), SIG_BR = def('SIG_BR', T_ART, 0, [2, 0, 0, 0]),
  RELIC = def('RELIC', T_ART, 0, [3, 0, 0, 0]), SAURON = def('SAURON', T_ART, 0, [4, 0, 0, 0]), GILDED = def('GILDED', T_ART, 0, [5, 0, 0, 0]),
  MOONSNARE = def('MOONSNARE', T_ART, U, [0, 1, 0, 0]), KEY = def('KEY', T_ART, 0, [1, 0, 0, 0]), STAR = def('STAR', T_ART, 0, [1, 0, 0, 0]);
// Wheels: blanks to the planner (nothing about the new hand is known); cast by the wheel policy, see bestWheel
const WHEEL = def('WHEEL', T_SORC, R, [2, 0, 0, 1]), WINDFALL = def('WINDFALL', T_SORC, U, [2, 1, 0, 0]), TWISTER = def('TWISTER', T_SORC, U, [2, 1, 0, 0]);
const GLIMMER = def('GLIMMER', T_LAND); // Glimmervoid: any colour, sacrificed at end of turn if we control no artifact
// Cards added for the speed search (src/bin/optimize.rs)
const SEETHING = def('SEETHING', T_INST, R, [2, 0, 0, 1]), REVERSAL = def('REVERSAL', T_INST, U, [1, 1, 0, 0]), STRINGS = def('STRINGS', T_SORC, U, [1, 1, 0, 0]),
  TWIDDLE = def('TWIDDLE', T_INST, U, [0, 1, 0, 0]), GRIMTUT = def('GRIMTUT', T_SORC, B, [1, 0, 2, 0]), INFERNAL = def('INFERNAL', T_SORC, B, [1, 0, 1, 0]),
  PERSONAL = def('PERSONAL', T_SORC, U, [0, 1, 0, 0]), LDVAULT = def('LDVAULT', T_INST, U | B, [0, 1, 1, 0]),
  DEPL_B = def('DEPL_B', T_LAND), DEPL_U = def('DEPL_U', T_LAND),                                  // Peat Bog, Saprazzan Skerry: like Sandstone Needle
  SACL_U = def('SACL_U', T_LAND), SACL_B = def('SACL_B', T_LAND), SACL_R = def('SACL_R', T_LAND), // enters tapped; T: one mana; T, sacrifice: two
  SHADOW = def('SHADOW', T_ENCH, R, [2, 0, 0, 1]),   // Shifting Shadow: the polymorph happens in the next upkeep
  PSTAFF = def('PSTAFF', T_ART, 0, [3, 0, 0, 0]),    // Proteus Staff: {2}{U},{T} at sorcery speed is a polymorph
  W_SO = def('W_SO', 0),                             // tutor wildcard: a sorcery (Personal Tutor)
  SNAP = def('SNAP', T_INST, U, [1, 1, 0, 0]);       // return a creature (Rograkh comes back for free), untap up to two lands
// Card draw. The planner only counts on known cards, so these are blanks to it; they are cast with spare mana, see Game.tryCantrip.
const BRAINSTORM = def('BRAINSTORM', T_INST, U, [0, 1, 0, 0]), PONDER = def('PONDER', T_SORC, U, [0, 1, 0, 0]), PREORDAIN = def('PREORDAIN', T_SORC, U, [0, 1, 0, 0]),
  PROBE = def('PROBE', T_SORC, U, [0, 0, 0, 0], 1), LOOTING = def('LOOTING', T_SORC, R, [0, 0, 0, 1]), DRAW2 = def('DRAW2', T_SORC, B, [1, 0, 1, 0]);
// Reanimation. Griselbrand goes to the graveyard (Entomb or Buried Alive from the library; from the hand a discard to Faithless
// Looting, Careful Study or Lion's Eye Diamond) and one of these spells puts him onto the battlefield. s.gy says he is there.
const ENTOMB = def('ENTOMB', T_INST, B, [0, 0, 1, 0]), BURIED = def('BURIED', T_SORC, B, [2, 0, 1, 0]),
  REANIMATE = def('REANIMATE', T_SORC, B, [0, 0, 1, 0]), ANIMATE = def('ANIMATE', T_ENCH, B, [1, 0, 1, 0]), GORYO = def('GORYO', T_INST, B, [1, 0, 1, 0]),
  EXHUME = def('EXHUME', T_SORC, B, [1, 0, 1, 0]), SHALLOW = def('SHALLOW', T_INST, B, [1, 0, 1, 0]), NECROMANCY = def('NECROMANCY', T_ENCH, B, [2, 0, 1, 0]),
  STUDY = def('STUDY', T_SORC, U, [0, 1, 0, 0]); // Careful Study: Faithless Looting in blue
const CANTRIPS = [PROBE, BRAINSTORM, PONDER, PREORDAIN, DRAW2, LOOTING, STUDY];
// NEED_GY: the spell needs Griselbrand in the graveyard. 1: it targets him there when it is cast. 2: it takes no target on the
// stack (Exhume, Shallow Grave, Necromancy's trigger), so Lion's Eye Diamond can discard him in response.
const REANIMATORS = [REANIMATE, ANIMATE, GORYO, EXHUME, SHALLOW, NECROMANCY];
// Defense Grid: a two-mana artifact like VART2 that also protects the attempt while it is on the battlefield
const GRID = def('GRID', T_ART, 0, [2, 0, 0, 0]);
// Spire of Industry: colourless, or any colour while we control an artifact. Thran Quarry: any colour, sacrificed at end of turn if we control no creature.
const SPIRE = def('SPIRE', T_LAND), QUARRY = def('QUARRY', T_LAND);
// Basalt Monolith: 3 to cast, {T}: CCC, does not untap by itself (its {3}: untap gains nothing on its own and is left out)
const BASALT = def('BASALT', T_ART, 0, [3, 0, 0, 0]);
// An Offer You Can't Refuse: a one-mana blue counter that can also counter one of our own free spells, for two Treasures.
// Deadly Rollick: free with a commander in play; to the planner it is only something for the Offer to counter.
const OFFER = def('OFFER', T_INST, U, undefined, 1), ROLLICK = def('ROLLICK', T_INST, B, undefined, 4);
// Vexing Bauble: while it is in play, spells cast for no mana are countered, ours as well. It protects the attempt when a
// mana is left to sacrifice it afterwards. Conqueror's Flail: 2 to cast, equip 2; on a creature of ours, opponents cannot cast spells in our turn.
const BAUBLE = def('BAUBLE', T_ART, 0, [1, 0, 0, 0]), FLAIL = def('FLAIL', T_ART, 0, [2, 0, 0, 0]);
// Disrupting Shoal: free by exiling another blue card. It only counters a spell of that card's mana value; like Mental
// Misstep it is counted as protection all the same.
const SHOAL = def('SHOAL', T_INST, U, undefined, 2);
// Mystic Remora and Rhystic Study: blanks, unless the what-if settings remoraDraws / rhysticDraws say how many cards
// the opponents give us in a turn cycle. They are then cast with mana that would go unused, like the cantrips.
const REMORA = def('REMORA', T_ENCH, U, [0, 1, 0, 0]), RHYSTIC = def('RHYSTIC', T_ENCH, U, [2, 1, 0, 0]);
// Mishra's Bauble, Urza's Bauble: a free artifact (metalcraft, something to bargain away, a spell for the Offer to counter);
// unless it is being kept for one of those, it is cracked and draws a card by our next turn
const ART0 = def('ART0', T_ART);
// Lands that make the attempt uncounterable (P_UNC below). Neither is tapped automatically: see expand.
// Boseiju, Who Shelters All: enters tapped; {T}, 2 life: {C}, and an instant or sorcery paid with it cannot be countered.
// Mistrise Village: {U}; enters tapped unless we control a Mountain; {U},{T}: the next spell we cast this turn cannot be countered.
// Holdout Settlement, Survivors' Encampment: {C}, or any colour by tapping an untapped creature of ours (as Springleaf Drum does).
const BOSEIJU = def('BOSEIJU', T_LAND), VILLAGE = def('VILLAGE', T_LAND), ENCAMP = def('ENCAMP', T_LAND);
// Overmaster ({R} sorcery): the next instant or sorcery we cast this turn cannot be countered, so an opponent has to spend a
// counterspell on Overmaster itself. Counted as a red blast (one of theirs for one red mana of ours), for an attempt that
// is an instant or sorcery only (see spell_only in src/sim/mod.rs). The card it draws is not modelled.
const OVERMASTER = def('OVERMASTER', T_SORC, R);
// The natural Underworld Breach win (no Griselbrand; see breach_win in src/sim/expand.rs): Underworld Breach, Brain Freeze,
// and the two finishers that cast an opposing Thassa's Oracle once the loop has milled the library (Mnemonic Betrayal,
// Praetor's Grasp; never cast by the simulator). With --breachWin false the deck loader turns all four back into the
// blanks of their colour they were before (Deck::for_cfg in src/sim/deck.rs).
const BREACH = def('BREACH', T_ENCH, R, [1, 0, 0, 1]), BFREEZE = def('BFREEZE', T_INST, U, [1, 1, 0, 0]),
  BETRAYAL = def('BETRAYAL', T_SORC, U | B, [1, 1, 1, 0]), GRASP = def('GRASP', T_SORC, B, [1, 0, 2, 0]);
// Tutor wildcard: the card Demonic Consultation names under --consultSafe (Necropotence or a piece of the Breach line only)
const W_CS = def('W_CS', 0);
// research/30_engine_fixes: Redirect Lightning (it changes the target of a spell or an ability: Otawara's channel, Orcish
// Bowmasters' trigger) and Scheming Symmetry (Imperial Seal that gives an opponent a tutor too) as kinds of their own. To the
// engine they are a red blast and Imperial Seal; with --splitKinds false (the default) the deck loader turns them back into
// those kinds (Deck::for_cfg), so the games are the ones of before.
const REDIRL = def('REDIRL', T_INST, R, [0, 0, 0, 1]), SYMM = def('SYMM', T_SORC, B, [0, 0, 1, 0]);
// research/32_chain_of_vapor: Chain of Vapor ({U} instant): return target nonland permanent to its owner's hand; its controller may
// sacrifice a land to copy it. Played on our own tapped mana rocks (Mana Vault, Grim Monolith, Sol Ring, the moxen), which are
// recast untapped: see CHAIN in src/sim/expand.rs. As interaction (bouncing an opposing permanent) it is not modelled.
const CHAIN = def('CHAIN', T_INST, U, [0, 1, 0, 0]);
const NK = KN.length;
const NEED_GY = new Uint8Array(NK); for (const k of REANIMATORS) NEED_GY[k] = 1; NEED_GY[EXHUME] = NEED_GY[SHALLOW] = NEED_GY[NECROMANCY] = 2;
const IS_WHEEL = new Uint8Array(NK); IS_WHEEL[WHEEL] = IS_WHEEL[WINDFALL] = IS_WHEEL[TWISTER] = 1;

const NAME2KEY = {
  'Ancient Tomb': 'TOMB', 'City of Traitors': 'CITY', 'Gemstone Caverns': 'CAVERNS', 'Phyrexian Tower': 'TOWER', 'Crystal Vein': 'VEIN',
  'Sandstone Needle': 'NEEDLE', 'Otawara, Soaring City': 'LAND_U',
  // "any colour" lands. Starting Town is untapped T1-T3.
  'Command Tower': 'RAINBOW', 'City of Brass': 'RAINBOW', 'Mana Confluence': 'RAINBOW', 'Forbidden Orchard': 'RAINBOW', 'Starting Town': 'RAINBOW',
  // Exotic Orchard / Fellwar Stone copy the colours of opponents' lands; assumed to always make any of U/B/R.
  'Exotic Orchard': 'ORCHARD',
  'Badlands': 'DUAL_BR', 'Blood Crypt': 'DUAL_BR', 'Underground Sea': 'DUAL_UB', 'Watery Grave': 'DUAL_UB', 'Volcanic Island': 'DUAL_UR', 'Steam Vents': 'DUAL_UR',
  'Bloodstained Mire': 'FETCH_ALL', 'Polluted Delta': 'FETCH_ALL', 'Scalding Tarn': 'FETCH_ALL', 'Arid Mesa': 'FETCH_BRUR', 'Wooded Foothills': 'FETCH_BRUR',
  'Flooded Strand': 'FETCH_UBUR', 'Misty Rainforest': 'FETCH_UBUR', 'Marsh Flats': 'FETCH_BRUB', 'Verdant Catacombs': 'FETCH_BRUB',
  'Chrome Mox': 'CHROME', 'Mox Diamond': 'DIAMOND', 'Mox Opal': 'OPAL', 'Mox Amber': 'AMBER', 'Lotus Petal': 'PETAL', "Lion's Eye Diamond": 'LED',
  'Sol Ring': 'SOLRING', 'Mana Vault': 'VAULT', 'Grim Monolith': 'MONOLITH', 'Basalt Monolith': 'BASALT', 'Arcane Signet': 'SIGNET', 'Fellwar Stone': 'FELLWAR', 'Springleaf Drum': 'DRUM',
  'Paradise Mantle': 'MANTLE', 'Jeweled Amulet': 'AMULET', 'Serum Powder': 'POWDER', 'Wishclaw Talisman': 'WISHCLAW',
  'Defense Grid': 'GRID', 'Grinding Station': 'VART2', 'Vexing Bauble': 'BAUBLE', "Conqueror's Flail": 'FLAIL',
  'Dark Ritual': 'DARKRIT', 'Cabal Ritual': 'CABAL', 'Culling the Weak': 'CULLING', 'Rite of Flame': 'RITE', 'Infernal Plunge': 'PLUNGE', 'Rain of Filth': 'RAIN',
  'Simian Spirit Guide': 'SSG', "Jeska's Will": 'JESKA', 'Desperate Ritual': 'RIT3R', 'Pyretic Ritual': 'RIT3R', 'Strike It Rich': 'STRIKE', 'Flare of Duplication': 'FLARE',
  'Vampiric Tutor': 'VAMP', 'Mystical Tutor': 'MYSTICAL', 'Imperial Seal': 'SEAL', 'Scheming Symmetry': 'SYMM', 'Demonic Tutor': 'DT', 'Diabolic Intent': 'INTENT',
  'Tainted Pact': 'PACT', 'Demonic Consultation': 'CONSULT', 'Gamble': 'GAMBLE', 'Beseech the Mirror': 'BESEECH',
  'Necropotence': 'NECRO', 'Ad Nauseam': 'ADN', 'Polymorph': 'POLY', 'Transmogrify': 'TRANSMOG', 'Reality Scramble': 'SCRAMBLE', 'Chaos Mutation': 'CHAOS',
  'Divergent Transformations': 'DIVERGENT', 'Lukka, Coppercoat Outcast': 'LUKKA',
  'Curse of Opulence': 'CURSE', 'Guild Artisan': 'ARTISAN', 'Ragavan, Nimble Pilferer': 'RAGAVAN', 'Birgi, God of Storytelling': 'BIRGI',
  'Geist of Saint Thalia': 'GEIST', 'Griselbrand': 'GRISEL', "Thassa's Oracle": 'ORACLE',
  'Force of Will': 'FOW', 'Pact of Negation': 'PACTNEG', 'Fierce Guardianship': 'FIERCE', 'Deflecting Swat': 'SWAT', 'Daze': 'DAZE',
  'Misdirection': 'MISDIR', 'Commandeer': 'COMMANDEER', 'Mental Misstep': 'MISSTEP',
  'Flusterstorm': 'CTR_U', 'Swan Song': 'CTR_U', "An Offer You Can't Refuse": 'OFFER', 'Disrupting Shoal': 'SHOAL', "Mishra's Bauble": 'ART0', "Urza's Bauble": 'ART0', 'Mystic Remora': 'REMORA', 'Rhystic Study': 'RHYSTIC', 'Mystical Dispute': 'CTR_U', 'Ricochet Trap': 'BLAST_R', 'Deadly Rollick': 'ROLLICK', 'Pyroblast': 'BLAST_R', 'Red Elemental Blast': 'BLAST_R',
  'Force of Negation': 'FON',
  // ---- cards from imported tournament lists
  'Necrodominance': 'NECRO', // counted as Necropotence
  'Dispel': 'CTR_U', 'Spell Pierce': 'CTR_U', 'Miscast': 'CTR_U', 'Redirect Lightning': 'REDIRL',
  'Urborg, Tomb of Yawgmoth': 'LAND_B', "Urza's Saga": 'LAND_C', 'Emergence Zone': 'LAND_C',
  'Glimmervoid': 'GLIMMER', 'Spire of Industry': 'SPIRE', 'Thran Quarry': 'QUARRY', 'Gemstone Mine': 'RAINBOW', 'Tarnished Citadel': 'RAINBOW',
  'Undercity Sewers': 'ISLT_UB', 'Thundering Falls': 'ISLT_UR', "Mishra's Workshop": 'WORKSHOP', 'Talon Gates of Madara': 'GATES',
  'Darkwater Catacombs': 'FLAND_UB', 'Shadowblood Ridge': 'FLAND_BR',
  // research/21_exploration (Scryfall data in data/cards.json): Blazemire Verge {B}, or {R} with a Swamp or Mountain (taken as
  // always: our duals and fetched duals are Swamps or Mountains); Blightstep Pathway is a modal double-faced land, {B} or {R}
  // chosen when played (taken as either, an optimism on the turn after it is played); Raucous Theater enters tapped (surveil
  // not modelled)
  'Blazemire Verge': 'LANDG_BR', 'Blightstep Pathway': 'LANDG_BR', 'Raucous Theater': 'LANDT_6',
  'Talisman of Dominance': 'ROCK_2_3', 'Talisman of Indulgence': 'ROCK_2_6', 'Talisman of Creativity': 'ROCK_2_5',
  'Dimir Signet': 'SIG_UB', 'Izzet Signet': 'SIG_UR', 'Rakdos Signet': 'SIG_BR',
  'Relic of Legends': 'RELIC', 'Relic of Sauron': 'SAURON', 'Gilded Lotus': 'GILDED', 'Moonsnare Prototype': 'MOONSNARE',
  'Manifold Key': 'KEY', 'Voltaic Key': 'KEY', 'Chromatic Star': 'STAR', 'Chromatic Sphere': 'STAR',
  'Wheel of Fortune': 'WHEEL', 'Windfall': 'WINDFALL', 'Timetwister': 'TWISTER',
  // ---- cards added for the speed search
  'Seething Song': 'SEETHING', 'Dramatic Reversal': 'REVERSAL', 'Hidden Strings': 'STRINGS', 'Twiddle': 'TWIDDLE', "Dream's Grip": 'TWIDDLE',
  'Grim Tutor': 'GRIMTUT', 'Infernal Tutor': 'INFERNAL', 'Personal Tutor': 'PERSONAL', "Lim-Dûl's Vault": 'LDVAULT',
  'Peat Bog': 'DEPL_B', 'Saprazzan Skerry': 'DEPL_U', 'Svyelunite Temple': 'SACL_U', 'Ebon Stronghold': 'SACL_B', 'Dwarven Ruins': 'SACL_R',
  'Shifting Shadow': 'SHADOW', 'Proteus Staff': 'PSTAFF', 'Snap': 'SNAP',
  'Entomb': 'ENTOMB', 'Buried Alive': 'BURIED', 'Reanimate': 'REANIMATE', 'Animate Dead': 'ANIMATE', 'Dance of the Dead': 'ANIMATE',
  "Goryo's Vengeance": 'GORYO', 'Exhume': 'EXHUME', 'Shallow Grave': 'SHALLOW', 'Necromancy': 'NECROMANCY', 'Careful Study': 'STUDY',
  'Brainstorm': 'BRAINSTORM', 'Ponder': 'PONDER', 'Preordain': 'PREORDAIN', 'Gitaxian Probe': 'PROBE', 'Faithless Looting': 'LOOTING', "Night's Whisper": 'DRAW2',
  'Boseiju, Who Shelters All': 'BOSEIJU', 'Mistrise Village': 'VILLAGE', 'Holdout Settlement': 'ENCAMP', "Survivors' Encampment": 'ENCAMP', 'Overmaster': 'OVERMASTER',
  // ---- the natural Breach win (blanks of their colour again with --breachWin false)
  'Underworld Breach': 'BREACH', 'Brain Freeze': 'BFREEZE', 'Mnemonic Betrayal': 'BETRAYAL', "Praetor's Grasp": 'GRASP',
  // ---- research/32_chain_of_vapor
  'Chain of Vapor': 'CHAIN',
};
const FETCH_TARGETS = { [FETCH_ALL]: [DUAL_UB, DUAL_BR, DUAL_UR], [FETCH_BRUR]: [DUAL_BR, DUAL_UR], [FETCH_UBUR]: [DUAL_UB, DUAL_UR], [FETCH_BRUB]: [DUAL_UB, DUAL_BR] };
// Sandstone Needle first: it enters tapped, so it should come down on the turn its mana is not needed
const LAND_ORDER = [NEEDLE, DEPL_B, DEPL_U, BOSEIJU, TOMB, RAINBOW, ENCAMP, GLIMMER, QUARRY, SPIRE, ORCHARD, DUAL_UB, DUAL_BR, DUAL_UR, FETCH_ALL, FETCH_BRUB, FETCH_UBUR, FETCH_BRUR, LAND_U, VILLAGE, CAVERNS, TOWER, VEIN, CITY, SACL_B, SACL_U, SACL_R,
  WORKSHOP, LANDG_UB, LANDG_BR, LANDG_UR, LAND_B, LAND_R, GATES, FLAND_UB, FLAND_BR, LAND_C, ISLT_UB, ISLT_UR,
  LANDT0 + 7, LANDT0 + 3, LANDT0 + 6, LANDT0 + 5, LANDT0 + 2, LANDT0 + 1, LANDT0 + 4, LANDT0, LAND_NIL];
const LAND_RANK = new Int8Array(NK).fill(99); LAND_ORDER.forEach((k, i) => { LAND_RANK[k] = i; });
const FORCED_FREE = new Uint8Array(NK); for (const k of [PETAL, LED, OPAL, AMBER, AMULET, MANTLE, ART0]) FORCED_FREE[k] = 1;
const IS_TUTOR = new Uint8Array(NK); for (const k of [VAMP, MYSTICAL, SEAL, SYMM, DT, INTENT, PACT, CONSULT, GAMBLE, BESEECH, WISHCLAW, W_ANY, W_IS, GRIMTUT, INFERNAL, PERSONAL, LDVAULT, W_SO, W_CS]) IS_TUTOR[k] = 1;
const WANY_ORDER = [BESEECH, DARKRIT, CULLING, CABAL, PETAL, LED, VAULT, SOLRING, CHROME, DIAMOND, OPAL, AMBER, JESKA, SEETHING, RITE, RIT3R, PLUNGE, SSG, RAIN,
  MONOLITH, SIGNET, FELLWAR, DRUM, MANTLE, AMULET, STRIKE, REVERSAL, STRINGS, TWIDDLE, SNAP, TOMB, CITY, RAINBOW, TOWER, VEIN, NEEDLE, CURSE, ARTISAN, ENTOMB, BURIED, CHAIN];
const WIS_ORDER = [CONSULT, DT, GRIMTUT, PACT, INTENT, GAMBLE, BESEECH, INFERNAL, DARKRIT, CULLING, CABAL, JESKA, SEETHING, RITE, RIT3R, PLUNGE, RAIN, STRIKE, REVERSAL, STRINGS, TWIDDLE, SNAP, ENTOMB, BURIED, CHAIN]; // CHAIN last: a tutor takes it only when nothing else makes the line
const KEEP_PRI = new Int16Array(NK).fill(10);
for (const k of [VAMP, MYSTICAL, SEAL, SYMM, DT, INTENT, PACT, CONSULT, GAMBLE, BESEECH, WISHCLAW, GRIMTUT, INFERNAL, PERSONAL, LDVAULT]) KEEP_PRI[k] = 80;
for (const k of [DARKRIT, CULLING, PETAL, LED, VAULT, SOLRING, CHROME, DIAMOND, TOMB, JESKA]) KEEP_PRI[k] = 72;
for (const k of [OPAL, AMBER, CABAL, RITE, RIT3R, PLUNGE, SSG, MONOLITH, SIGNET, FELLWAR, DRUM, MANTLE, AMULET, RAIN, STRIKE, CURSE, ARTISAN]) KEEP_PRI[k] = 58;
for (const k of LAND_ORDER) KEEP_PRI[k] = 64;
for (const k of [RAGAVAN, BIRGI, GEIST, FLARE]) KEEP_PRI[k] = 30;
for (const k of [POLY, TRANSMOG, SCRAMBLE, CHAOS, DIVERGENT, LUKKA, ADN]) KEEP_PRI[k] = 95;
KEEP_PRI[SEETHING] = 58; KEEP_PRI[REVERSAL] = KEEP_PRI[STRINGS] = KEEP_PRI[TWIDDLE] = KEEP_PRI[CHAIN] = 40; KEEP_PRI[SHADOW] = 95; KEEP_PRI[PSTAFF] = 60; KEEP_PRI[SNAP] = 40;
for (const k of CANTRIPS) KEEP_PRI[k] = 35;
for (const k of REANIMATORS) KEEP_PRI[k] = 95;
KEEP_PRI[ENTOMB] = KEEP_PRI[BURIED] = 80;
KEEP_PRI[NECRO] = 100; KEEP_PRI[GRISEL] = 0; KEEP_PRI[POWDER] = 5; KEEP_PRI[ORACLE] = 75;
KEEP_PRI[BREACH] = 60; KEEP_PRI[BFREEZE] = 50; // the finishers stay at 10, as the blanks they were
// Tables for the added kinds. AUTO_MASK: mana that is simply there once the permanent is untapped (colours it can be), AUTO_N: how many.
const AUTO_MASK = new Int8Array(NK).fill(-1), AUTO_N = new Uint8Array(NK).fill(1), ENTERS_TAPPED = new Uint8Array(NK), IS_ISLAND = new Uint8Array(NK), IS_ROCK = new Uint8Array(NK);
AUTO_MASK[LAND_B] = 2; AUTO_MASK[LAND_R] = 4; AUTO_MASK[LAND_C] = 0; AUTO_MASK[LANDG_UB] = 3; AUTO_MASK[LANDG_UR] = 5; AUTO_MASK[LANDG_BR] = 6;
AUTO_MASK[ISLT_UB] = 3; AUTO_MASK[ISLT_UR] = 5; ENTERS_TAPPED[ISLT_UB] = ENTERS_TAPPED[ISLT_UR] = 1;
for (let m = 0; m < 8; m++) { AUTO_MASK[LANDT0 + m] = m; ENTERS_TAPPED[LANDT0 + m] = 1; KEEP_PRI[LANDT0 + m] = 50; }
for (let c = 1; c <= 3; c++) for (let m = 0; m < 8; m++) { const k = ROCK0 + (c - 1) * 8 + m; AUTO_MASK[k] = m; IS_ROCK[k] = 1; KEEP_PRI[k] = c === 1 ? 66 : c === 2 ? 58 : 40; }
AUTO_MASK[GLIMMER] = 7; AUTO_MASK[QUARRY] = 7; AUTO_MASK[RELIC] = 7; AUTO_MASK[SAURON] = 7; AUTO_N[SAURON] = 2;
for (const k of [SIG_UB, SIG_UR, SIG_BR, RELIC, SAURON, GILDED, MOONSNARE, KEY, STAR]) IS_ROCK[k] = 1;
for (const k of [DUAL_UB, DUAL_UR, ISLT_UB, ISLT_UR]) IS_ISLAND[k] = 1;
// depletion lands (two counters, two mana a tap) and the lands that can be sacrificed for two: the colour of their mana as a pool index
const DEPL_COL = new Int8Array(NK); DEPL_COL[NEEDLE] = 4; DEPL_COL[DEPL_B] = 2; DEPL_COL[DEPL_U] = 1;
const SACL_COL = new Int8Array(NK); SACL_COL[SACL_U] = 1; SACL_COL[SACL_B] = 2; SACL_COL[SACL_R] = 4;
ENTERS_TAPPED[SACL_U] = ENTERS_TAPPED[SACL_B] = ENTERS_TAPPED[SACL_R] = ENTERS_TAPPED[BOSEIJU] = 1; IS_ROCK[PSTAFF] = 1; IS_ROCK[BASALT] = 1; KEEP_PRI[BASALT] = 40;
for (const k of [SIG_UB, SIG_UR, SIG_BR, MOONSNARE]) KEEP_PRI[k] = 55;
KEEP_PRI[RELIC] = 45; KEEP_PRI[KEY] = 30; KEEP_PRI[STAR] = 20; KEEP_PRI[SAURON] = 20; KEEP_PRI[GILDED] = 10; KEEP_PRI[LAND_NIL] = 5;
// {1},T: add one mana of each of two colours (Dimir Signet, Darkwater Catacombs, ...)
const FILTER_OUT = { [FLAND_UB]: [1, 2], [FLAND_BR]: [2, 4], [SIG_UB]: [1, 2], [SIG_UR]: [1, 4], [SIG_BR]: [2, 4] };

// ---------------------------------------------------------------- backup (protection for the attempt)
// "Free" backup costs no mana once the attempt is on the stack:
//   Force of Will / Misdirection / Disrupting Shoal + another blue card, Commandeer + two, Pact of Negation,
//   Fierce Guardianship / Deflecting Swat with a commander in play, Daze with an Island in play,
//   Mental Misstep (Phyrexian mana: 2 life; it only hits one-mana spells).
// "Any" backup adds the one-mana counters when the mana is left over:
//   Flusterstorm / Swan Song / An Offer You Can't Refuse (U), Pyroblast / Red Elemental Blast (R), hard-cast Force of Negation (1UU).
const P_FOW = 1, P_PACT = 2, P_FIERCE = 4, P_SWAT = 8, P_DAZE = 16, P_MISDIR = 32, P_CMDR = 64, P_MISSTEP = 128, P_CTRU = 256, P_BLAST = 512, P_FON = 1024, P_GRID = 2048, P_BAUBLE = 4096, P_FLAIL = 8192, P_SHOAL = 16384, P_UNC = 32768;
// Defense Grid counts only from the battlefield (it has to be cast before the attempt); it then needs no mana, like the free ones.
// Vexing Bauble and Conqueror's Flail: the same, see their kinds
const PROT_FREE = P_FOW | P_PACT | P_FIERCE | P_SWAT | P_DAZE | P_MISDIR | P_CMDR | P_MISSTEP | P_GRID | P_BAUBLE | P_FLAIL | P_SHOAL | P_UNC;
const PROT_NAMES = ['Force of Will', 'Pact of Negation', 'Fierce Guardianship', 'Deflecting Swat', 'Daze', 'Misdirection', 'Commandeer', 'Mental Misstep',
  '1-mana blue counter', 'Pyroblast/REB', 'Force of Negation (hard cast)', 'Defense Grid (in play)', 'Vexing Bauble (in play, a mana spare)', "Conqueror's Flail (equipped)", 'Disrupting Shoal', 'cannot be countered (Boseiju / Mistrise Village)'];
const PB = new Uint16Array(NK), KEEP_BONUS = new Int16Array(NK), CANON = new Int16Array(NK);
[[FOW, P_FOW, 60], [PACTNEG, P_PACT, 60], [FIERCE, P_FIERCE, 60], [SWAT, P_SWAT, 60], [DAZE, P_DAZE, 50], [MISDIR, P_MISDIR, 50], [COMMANDEER, P_CMDR, 25],
  [MISSTEP, P_MISSTEP, 45], [CTR_U, P_CTRU, 30], [OFFER, P_CTRU, 30], [BLAST_R, P_BLAST, 30], [REDIRL, P_BLAST, 30], [OVERMASTER, P_BLAST, 30], [FON, P_FON, 15], [GRID, P_GRID, 20], [BAUBLE, P_BAUBLE, 20], [FLAIL, P_FLAIL, 20], [SHOAL, P_SHOAL, 45]].forEach(([k, bit, bonus]) => { PB[k] = bit; KEEP_BONUS[k] = bonus; });
for (let k = 0; k < NK; k++) CANON[k] = PB[k] ? BLANK0 + KM[k] : k; // what the card is to the planner
CANON[GRID] = CANON[FLAIL] = VART2; CANON[BAUBLE] = BAUBLE;
// P_UNC: the attempt cannot be countered. Only from the battlefield, and only when the attempt is paid for that way (see the win checks in expand).
PB[BOSEIJU] = PB[VILLAGE] = P_UNC; CANON[BOSEIJU] = BOSEIJU; CANON[VILLAGE] = VILLAGE; // when a hand is judged for keeping, Defense Grid is still an artifact that can be cast

// ---------------------------------------------------------------- how game logs name a kind that several cards share
const GENERIC_NAME = { W_ANY: 'the tutored card', W_IS: 'the tutored instant or sorcery', W_SO: 'the tutored sorcery', W_CS: 'the card Demonic Consultation named', DEPL_B: 'Peat Bog', DEPL_U: 'Saprazzan Skerry', ROG: 'Rograkh', SILAS: 'Silas Renn', TREASURE: 'a Treasure',
  RAINBOW: 'a five-colour land', FETCH_ALL: 'a fetch land', FETCH_BRUR: 'a fetch land', FETCH_UBUR: 'a fetch land', FETCH_BRUB: 'a fetch land',
  BLANK_ART: 'an artifact that is not simulated', ART0: "Mishra's Bauble or Urza's Bauble", GLIMMER: 'Glimmervoid', SPIRE: 'Spire of Industry', QUARRY: 'Thran Quarry', CTR_U: 'a one-mana blue counter', BLAST_R: 'a red blast', REDIRL: 'Redirect Lightning', SYMM: 'Scheming Symmetry' };
const COLOUR_WORD = ['colourless', 'blue', 'black', 'blue-black', 'red', 'blue-red', 'black-red', 'three-colour'];

module.exports = { KN, KT, KM, KC, KV, KID, NK, NAME2KEY, LAND_ORDER, LAND_RANK, FORCED_FREE, IS_TUTOR, WANY_ORDER, WIS_ORDER, KEEP_PRI, AUTO_MASK, AUTO_N,
  ENTERS_TAPPED, IS_ISLAND, IS_ROCK, DEPL_COL, SACL_COL, FILTER_OUT, PB, KEEP_BONUS, CANON, FETCH_TARGETS, NEW0, LANDT0, ROCK0, BLANK0, CANTRIPS, IS_WHEEL,
  GENERIC_NAME, COLOUR_WORD, PROT_NAMES, NEED_GY, REANIMATORS };

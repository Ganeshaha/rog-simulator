# Candidate cards (Rograkh / Grixis turbo lists vs our list)

Source: 228 Rograkh decklists from EDHTop16 (see lists/, each file has its URL). Groups (48 = the 48 best-placed lists EDHTop16 shows for the pairing):
- **Silas** = Rograkh + Silas Renn (48 lists, U/B/R, Necropotence + Underworld Breach + LED + Thassa's Oracle: no polymorph at all)
- **Tevesh** = Rograkh + Tevesh Szat (48 lists, B/R, **polymorph build**: Transmogrify 43, Reality Scramble 43, Divergent Transformations 42, Lukka 43, LED 48; polymorph targets are Sire of Insanity / Valgavoth, not Griselbrand)
- **Tymna** = Rograkh + Tymna (48, Mardu: white cards ignored below), **Ishai** = Rograkh + Ishai (48, Jeskai: blue/red parts only), **Reyhan** = Rograkh + Reyhan (36, reanimator/Breach).
- Rograkh + Thrasios (48 lists, green creature deck) was fetched but ignored here; Dargo/Ardenn/Jeska pages had 6/3/1 lists (saved, not counted).

Rules applied: creatures dropped (except Griselbrand: nobody plays it), cards outside U/B/R dropped, cards we already play dropped. Columns are number of lists that play the card.

| Rank | Card | Type | MV | Silas /48 | Tevesh /48 | Tymna /48 | Ishai /48 | Reyhan /36 | Total /228 | In earlier optimizer pool (research/01-02) | What it does for a deck like ours |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | Flare of Duplication | Instant | 3 | 48 | 43 | 45 | 48 | 35 | 219 | yes | Tested: negative -0.25 to -1.0 in research/16. 219/228 use it because the field lists it as free protection. |
| 2 | Arcane Signet | Artifact | 2 | 48 | 45 | 40 | 48 | 30 | 211 | yes | Mana rock; 48/48 Silas and Ishai. Research/06 and 18 say it is below the cut. |
| 3 | Infernal Plunge | Sorcery | 1 | 41 | 47 | 42 | 31 | 19 | 180 | yes | Sacrifice Rograkh (or any creature) for RRR (net +2 after its cost) ; Rograkh is the guaranteed creature. 47/48 in Rog+Tevesh poly decks, 41/48 Rog+Silas. Research/16 code mentions the Culling/Plunge exclusivity, so the engine may already model it; check. |
| 4 | Vexing Bauble | Artifact | 1 | 44 | 46 | 22 | 0 | 10 | 122 | NO | Free colourless artifact that counters one spell per turn; 44/48 Silas. We removed it for Gamble (research/15). |
| 5 | Grinding Station | Artifact | 2 | 40 | 17 | 42 | 2 | 12 | 113 | NO | Mana-neutral artifact engine; 40/48 Silas, 42/48 Tymna. Needs creature sacrifice and artifacts to loop; the field uses it as a tutor-less win. Not for a no-creature deck. |
| 6 | Yawgmoth's Will | Sorcery | 3 | 38 | 42 | 4 | 0 | 3 | 87 | NO | Replays rituals/LED/Petal from graveyard; 38/48 Silas, 42/48 Tevesh. Research/14 says it belongs to the turn after the attempt (not modelled) so only a post-attempt win-rate effect. |
| 7 | Wheel of Fortune | Sorcery | 3 | 38 | 9 | 42 | 7 | 13 | 109 | NO | Restocks after LED/Breach emptied the hand; 38/48 Silas, 42/48 Tymna. Not modelled in the plan (post-attempt). |
| 8 | Ad Nauseam | Instant | 5 | 47 | 4 | 35 | 0 | 12 | 98 | NO | Burst draw once mana is up; 47/48 Silas lists. Breach deck already has Necropotence; competes with it for the draw-engine slot. |
| 9 | Deadly Rollick | Instant | 4 | 10 | 45 | 23 | 0 | 12 | 90 | yes | Free removal when we control a commander; 45/48 Tevesh decks. Rarely relevant (kills their creature). |
| 10 | Mystic Remora | Enchantment | 1 | 48 | 0 | 0 | 48 | 0 | 96 | yes | Card advantage on opponent's spells; 48/48 Silas, Ishai. Not part of our one-turn plan. |
| 11 | Rhystic Study | Enchantment | 3 | 48 | 0 | 0 | 48 | 0 | 96 | yes | Same. |
| 12 | Chain of Vapor | Instant | 1 | 48 | 0 | 0 | 47 | 0 | 95 | yes | 1-mana instant bounce of any nonland permanent (can copy by sacrificing lands). 48/48 Silas, 47/48 Ishai: the field uses it as the cheap answer to a Staff, Breach or Rograkh. For us it is only a defensive card; low value, but it is the reason Blue Farm has an artifact answer in every list. |
| 13 | Otawara, Soaring City | Legendary Land | 0 | 46 | 0 | 0 | 48 | 0 | 94 | yes | Legendary land that taps for U (not an Island, so no fetch) with channel {3}{U}, discard: bounce an artifact, creature, enchantment or planeswalker, costing {1} less per legendary creature (Rograkh: {2}{U}). 46/48 Silas, 48/48 Ishai. Only a one-colour land, but with an ability; use it as a U source that can also bounce a blocker/Staff-answer permanent. Already in research/01-02 pools. |
| 14 | Mindbreak Trap | Instant — Trap | 4 | 42 | 0 | 0 | 48 | 0 | 90 | yes | Free counter vs 3rd spell in a turn; 42/48 Silas. Hits only on the opponent's turn once they cast 3 spells, so rarely live as protection. |
| 15 | The One Ring | Legendary Artifact | 4 | 9 | 43 | 13 | 0 | 1 | 66 | NO | Tevesh decks 43/48 + 9/48 Silas. Colourless protection/draw; 4 mana: only in turn-3 plans. |
| 16 | Urza's Saga | Enchantment Land — Urza's Saga | 0 | 5 | 45 | 14 | 0 | 0 | 64 | yes | Land that makes constructs; Tevesh 45/48. Artifact land. |
| 17 | Tezzeret, Cruel Captain | Legendary Planeswalker — Tezzeret | 3 | 7 | 43 | 7 | 4 | 1 | 62 | NO | Planeswalker, Tevesh 43/48: artifact value. No. |
| 18 | Mount Doom | Legendary Land | 0 | 0 | 46 | 7 | 0 | 2 | 55 | NO | Legendary land that makes a Wrath (destroy each creature that is not legendary) after chapters; Tevesh stax plan, Rograkh is legendary. Not for us. |
| 19 | Snapback | Instant | 2 | 25 | 0 | 0 | 44 | 0 | 69 | NO | Free bounce spell (exile a blue card). 25/48 Silas. Could re-buy Rograkh for a second polymorph; engine already has an interaction in scenarios.py. |
| 20 | Force of Negation | Instant | 3 | 22 | 0 | 0 | 48 | 0 | 70 | yes | Free counter vs noncreature; Silas 22/48, Ishai 48/48, and 46/48 Blue Farm lists. Only protects on opponent turns: it is another free protection spell that competes with Swan Song/Misstep. Owner-tested? Not found in research/ notes. |
| 21 | Commandeer | Instant | 7 | 21 | 0 | 0 | 48 | 0 | 69 | yes | Free (exile two blue cards) steal-a-spell counter for noncreature spells; Silas 21/48, Ishai 48/48. Blue Farm plays it in 16/48 lists. We play no stand-alone version. Needs blue cards to pitch. |
| 22 | Shatterskull Smashing // Shatterskull, the Hammer Pass | Sorcery | 2 | 0 | 33 | 0 | 0 | 22 | 55 | NO | Red MDFC land/spell; 33/48 Tevesh, 22/48 Reyhan. Counts as a land that can be a spell; red mono tapped land otherwise. |
| 23 | Fellwar Stone | Artifact | 2 | 16 | 8 | 17 | 4 | 19 | 64 | yes | Rock; 16/48 Silas. Tested class below the cut. |
| 24 | Last Chance | Sorcery | 2 | 32 | 3 | 10 | 0 | 6 | 51 | NO | Extra turn for 2 mana; 32/48 Silas. A Final Fortune alternative; post-attempt only. |
| 25 | Blood Moon | Enchantment | 3 | 0 | 43 | 0 | 0 | 0 | 43 | NO | Tevesh stax piece. Not for us. |
| 26 | Karn, the Great Creator | Legendary Planeswalker — Karn | 4 | 0 | 43 | 0 | 0 | 0 | 43 | NO | Tevesh artifact/stax planeswalker. Not for us. |
| 27 | Toxic Deluge | Sorcery | 3 | 0 | 43 | 0 | 0 | 0 | 43 | NO | Tevesh sweeper. Not for us. |
| 28 | Demonic Counsel | Sorcery | 2 | 32 | 3 | 9 | 0 | 7 | 51 | NO | Tutor for a Demon card (Griselbrand) or any card with delirium; 32/48 Silas. For us it would tutor Griselbrand to hand, which is the wrong zone for a polymorph. |
| 29 | Tangle Wire | Artifact | 3 | 0 | 43 | 0 | 0 | 0 | 43 | NO | Tevesh stax piece (taps our permanents). Not for us. |
| 30 | Blasphemous Act | Sorcery | 9 | 0 | 43 | 0 | 0 | 0 | 43 | NO | Tevesh sweeper. Not for us. |
| 31 | Damping Sphere | Artifact | 2 | 0 | 42 | 0 | 0 | 0 | 42 | NO | stax/value piece of that archetype; not relevant to a one-turn plan |
| 32 | Obliterate | Sorcery | 8 | 0 | 42 | 0 | 0 | 0 | 42 | NO | stax/value piece of that archetype; not relevant to a one-turn plan |
| 33 | Trinisphere | Artifact | 3 | 0 | 42 | 0 | 0 | 0 | 42 | NO | stax/value piece of that archetype; not relevant to a one-turn plan |
| 34 | Manifold Key | Artifact | 1 | 5 | 36 | 1 | 0 | 0 | 42 | yes | stax/value piece of that archetype; not relevant to a one-turn plan |
| 35 | Talisman of Indulgence | Artifact | 2 | 17 | 8 | 18 | 0 | 15 | 58 | yes | B/R rock; 17/48 Silas, 18/48 Tymna. Same class. |
| 36 | Fell the Profane // Fell Mire | Instant | 4 | 0 | 30 | 0 | 0 | 22 | 52 | NO | Black MDFC, a land (taps for B) or removal; 30/48 Tevesh. Pays life/tempo; marginal. |
| 37 | Thran Dynamo | Artifact | 4 | 0 | 41 | 0 | 0 | 0 | 41 | NO | stax/value piece of that archetype; not relevant to a one-turn plan |
| 38 | Into the Flood Maw | Instant | 1 | 18 | 0 | 0 | 45 | 0 | 63 | NO | Ishai/Silas. Blue Farm tools; not for us. |
| 39 | Windswept Heath | Land | 0 | 0 | 0 | 24 | 48 | 9 | 81 | NO | Fetches Forest/Plains: not usable. |
| 40 | Voltaic Key | Artifact | 1 | 5 | 34 | 0 | 0 | 0 | 39 | yes | stax/value piece of that archetype; not relevant to a one-turn plan |
| 41 | Ruination | Sorcery | 4 | 0 | 38 | 0 | 0 | 0 | 38 | NO | stax/value piece of that archetype; not relevant to a one-turn plan |
| 42 | Blightstep Pathway // Searstep Pathway | Land | 0 | 0 | 36 | 1 | 0 | 0 | 37 | NO | B/R pathway land (untapped, either colour); 36/48 Tevesh. Multi-colour and untapped: cheap test. |
| 43 | Relic of Legends | Artifact | 3 | 5 | 0 | 5 | 43 | 14 | 67 | yes | Ishai: mana for legendary creature tap; Rograkh is legendary, tap taps another creature -> would compete with Mantle/Drum for Rograkh's tap (owner rule on Rograkh tap). |
| 44 | Gitaxian Probe | Sorcery | 1 | 36 | 0 | 0 | 0 | 0 | 36 | yes | Free cantrip, adds a spell count and thins; 36/48 Silas. Free spell fuels Flusterstorm storm count and Breach. |
| 45 | Curse of Opulence | Enchantment — Aura Curse | 1 | 5 | 2 | 12 | 39 | 7 | 65 | yes | Rock-ish; 39/48 Ishai. Tested class below the cut. |
| 46 | Necrodominance | Legendary Enchantment | 3 | 33 | 0 | 2 | 0 | 3 | 38 | NO | Draw engine at cost life; 33/48 Silas. Research/01-02 excluded it by owner rule. |
| 47 | Copy Enchantment | Enchantment | 3 | 10 | 0 | 0 | 48 | 0 | 58 | NO | Ishai only: Necropotence copy / Breach copy for 3 mana. Interesting: it is a second Necropotence/Breach for the same slot; 10/48 Silas. |
| 48 | Steam Vents | Land — Island Mountain | 0 | 10 | 0 | 0 | 48 | 0 | 58 | yes | Blue/red shockland, fetchable; 10/48 Silas, 48/48 Ishai. We play no Steam Vents; the engine models it (research/16). A fetch target we lack. |
| 49 | Talisman of Dominance | Artifact | 2 | 34 | 0 | 0 | 0 | 0 | 34 | yes | U/B mana rock; 34/48 Silas. Tested class (talismans) below the cut. |
| 50 | Sphere of Resistance | Artifact | 2 | 0 | 34 | 0 | 0 | 0 | 34 | NO | stax/value piece of that archetype; not relevant to a one-turn plan |
| 51 | Fire Covenant | Instant | 3 | 0 | 34 | 0 | 0 | 0 | 34 | NO | stax/value piece of that archetype; not relevant to a one-turn plan |
| 52 | Prismatic Vista | Land | 0 | 0 | 33 | 1 | 0 | 0 | 34 | NO | Fetches any basic; 33/48 Tevesh. Needs basics in the deck: we run none. |
| 53 | Reanimate | Sorcery | 1 | 0 | 11 | 11 | 0 | 34 | 56 | yes | Back-up route to Griselbrand/Sire; 34/36 Reyhan decks, 11/48 Tevesh. Research/18 tests it. |
| 54 | Nether Void | World Enchantment | 4 | 0 | 33 | 0 | 0 | 0 | 33 | NO | stax/value piece of that archetype; not relevant to a one-turn plan |
| 55 | God-Pharaoh's Statue | Legendary Artifact | 6 | 0 | 33 | 0 | 0 | 0 | 33 | NO | stax/value piece of that archetype; not relevant to a one-turn plan |
| 56 | Entomb | Instant | 1 | 0 | 5 | 24 | 0 | 31 | 60 | yes | Puts Griselbrand in the graveyard for Reanimate; 60/228 total, 24/48 Tymna. Research/18 retests reanimation; here as a signal. |
| 57 | Spire of Industry | Land | 0 | 1 | 28 | 6 | 1 | 0 | 36 | NO | Any colour if we control an artifact; 28/48 Tevesh. Rainbow in an artifact deck. |
| 58 | Firestorm | Instant | 1 | 0 | 6 | 6 | 45 | 0 | 57 | NO | stax/value piece of that archetype; not relevant to a one-turn plan |
| 59 | Basalt Monolith | Artifact | 3 | 0 | 31 | 0 | 0 | 0 | 31 | yes | stax/value piece of that archetype; not relevant to a one-turn plan |
| 60 | Chalice of the Void | Artifact | 0 | 0 | 31 | 0 | 0 | 0 | 31 | NO | stax/value piece of that archetype; not relevant to a one-turn plan |
| 61 | Emergence Zone | Land | 0 | 4 | 4 | 31 | 2 | 13 | 54 | NO | Colourless land: {1},T, sacrifice: cast spells this turn as though they had flash. 31/48 Tymna. Lets sorcery polymorphs (Polymorph, Transmogrify, Reality Scramble, Divergent) be cast at the end of the opponent turn, but costs a land plus 1 mana and taps for no colour. Never in an earlier pool: test. |
| 62 | Bolas's Citadel | Legendary Artifact | 6 | 7 | 5 | 31 | 0 | 6 | 49 | NO | stax/value piece of that archetype; not relevant to a one-turn plan |
| 63 | Dismember | Instant | 3 | 0 | 30 | 0 | 0 | 0 | 30 | NO | stax/value piece of that archetype; not relevant to a one-turn plan |
| 64 | Cursed Totem | Artifact | 2 | 0 | 29 | 0 | 2 | 0 | 31 | NO | stax/value piece of that archetype; not relevant to a one-turn plan |
| 65 | Contamination | Enchantment | 3 | 0 | 30 | 0 | 0 | 0 | 30 | NO | stax/value piece of that archetype; not relevant to a one-turn plan |
| 66 | Guild Artisan | Legendary Enchantment — Background | 2 | 6 | 2 | 29 | 1 | 14 | 52 | yes | Tymna: background. |
| 67 | Sink into Stupor // Soporific Springs | Instant | 3 | 5 | 0 | 0 | 47 | 0 | 52 | NO | Ishai: blue MDFC bounce/land. |
| 68 | Windfall | Sorcery | 3 | 28 | 0 | 0 | 0 | 0 | 28 | NO | Wheel effect (28/48 Silas). |
| 69 | Flash Photography | Sorcery | 4 | 2 | 0 | 0 | 48 | 0 | 50 | NO | Ishai: counter-clone for a spell. |
| 70 | Chimil, the Inner Sun | Legendary Artifact | 6 | 0 | 26 | 0 | 0 | 0 | 26 | NO | stax/value piece of that archetype; not relevant to a one-turn plan |
| 71 | Mirrormade | Enchantment | 3 | 2 | 0 | 0 | 48 | 0 | 50 | NO | Ishai: clone. |
| 72 | Chandra, Torch of Defiance | Legendary Planeswalker — Chandra | 4 | 0 | 26 | 0 | 0 | 0 | 26 | NO | stax/value piece of that archetype; not relevant to a one-turn plan |
| 73 | Disrupting Shoal | Instant — Arcane | 2 | 2 | 0 | 0 | 47 | 0 | 49 | yes | Tested: answers only 4-7% of Blue Farm free counters. |
| 74 | Blazemire Verge | Land | 0 | 0 | 22 | 6 | 0 | 0 | 28 | NO | B/R verge land (untapped when it has a Swamp or Mountain); 22/48 Tevesh. Multi-colour and mostly untapped: cheap test. |
| 75 | Jeska, Thrice Reborn | Legendary Planeswalker — Jeska | 3 | 0 | 25 | 0 | 0 | 0 | 25 | NO | stax/value piece of that archetype; not relevant to a one-turn plan |
| 76 | Gifts Ungiven | Instant | 4 | 1 | 0 | 0 | 48 | 0 | 49 | NO | Pile tutor; Ishai 48/48. |
| 77 | Timetwister | Sorcery | 3 | 24 | 0 | 0 | 0 | 0 | 24 | NO | Same role as Wheel (24/48 Silas). |
| 78 | Fire Magic | Instant | 1 | 0 | 24 | 0 | 0 | 0 | 24 | NO | stax/value piece of that archetype; not relevant to a one-turn plan |
| 79 | Stranglehold | Enchantment | 4 | 0 | 24 | 0 | 0 | 0 | 24 | NO | stax/value piece of that archetype; not relevant to a one-turn plan |
| 80 | Intuition | Instant | 3 | 0 | 0 | 0 | 48 | 0 | 48 | NO | Pile tutor for Breach/Brain Freeze/ LED; 48/48 Ishai. Blue; finds the combo with Breach graveyard. |
| 81 | Raucous Theater | Land — Swamp Mountain | 0 | 3 | 14 | 12 | 0 | 2 | 31 | NO | B/R surveil land (tapped); 14/48 Tevesh, 12/48 Tymna. Multi-colour tapped land: cheap test. |
| 82 | Chromatic Star | Artifact | 1 | 19 | 2 | 1 | 0 | 4 | 26 | yes | Free artifact cantrip; 19/48 Silas, fixes and replaces itself. Fuels Breach with a cheap artifact. |
| 83 | Smokestack | Artifact | 4 | 0 | 23 | 0 | 0 | 0 | 23 | NO | stax/value piece of that archetype; not relevant to a one-turn plan |
| 84 | Skullclamp | Artifact — Equipment | 1 | 0 | 21 | 4 | 0 | 0 | 25 | NO | stax/value piece of that archetype; not relevant to a one-turn plan |
| 85 | Flashback | Instant | 1 | 9 | 8 | 5 | 4 | 2 | 28 | NO | stax/value piece of that archetype; not relevant to a one-turn plan |
| 86 | Aetherflux Reservoir | Artifact | 4 | 1 | 13 | 14 | 0 | 0 | 28 | NO | stax/value piece of that archetype; not relevant to a one-turn plan |
| 87 | Warrior's Oath | Sorcery | 2 | 17 | 2 | 3 | 0 | 0 | 22 | NO | Extra combat/turn; 17/48 Silas. |
| 88 | Undercity Sewers | Land — Island Swamp | 0 | 20 | 0 | 0 | 0 | 0 | 20 | yes | U/B surveil land; multi-colour, fixes both; 20/48 Silas. Fits the owner rule on multi-colour lands (enters tapped, surveil). |
| 89 | Sensei's Divining Top | Artifact | 1 | 5 | 4 | 18 | 0 | 1 | 28 | NO | stax/value piece of that archetype; not relevant to a one-turn plan |
| 90 | Lively Dirge | Sorcery | 2 | 0 | 1 | 7 | 0 | 26 | 34 | NO | Reyhan build: Entomb-type spell. Not our plan. |

## Cards we play that none of the Rograkh decks play

Checked over all 276 lists (all pairings). Cards at zero:
Chaos Mutation, Ebon Stronghold, Griselbrand, Personal Tutor, Polymorph, Ricochet Trap, Rograkh, Son of Rohgahh, Silas Renn, Seeker Adept, Underground River.

Cards we play that appear in 1-12 of the 276 lists: Peat Bog (1), Thran Quarry (1), Serum Powder (2), Forbidden Orchard (8), Blackcleave Cliffs (9), Burnt Offering (11), Gemstone Mine (12).

Notes on the zero cards: Griselbrand, Polymorph, Chaos Mutation, Ricochet Trap, Personal Tutor, Underground River, Ebon Stronghold are absent from every list. Polymorph and Chaos Mutation are blue/red spells; the Tevesh decks cannot cast Polymorph (no blue), and no deck pairs Rograkh with Griselbrand, so the field has no Griselbrand polymorph deck to copy. Transmogrify, Reality Scramble, Divergent Transformations and Lukka are all in the Tevesh decks, which confirms our package of polymorph spells; Gamble (48/48), Seething Song (42), Pyretic Ritual (42), Desperate Ritual (36), Tainted Pact (34), Diabolic Intent (47) also match the Tevesh builds.

## Notable creature packages (one line each, not for us)
- Silas: Thassa's Oracle, Valley Floodcaller, Simian Spirit Guide, Ragavan, Birgi, Hexing Squelcher (Tainted Fish / Oracle finish).
- Tevesh: Sire of Insanity + Valgavoth, Terror Eater as the polymorph/reanimate targets (each end step both players discard; Valgavoth exiles opposing graveyards).
- Ishai: Clever Impersonator, Mockingbird, Faerie Mastermind, Hullbreaker Horror, Subtlety, Phyrexian Metamorph.
- Tymna: Lotho, Esper Sentinel, Ranger-Captain of Eos, Voice of Victory, Orcish Bowmasters, Grand Abolisher, Tataru Taru.
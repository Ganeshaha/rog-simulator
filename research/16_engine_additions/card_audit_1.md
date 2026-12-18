# Card audit 1: lands and commanders

What this covers: the 38 lands and the 2 commanders, 40 cards in all. For each card I compared the Oracle text in `data/cards.json` with:

- the engine: `tools/kinds.js`, `src/sim/{mod,expand,deck}.rs`
- the after-attempt model: `after/src/{rules,necro,trace}.rs`

All 40 cards are in `data/cards.json`.

How I checked:

- The five lands that are not named in `NAME2KEY` (Blackcleave Cliffs, Luxury Suite, Shivan Reef, Sulfurous Springs, Underground River) were classified by the engine itself, through `lab.exe`'s `classify` request.
- I ran 400 traced games of `research/15_review/lists/B1.txt` on a scratch copy, which has since been deleted. In those games Gemstone Caverns went onto the battlefield before the game 25 times, and Sandstone Needle, Peat Bog, Crystal Vein and Ebon Stronghold all did what their text says.

The README already lists "life payments are not tracked" (README.md:415) as a deliberate simplification. So the engine never counts the life that Ancient Tomb, fetch lands, shock lands, pain lands, Mana Confluence, City of Brass, Tarnished Citadel or Starting Town cost. That is not reported as an error below, but it favours every land that costs life.

## ERRORs

None of these could change a card choice on its own. They are ordered by how much they could matter.

### 1. Small: the Necropotence model ignores the life the lands cost — after/src/necro.rs:42

```rust
pub fn life_loss(fetches: i32, vamp: i32, seal: i32) -> i32 { fetches + 2 * vamp + 2 * seal + 3 }
```

The function counts fetch lands, Vampiric Tutor and Imperial Seal, and nothing else. It leaves out:

- Ancient Tomb: "This land deals 2 damage to you."
- Blood Crypt and Watery Grave: "you may pay 2 life"
- Tarnished Citadel: "This land deals 3 damage to you."
- Mana Confluence: "{T}, Pay 1 life"
- City of Brass: "Whenever this land becomes tapped, it deals 1 damage to you."
- Starting Town, Sulfurous Springs and Underground River.

The Griselbrand model in `rules.rs:300-310` does count all of these. The Necropotence model draws `40 - loss - 8 - 1` cards, so every life it misses is one card too many.

Example game (recommended list):
- T1: Ancient Tomb, Dark Ritual.
- T2: Watery Grave paid untapped, Necropotence.

That is 4 life the model never sees, so it draws 4 cards too many: about 32 instead of 28. This overstates the Necropotence win rate a little, and favours the lands that cost life over Command Tower and Exotic Orchard.

### 2. Small: Peat Bog and Ebon Stronghold cannot pay for a tutor in the upkeep — src/sim/expand.rs:81-93

- Peat Bog: "{T}, Remove a depletion counter from this land: Add {B}{B}."
- Ebon Stronghold: "{T}: Add {B}."

`upkeep_source_mask` decides which permanents can pay for Vampiric Tutor (or Mystical Tutor) in the upkeep. For any kind it does not name, it falls back to `AUTO_MASK`. That value is -1 for `DEPL_B` and `SACL_B`, so it returns 0, and these two lands can never pay Vampiric Tutor's {B} in the upkeep. Phyrexian Tower ("{T}, Sacrifice a creature: Add {B}{B}") has the same gap.

Example game:
- T2 upkeep: Peat Bog untapped with 2 counters, Rograkh in play, Vampiric Tutor in hand. Really: tap the Bog for BB in the upkeep, cast Vampiric, and draw the tutored card this turn.
- In the engine: Vampiric can only be cast in the main phase, so the card arrives one turn later.

This counts slightly against Peat Bog and Ebon Stronghold, which are both in the recommended list.

### 3. None to small (B1 only): after/ is missing a shock land and a pain land — after/src/rules.rs:76-77

```rust
pub const PAIN: [(&str, i32); 6] = [("City of Brass", 1), ("Mana Confluence", 1), ("Tarnished Citadel", 3), ("Starting Town", 1), ("Sulfurous Springs", 1), ("Underground River", 1)];
pub const SHOCK: [&str; 2] = ["Blood Crypt", "Watery Grave"];
```

- **Steam Vents** ("As this land enters, you may pay 2 life. If you don't, it enters tapped.") is not in `SHOCK`. When the `DUAL_UR` kind resolves to Steam Vents, it costs 0 life instead of 2.
- **Shivan Reef** ("{T}: Add {U} or {R}. This land deals 1 damage to you.") is not in `PAIN`.

B1 plays both. Each missing life is a seventh of a Griselbrand activation (7 life buys 7 cards), so the effect is tiny.

### 4. None to small (B1 only): after/ does not count Sandstone Needle or Dwarven Ruins as lands — after/src/trace.rs:86-89

```rust
k.starts_with("FETCH") || k.starts_with("DUAL") || k.starts_with("LANDG") || k.starts_with("RAINBOW")
    || ["TOMB", "CITY", "VEIN", "CAVERNS", "DEPL_B", "SACL_B", "TOWER", "QUARRY", "ORCHARD"].contains(&k)
```

`NEEDLE` (Sandstone Needle) and `SACL_R` (Dwarven Ruins) are not in the list. `DEPL_U`, `SACL_U`, `LAND_*` and `LANDT_*` are missing too, but none of those are among my cards.

In after/ the two lands are therefore never lands:
- They add nothing to `lands_out`, so Rain of Filth makes one mana less per land.
- They add nothing to `perm`, the mana for the next turn in the Necropotence model.
- They are not counted as a spare land that Mox Diamond could discard.

Example: B1, a Griselbrand attempt with Sandstone Needle on the battlefield and Rain of Filth among the drawn cards. Rain is credited one black mana less than it really makes. This counts slightly against these two lands. Neither card is in the recommended list.

### 5. None: after/ gets the land drop and next turn's mana slightly wrong for the burst lands — after/src/rules.rs:163-165, after/src/necro.rs:88

**The land drop.** When a land is still to be played this turn, it is counted as +1 mana (+2 for Ancient Tomb, City of Traitors or Crystal Vein). That includes Peat Bog and Ebon Stronghold, but both enter tapped:
- Peat Bog: "This land enters tapped with two depletion counters on it."
- Ebon Stronghold: "This land enters tapped."

This counts slightly in their favour.

**Next turn's mana.** In the Necropotence model every land on the battlefield is worth 1. That is too little for:
- Peat Bog: BB
- Ebon Stronghold: BB when sacrificed
- Crystal Vein: CC when sacrificed
- Phyrexian Tower: BB when a creature is sacrificed

The model also never runs a Gemstone Mine out of mining counters.

The two effects pull in opposite directions, and both are tiny.

## Simplifications that matter for choosing a land

- **Seven lands are one card to the engine.** Command Tower, City of Brass, Mana Confluence, Forbidden Orchard, Starting Town, Gemstone Mine and Tarnished Citadel are all `RAINBOW` (tools/kinds.js:146 and 172). The engine cannot rank one of them above another. Any cut between them (for example Tarnished Citadel against Command Tower) has to be decided outside the simulator.
  - Within the default `maxTurn 3` with no untap effects, the only real difference between them is life, which is not tracked.
  - Gemstone Mine's three counters only matter if it is untapped (Snap, Twiddle, Hidden Strings) for a fourth use.
  - Starting Town entering tapped only matters from turn 4.
  - Forbidden Orchard's Spirit token does nothing to a goldfish.
  - This favours City of Brass, Mana Confluence, Tarnished Citadel, Starting Town and Gemstone Mine.
- **No life is tracked** (README.md:415). This favours Ancient Tomb, the 9 fetch lands, the 3 shock lands, the 3 pain lands, Tarnished Citadel, Mana Confluence, City of Brass and Starting Town over lands that cost nothing.

## Table

The "after/" column describes the after-attempt model. "Matters" is how much a wrong answer here would change the results.

| card | real cost and text (short) | engine | after/ | verdict | matters | file:line |
|---|---|---|---|---|---|---|
| Ancient Tomb | land; {T}: {C}{C}, 2 damage | TOMB: 2 colourless, no damage | 2 life a turn since the first land drop; land drop +2 | simplification, biased for (life) | small | tools/kinds.js:143; src/sim/mod.rs:860; after/src/rules.rs:305-308 |
| Arid Mesa | fetch: 1 life, Mountain or Plains | FETCH_BRUR: a Badlands/Blood Crypt or a Volcanic/Steam Vents; uses the land drop; sacrifices City of Traitors | 1 life per fetch | correct (life not tracked: biased for) | none | tools/kinds.js:150,192; src/sim/expand.rs:257-272 |
| Badlands | Swamp Mountain; B or R | DUAL_BR, untapped, can be fetched | land, no life | correct | none | tools/kinds.js:149 |
| Blackcleave Cliffs | enters tapped unless two or fewer other lands; B or R | worked out from its text: LANDG_BR, always untapped ("unless" is read as untapped) | land | simplification, biased for: wrong only on turn 3 after Gemstone Caverns went in before the game plus 2 land drops | none | src/sim/deck.rs:166 |
| Blood Crypt | Swamp Mountain; 2 life or enters tapped | DUAL_BR, untapped, no life | SHOCK: 2 life | simplification, biased for (life) | none | tools/kinds.js:149; after/src/rules.rs:77 |
| Bloodstained Mire | fetch: 1 life, Swamp or Mountain | FETCH_ALL: any of the three dual kinds (all are Swamps or Mountains) | 1 life | correct | none | tools/kinds.js:150,192 |
| City of Brass | 1 damage whenever tapped; any colour | RAINBOW, no damage | PAIN 1 | simplification, biased for (life) | small | tools/kinds.js:146; after/src/rules.rs:76 |
| City of Traitors | {T}: {C}{C}; sacrificed when you play another land | CITY: 2 colourless, tapped as it comes into play; sacrificed by any land play, a fetch included (its mana is already in the pool, as when you tap it in response); you may pass the turn without playing a land | PERM 2; land drop +2 | correct | none | src/sim/expand.rs:268,276,1076; src/sim/mod.rs:860 |
| Command Tower | any colour in the commanders' colour identity (U/B/R) | RAINBOW, mask 7 = U/B/R | land, no life | correct | none | tools/kinds.js:146 |
| Crystal Vein | {T}: {C}; or {T}, sacrifice: {C}{C} | VEIN: either one; the sacrificed land goes to the graveyard | land drop +2; next turn only 1 | correct (after/ undercounts next turn, ERROR 5) | none | src/sim/expand.rs:914-920 |
| Dwarven Ruins | enters tapped; R; or sacrifice: RR | SACL_R: enters tapped (`tappedLands` 3), R or RR | not a land (ERROR 4) | engine correct; after/ ERROR, biased against | none to small | src/sim/expand.rs:278,922-929; after/src/trace.rs:86-89 |
| Ebon Stronghold | enters tapped; B; or sacrifice: BB | SACL_B: correct in the main phase; cannot pay Vampiric Tutor in the upkeep (ERROR 2) | land drop +1 although it enters tapped, next turn 1 (ERROR 5) | ERROR, biased against (upkeep) | small | src/sim/expand.rs:81-93 |
| Exotic Orchard | any colour an opponent's land could make | ORCHARD: U/B/R, nothing on turn 1 as the starting player (documented, README:370) | land | simplification, biased for (opponents' colours are assumed) | small | src/sim/mod.rs:855 |
| Flooded Strand | fetch: Plains or Island | FETCH_UBUR: Underground Sea/Watery Grave or Volcanic/Steam Vents | 1 life | correct | none | tools/kinds.js:192 |
| Forbidden Orchard | any colour; an opponent gets a 1/1 Spirit | RAINBOW; the token is ignored | land | simplification, no effect (Divergent Transformations already assumes an opposing creature) | none | tools/kinds.js:146 |
| Gemstone Caverns | in the opening hand and not the starting player: begins in play with a luck counter, exile a card; {C}, or any colour with the counter | CAVERNS: offered before the game only when not the starting player (75%), exiles a card of the planner's choice, does not use the land drop, any colour; otherwise a colourless land; an exiled Griselbrand is handled | land | correct | none | src/sim/expand.rs:63-78; src/sim/mod.rs:861 |
| Gemstone Mine | 3 mining counters; any colour; sacrificed when empty | RAINBOW, no counters | land | simplification, biased for (a 4th use only after an untap effect, or from turn 4) | none | tools/kinds.js:172 |
| Luxury Suite | enters tapped unless two or more opponents; B or R | worked out from its text: LANDG_BR, untapped | land | correct (4-player) | none | src/sim/deck.rs:166 |
| Mana Confluence | {T}, 1 life: any colour | RAINBOW, no life | PAIN 1 | simplification, biased for (life) | small | tools/kinds.js:146 |
| Marsh Flats | fetch: Plains or Swamp | FETCH_BRUB: Underground Sea/Watery Grave or Badlands/Blood Crypt | 1 life | correct | none | tools/kinds.js:192 |
| Misty Rainforest | fetch: Forest or Island | FETCH_UBUR | 1 life | correct | none | tools/kinds.js:192 |
| Peat Bog | enters tapped, 2 depletion counters; BB per counter; sacrificed when empty | DEPL_B: correct in the main phase; cannot pay Vampiric Tutor in the upkeep (ERROR 2) | land drop +1 although it enters tapped, next turn 1 (ERROR 5) | ERROR, biased against (upkeep) | small | src/sim/expand.rs:81-93,277,940-946 |
| Phyrexian Tower | {T}: {C}; or {T}, sacrifice a creature: BB | TOWER: either one; any creature can be sacrificed; Rograkh then leaves play, a polymorph needs a creature again (counted afresh), and recasting him costs {2}×casts so far; Thran Quarry is lost at end of turn if no creature is left; cannot pay in the upkeep | next turn 1 | correct (upkeep BB is missing, see ERROR 2) | none | src/sim/expand.rs:893-911,601,853-861; src/sim/mod.rs:936 |
| Polluted Delta | fetch: Island or Swamp | FETCH_ALL | 1 life | correct | none | tools/kinds.js:192 |
| Sandstone Needle | enters tapped, 2 depletion counters; RR per counter | NEEDLE: correct | not a land (ERROR 4) | engine correct; after/ ERROR, biased against | none to small | src/sim/expand.rs:277,940-946; after/src/trace.rs:86-89 |
| Scalding Tarn | fetch: Island or Mountain | FETCH_ALL | 1 life | correct | none | tools/kinds.js:192 |
| Shivan Reef | {C}; or U or R with 1 damage | worked out from its text: LANDG_UR, untapped, no damage | not in PAIN (ERROR 3) | simplification in the engine; after/ ERROR, biased for | none | src/sim/deck.rs:173; after/src/rules.rs:76 |
| Starting Town | enters tapped unless it is your turn 1-3; {C}, or any colour for 1 life | RAINBOW, untapped, no life | PAIN 1 | correct within `maxTurn 3`; simplification, biased for (life) | none | tools/kinds.js:146 |
| Steam Vents | Island Mountain; 2 life or enters tapped | DUAL_UR, untapped, an Island for Daze | not in SHOCK (ERROR 3) | after/ ERROR, biased for | none | after/src/rules.rs:77 |
| Sulfurous Springs | {C}; or B or R with 1 damage | worked out from its text: LANDG_BR | PAIN 1 | simplification, biased for (life) | none | src/sim/deck.rs:173 |
| Tarnished Citadel | {C}; or any colour with 3 damage | RAINBOW, no damage | PAIN 3 | simplification, biased for (life; the costliest of the RAINBOW lands) | small | tools/kinds.js:172 |
| Thran Quarry | any colour; sacrificed at the end step if you control no creatures | QUARRY: any colour; sacrificed at end of turn without a creature | land | correct | none | src/sim/mod.rs:935-937 |
| Underground River | {C}; or U or B with 1 damage | worked out from its text: LANDG_UB | PAIN 1 | simplification, biased for (life) | none | src/sim/deck.rs:173 |
| Underground Sea | Island Swamp | DUAL_UB, an Island | land | correct | none | tools/kinds.js:149 |
| Verdant Catacombs | fetch: Swamp or Forest | FETCH_BRUB | 1 life | correct | none | tools/kinds.js:192 |
| Volcanic Island | Island Mountain | DUAL_UR, an Island | land | correct | none | tools/kinds.js:149 |
| Watery Grave | Island Swamp; 2 life or enters tapped | DUAL_UB, untapped | SHOCK 2 | simplification, biased for (life) | none | tools/kinds.js:149 |
| Wooded Foothills | fetch: Mountain or Forest | FETCH_BRUR | 1 life | correct | none | tools/kinds.js:192 |
| Rograkh, Son of Rohgahh | {0}, red legendary creature, partner | ROG: cast for free as soon as possible (not while Vexing Bauble is in play); red and legendary (Mox Amber); recast costs 2×(casts so far) | `rog` flag (Springleaf Drum / Paradise Mantle) | correct | none | tools/kinds.js:55; src/sim/expand.rs:522-527,853-861 |
| Silas Renn, Seeker Adept | {1}{U}{B}, blue-black legendary artifact creature; combat damage lets you cast an artifact from your graveyard | SILAS: 1+2×(casts so far) plus U and B, and Workshop mana can pay for him; cast only when a second creature body is useful; his trigger is never used | not used | simplification, biased against (negligible: he needs to deal combat damage by turn 2-3) | none | tools/kinds.js:55; src/sim/expand.rs:863-875; src/sim/mod.rs:767-782 |

## Also checked and correct

- **Colours.** Every fetch land finds only dual kinds it can really find:
  - FETCH_ALL: Bloodstained Mire, Polluted Delta, Scalding Tarn
  - FETCH_BRUR: Arid Mesa, Wooded Foothills
  - FETCH_UBUR: Flooded Strand, Misty Rainforest
  - FETCH_BRUB: Marsh Flats, Verdant Catacombs

  A fetch is never cracked for a dual that is no longer in the library.
- **Land types.** Lands without basic land types are never fetchable and are never Islands for Daze: the LANDG_* lands, Luxury Suite and Blackcleave Cliffs.
- **Enters tapped.** Peat Bog, Sandstone Needle, Ebon Stronghold and Dwarven Ruins enter tapped as printed (default `tappedLands 3`). All other lands in this group enter untapped. That is correct, except for the cases already noted for Blackcleave Cliffs and Starting Town.
- **Land drop.** One a turn, and a fetch uses it. Gemstone Caverns put into play before the game does not use it.
- **Fragile, but correct today.** after/ counts fetch-land life by finding fetch names in the game log (`necro.rs:29`, `trace.rs:185`). A kind with more than three cards is logged under a general name ("a fetch land"), which contains no card name. Today no fetch kind holds more than three cards (FETCH_ALL holds exactly three), so every fetch is counted. A fourth Swamp-or-Mountain-or-Island fetch would stop its life from being counted.

# research/17_audit_fixes: the card audit's fixes, and the two lists measured again

The card-by-card audit of `research/16_engine_additions` (`card_audit_1.md`, `card_audit_2.md`, `card_audit_3.md`) found
modelling errors in the engine (`src/`), in the opponents' model (`after/` `scenarios`, the tables `optimize --resist`
reads) and in the after-attempt model (`after/`). This folder holds the fixes' measurements:

- `pods/`: the opponents' tables made again by `rogsim-after scenarios` (200,000 pods, seed 20261219), now with a table per
  kind of attempt. `research/10_opponents/` is unchanged.
- `lists/`: lists with one card replaced by `#BLANK_0` (a card that does nothing).
- `runs/before/`, `runs/after/`: the quick pass of research/16 for each list. `pipe.py` makes them.
- `runs/mix/`: the runs that split the change into its parts. `mix.py` makes them.
- `rates.txt`: every table below, as `rogsim-after rate` prints it.

## What was fixed

Every fix has a test. Engine tests are in `tests/test_audit17.rs`, plus `tests/test_breach.rs` and the unit tests in
`src/bin/optimize.rs`. After-attempt tests are in `after/tests/audit17.rs` and `after/tests/audit17_api.rs`.
`after/tests/audit17.rs` uses only functions the model had before the fixes. Each of its tests was run against the
after/ code of before, rebuilt outside the repository, and failed there at the assertion it tests.

### Engine (`src/`)

| # | Fix | Done | Off switch | Test |
|---|---|---|---|---|
| 1 | Serum Powder | **Not as asked** (see below); the audit's version is a what-if | `--powderLondon true` turns the what-if on | `serum_powder_both_ways` |
| 2 | Redirect spells as answers to counterspells | **Skipped**: the owner ruled that they work (the counterspell is pointed at the redirect spell itself), so the old behaviour is right | `--redirectStops false` makes them blanks (what-if only; not measured) | `redirect_switch` |
| 3 | Proteus Staff gets its own kind of attempt. Cast this turn, it is an artifact spell: only An Offer You Can't Refuse and Spell Pierce of the one-mana counters can hit it. Already on the battlefield, nothing counters its ability; only removal on Rograkh stops it. The trace says which | Done | `--attemptClasses false`, or an opponents' file without the new tables | `proteus_staff_cast_this_turn_or_before`; `attempt_classes`, `class_tables` (optimize); `class_rules_match_the_cards` (after) |
| 4 | Lukka is not hit by Flusterstorm, Miscast or Swan Song | Done (kind `cls_lukka`) | same | same |
| 5 | Beseech the Mirror casting Necropotence is a sorcery: Flusterstorm and Miscast hit it | Done (`cls_beseech_necro`) | same | same |
| 6 | Reanimate is not stopped by removal on Rograkh (and Mental Misstep counters it) | Done (`cls_reanimate`) | same | same |
| 7 | Divergent Transformations' second target is an opponent's creature, there on our turn 1 / 2 / 3 with chance 30% / 70% / 90% (drawn once a game; never on turn 1 as the starting player). Otherwise it needs two creatures of ours. The trace says which | Done | `--divergentOdds false` | `divergent_second_target_odds` (measured 0.301 / 0.700 / 0.895) |
| 8 | Peat Bog, Ebon Stronghold and Phyrexian Tower (sacrificing a creature) pay for Vampiric Tutor in the upkeep. The second black mana is lost when the upkeep ends, and the land is used for the turn | Done | `--upkeepLands false` | `peat_bog_pays_vampiric_in_the_upkeep` (also: no mana from the Bog in the main phase), `ebon_stronghold_and_tower_pay_vampiric_in_the_upkeep` |
| 9 | The natural Breach needs 3 graveyard cards, not 6 | Done | `--breachFuel 6` | `breach_fuel_is_three`, `test_breach.rs` |
| - | A list file can name a simulator kind (`1 #BLANK_0`), as optimize's swaps already could; needed for the blank lists' traces | Done | - | `kind_names_in_list_files` |

**Fix 1, Serum Powder.** The audit asked for this order: exile all seven, draw seven, then put cards on the bottom. The
Comprehensive Rules (effective 2026-11-06, `data/rules/comprehensive_rules.txt`) say otherwise:

- 103.5: the cards a mulligan asks for go to the bottom as the new seven are drawn.
- 103.5b: Serum Powder is used "any time you could mulligan", which is the next declaration, after that bottoming.

So Powder exiles the cards left in hand and draws as many. That is what the engine already did, so it stays the default.
The audit's order is kept as `--powderLondon true`, a what-if. `--powderKeeps` means the same in both modes. The trace now
logs every Powder use, for example "mulligan 5: ... to the bottom, Serum Powder exiles ... and 3 new cards are drawn".

The opponents' tables (fixes 3 to 6) are made by `rogsim-after scenarios` (`after/src/pod.rs`). Their rows, and what stops
each kind of attempt, are in `after/README.md`. The two old tables, `poly` and `necro`, are still written. Their numbers
match `research/10_opponents/` within noise: the share of pods with no stop at all differs by 0.003 at most.

### After-attempt model (`after/src/`), no off switch

| # | Fix | Test |
|---|---|---|
| 10 | The Necropotence model counts the life paid to lands: Ancient Tomb, shock lands, pain lands, Mana Confluence, City of Brass, Tarnished Citadel, Starting Town. It counts them as the Griselbrand model does | `necropotence_counts_ancient_tomb` |
| 11 | Necropotence exiles discarded cards. Cracking Lion's Eye Diamond exiles the hand, so Breach, Brain Freeze and a finisher still in hand are paid before the Diamond's mana | `necropotence_exiles_the_diamond_discard` |
| 12 | Final Fortune: Lotus Petal and Rain of Filth (with the lands it sacrificed) are gone in the extra turn | `final_fortune_does_not_reuse_lotus_petal`, `..._rain_of_filth_lands` |
| 12 | Final Fortune: Pact of Negation's {3}{U}{U} is due in the extra turn's upkeep. A Pact held as backup was cast with chance 0.5 (an assumption, the opponents' model's own guess). In the Final Fortune line a Pact is not counted as a free counterspell | `final_fortune_pact_upkeep`, `final_fortune_line_has_no_free_pact` |
| 13 | One creature to sacrifice. Culling the Weak, Diabolic Intent and Burnt Offering compete for Griselbrand (and for Rograkh too after a Reanimate). In the Necropotence model only Rograkh can be sacrificed, if he is in play | `one_body_for_intent_and_culling`, `necro_intent_needs_rograkh` |
| 14 | Lotus Petal alone is not a Breach loop: without the Diamond or a ritual, the finisher's 5 mana is charged (before: Petal made the loop free, and no loop at all cost 2) | `lotus_petal_is_no_loop` |
| 15 | Imperial Seal's 2 life: only for Imperial Seal, not Scheming Symmetry (the trace logs both as Imperial Seal; which one was cast is taken at random among those not drawn) | `scheming_symmetry_costs_no_life` |
| 16 | Steam Vents is a shock land and Shivan Reef a pain land. Sandstone Needle, Dwarven Ruins and the other land kinds the reader missed are lands. Lands that enter tapped give nothing the turn they are played. Peat Bog, Ebon Stronghold, Crystal Vein, Sandstone Needle and Dwarven Ruins give two the next turn; Phyrexian Tower gives two with Rograkh to sacrifice | `steam_vents_and_shivan_reef_cost_life`, `needle_and_ruins_are_lands_and_enter_tapped`, `burst_lands_give_two_next_turn` |
| 17 | `after/README.md`: Mana Vault and Grim Monolith are no longer said to be reused | - |

Four tests of `after/tests/fixes.rs` (research/16) were rebuilt. They used the Diamond with two or three lands, and under
fix 11 that is no longer a win, so the Diamond's exile would have decided them instead of what they test.

## Regression: everything off gives the old numbers

The new engine was run on `research/15_review/recommended.txt` with these settings:

- engine: `--breachFuel 6 --divergentOdds false --upkeepLands false` (`--powderLondon false` and `--redirectStops true` are
  the defaults)
- opponents' tables: the old `research/10_opponents/scn_*.json`
- sizes: optimize stats with 100,000 games, seed 101, `--weights 1,1,0.1 --keepProt 1000`

Compared with the engine of before (built from the code as it was):

- The stats JSON files are **byte for byte the same** in all three pods.
- In the per-game dumps, **0 of 100,000 games** differ in any of the old 17 bits or in the chance to resolve.
- run.exe traces (2,000 games, seed 20261217, recommended list and B1) are the same except for the new information lines.
  Those lines are the Proteus Staff and Divergent lines, and the Serum Powder lines, which are written only in traces.

The check was repeated after the last engine change. The `before` rows below reproduce `research/16_engine_additions/quick_fixed.txt`
exactly (A2 = rec_sb: 31.00 / 41.03 / 36.54; B1: 28.44 / 38.63 / 35.26).

The after-attempt fixes (10 to 16) have no off switch. Their "before" is the after/ binary built from research/16's code.

## Results

Settings for every row:

- Sizes are research/16's quick pass: optimize stats 1 seed × 100,000 games per opponents' table. Traces are 5 seeds ×
  2,000 games, converted with `convert --with-necro`, 30 samples. All lists use the same seeds, so differences are paired.
- **before**: the engine with the switches above set to the old behaviour, the old opponents' tables, and the old after/ model.
- **after**: everything new.
- A2 = `research/15_review/lists/A2_gamble.txt`, which is how the recommended list is simulated. B1 = `research/15_review/lists/B1.txt`, the
  polymorph-only list (no Necropotence).
- Win rate is in %, ± one standard error. The pods are three Blue Farm opponents with creature removal, two with removal,
  and three without.

### Win rate

| List | before x1 | after x1 | before x0.65 | after x0.65 |
|---|---|---|---|---|
| A2 | 31.00 / 41.03 / 36.54 | 29.85 / 39.53 / 35.60 | 28.69 / 38.05 / 34.23 | 27.76 / 36.82 / 33.51 |
| B1 | 28.44 / 38.63 / 35.26 | 28.74 / 38.69 / 36.34 | 28.44 / 38.63 / 35.26 | 28.74 / 38.69 / 36.34 |
| A2 without Serum Powder | 30.68 / 40.63 / 36.18 | 29.59 / 39.20 / 35.30 | 28.40 / 37.67 / 33.90 | 27.51 / 36.50 / 33.22 |
| B1 without Proteus Staff | 28.09 / 38.09 / 34.79 | 27.52 / 37.32 / 34.51 | same as x1 | same as x1 |
| B1 without Divergent Transformations | 27.05 / 36.79 / 33.60 | 27.77 / 37.38 / 35.14 | same as x1 | same as x1 |

Each cell is 3farm_removal / 2farm_removal / 3farm. The standard errors are 0.05 to 0.09. "x0.65" counts the
Necropotence model's wins at 0.65 of their value, as in research/15 and 16; B1 has no Necropotence.

Other columns for A2 (before → after):

- attempt on turn 1: 7.9% → 7.3%
- attempt by turn 2: 85.3% → 84.7%
- natural Breach attempts: 0.08% → 0.48%
- the Necropotence model's win chance: 64.6% → 57.4%
- a resolved Griselbrand wins on the spot: 82.3% → 81.8%

For B1, the attempt on turn 1 is 6.2% → 5.6%, and by turn 2 78.1% → 77.0%.

### Paired differences (points)

| | before x1 | after x1 | before x0.65 | after x0.65 |
|---|---|---|---|---|
| A2 − B1 (Necropotence vs polymorph only) | +2.56 / +2.40 / +1.28 | **+1.11 / +0.84 / −0.74** | +0.25 / −0.58 / −1.02 | **−0.98 / −1.87 / −2.83** |
| Serum Powder in A2 | +0.32 / +0.40 / +0.36 | +0.26 / +0.32 / +0.30 | +0.29 / +0.37 / +0.34 | +0.25 / +0.32 / +0.29 |
| Proteus Staff in B1 | +0.35 / +0.53 / +0.47 | **+1.22 / +1.37 / +1.83** | same | same |
| Divergent Transformations in B1 | +1.39 / +1.83 / +1.65 | +0.97 / +1.31 / +1.20 | same | same |
| Powder as the audit wanted it (`--powderLondon true`), A2 | - | +0.14 / +0.21 / +0.19 | - | +0.13 / +0.19 / +0.18 |

The errors are ±0.08 to 0.11 for A2 − B1, ±0.03 to 0.08 for the others. As a check, A2 without Powder gives the same
numbers with `--powderLondon true`.

### Where the change comes from (`mix.py`, x1)

| Step | A2 | B1 |
|---|---|---|
| Opponents' tables per kind of attempt (fixes 3 to 6) | −0.12 / −0.16 / +0.22 | **+0.75 / +0.65 / +1.64** |
| Engine rules (fixes 7 to 9; mostly Divergent's odds) | −0.25 / −0.32 / −0.36 | −0.39 / −0.49 / −0.47 |
| After-attempt model (fixes 10 to 16; mostly Necropotence) | **−0.78 / −1.02 / −0.79** | −0.07 / −0.10 / −0.09 |

At x0.65 the after-attempt step is −0.52 / −0.68 / −0.53 for A2; the other steps are the same.

In B1's 3farm games:

- Proteus Staff is already on the battlefield at 1.9% of attempts. With no removal in the pod, those resolve every time.
- It is cast the same turn at 4.4% of attempts.
- Lukka is 5.2%.

**An optimistic point, and its what-if.** A Staff that was cast on an earlier turn could have been countered then. The
opponents' model only looks at the turn of the attempt. Scoring a Staff already in play like one cast that turn (the
`B1_staffcast` run) gives:

- Proteus Staff in B1: +0.58 / +0.78 / +0.93 (instead of +1.22 / +1.37 / +1.83)
- A2 − B1: +1.75 / +1.43 / +0.16 at x1, and −0.34 / −1.28 / −1.93 at x0.65

The truth is between the two, nearer the lower end if Blue Farm players counter a Proteus Staff on sight.

## Conclusions

- **Necropotence vs polymorph only: the call moves towards polymorph only (B1).**
  - Before, A2 led B1 at Necropotence x1 by 2.6 / 2.4 / 1.3 points. Now it leads by 1.1 / 0.8 in the pods with removal
    and trails by 0.7 in the pod without.
  - At x0.65 B1 is now ahead in every pod, by 1.0 / 1.9 / 2.8 points. Before, it was ahead only in two pods.
  - Under the pessimistic Staff what-if, A2 still leads at x1 (+1.8 / +1.4 / +0.2), and B1 still leads at x0.65 in every pod.
  - So the answer now hangs on how much the Necropotence model is trusted. At full value, Necropotence is still a little
    better against removal pods. With the usual 0.65 discount, polymorph only is better everywhere.
- **Why.** The biggest single change is the Necropotence model:
  - Its win chance after a resolved Necropotence fell from 65% to 57%. It now counts life paid to lands, exiles the
    Diamond's discard, uses Petal and Rain of Filth only once in Final Fortune's line, and charges the upkeep Pact.
  - That costs A2 about 0.8 to 1.0 points.
  - B1 gains from the new opponents' tables: Proteus Staff in play cannot be countered, and Lukka dodges three of the
    five one-mana counterspells.
  - Divergent's odds cost both lists about 0.3 to 0.5 points.
- **Serum Powder: keep it.** It is worth +0.26 to +0.32 (was +0.32 to +0.40); the change is about the size of the noise.
  The audit's Powder rule would add another 0.2, but that rule is not the Comprehensive Rules.
- **Proteus Staff: not a marginal card any more.** It is worth +1.2 to +1.8 points in B1 (was +0.35 to +0.53). Even the
  pessimistic what-if gives +0.6 to +0.9. Earlier work treated it as cuttable; on this evidence it should stay in B1.
- **Divergent Transformations: still clearly worth its slot.** It is worth +1.0 to +1.3 (was +1.4 to +1.8). The
  opponent's creature is often missing on turns 1 and 2. When it is missing, the attempt needs a second creature of ours
  (Silas Renn), or it waits for a later turn.
- **Card choices.** None of the measured cards turns negative. Staff's value moved most, from cuttable to clearly
  positive. The main recommendation (A2 over B1) is no longer robust: it holds only at Necropotence x1 and against
  removal pods.

## Read by eye

13 games were read in full, plus the Serum Powder mulligans of 8 more (run.exe, B1, seed 777):

- **Serum Powder**: 10 mulligans in the default mode (games 4 and 50 in full). Seven-card mulligans exile all seven. Later mulligans bottom first
  and exile the rest (for example "mulligan 5: four to the bottom, Serum Powder exiles three and 3 new cards are drawn").
  A hand that is still not a keep goes back as a mulligan, and Griselbrand is never exiled. 2 more in `--powderLondon true`.
- **Proteus Staff**: three games.
  - Game 35: cast on turn 1 with Mana Vault, then the Diamond pays the ability (cast this turn).
  - Game 72: cast on turn 2 off Sandstone Needle and Lotus Petal (cast this turn).
  - Game 87: cast on turn 1, activated on turn 2 after Ancient Tomb (already in play).
- **Divergent Transformations**: eight games. In six, the second target is an opponent's creature. In two, there was
  none yet, and Silas Renn was cast first as our second creature: game 1473 on turn 1, game 1960 on turn 2. 168 of the
  170 Divergent attempts in 2,000 games had an opponent's creature to target.

## Reproduce

From the repository root, with `export PYTHONIOENCODING=utf-8`:

    cargo build --release; cargo build --release --manifest-path after/Cargo.toml --target-dir after/target
    after/target/release/rogsim-after scenarios --trials 200000 --seed 20261219 --out-dir research/17_audit_fixes/pods
    python research/17_audit_fixes/pipe.py after A2 research/15_review/lists/A2_gamble.txt      (and B1, the three blank lists)
    python research/17_audit_fixes/pipe.py after A2_london research/15_review/lists/A2_gamble.txt --powderLondon true
    AFTER_BEFORE=<rogsim-after.exe built from research/16's after/> python research/17_audit_fixes/pipe.py before A2 ...
    python research/17_audit_fixes/mix.py 1         (and 0.65)
    after/target/release/rogsim-after rate after A2 B1 --runs-dir research/17_audit_fixes/runs [--necro-factor 0.65]

The traces were deleted after conversion, as in research/16.

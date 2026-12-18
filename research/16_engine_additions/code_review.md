# Code review: after/ port and the engine additions

An independent read-only review. The engine source is the snapshot of about 23:03 on 2026-12-17, which is when `test_breach` and `run.exe` were built into a separate target dir. The `after/` source is from the same time. Anything edited after that is not covered.

Impact scale: **none**, **small**, or **could change a card choice**.

## Findings, by severity

### 1. Three lands are modelled as plain colourless lands, and two of them are wrong (could change a card choice)

**Where:** `src/sim/deck.rs:141-145`. Tendo Ice Bridge, Crosis's Catacombs and Undiscovered Paradise are all set to `LAND_C` (enters untapped, taps for {C}). I checked the oracle text in `data/cards.json`:

- **Crosis's Catacombs** taps for {U}, {B} or {R}. It is a Lair: when it enters, you return a non-Lair land you control to hand.
  - Wrong in one direction: as `LAND_C` it never makes coloured mana, so it is valued below what it really gives.
  - Wrong in the other direction: as `LAND_C` it costs nothing. In reality, on turn 1 with no other land it is sacrificed. On turn 2 it bounces the turn-1 land, so you are one land behind.
  - The code comment mentions "a counter on Crosis's Catacombs' return". The card has no counter, so the comment is factually wrong.
- **Undiscovered Paradise** taps for any colour, but returns to hand when it is tapped (at the next untap). In the engine it stays as a free colourless land every turn. In reality it uses up the land drop every turn it is replayed. On T1 or T2 it is close to a rainbow land; on T3 it costs the T3 land drop.
- **Tendo Ice Bridge** taps for {C}, or once for any colour by using its charge counter. `LAND_C` is roughly right and slightly pessimistic.

**Concrete case:** a T1 hand of Crosis's Catacombs, Dark Ritual and Necropotence.
- Real game: the Catacombs has to bounce a land, and you have none, so it is sacrificed. You have no land and cannot cast anything.
- Engine: one colourless mana, so Dark Ritual also cannot be cast. The answer happens to match here.
- With Underground Sea played on T1 and Catacombs on T2:
  - Real game: Catacombs bounces the Sea. On T2 you have 1 land that can make U, B or R.
  - Engine: 2 lands, one of them colourless.

**Why it matters:** no current list plays these lands. They are candidates in `research/14_card_scan/no_necro/cands.txt` and `research/14_card_scan/polish/cands.txt`, so any scan that ranks them gives a number for a different card. The poly-land preference (rainbow and multi-colour lands) makes them exactly the kind of land that gets tested.

**No test covers any of the three.**

**Confidence:** high for the rules; medium for how much it moves a land ranking.

### 2. after/ silently drops games that the Python stopped on (silent hazard; none today)

**Where:**
- `after/src/trace.rs:150-182`, in `position()`. It returns `None` when:
  - there is no `state:` line;
  - `parse_state` fails;
  - the WIN line has no `"WIN: "`;
  - the won-with spell is in no kind list.

  Python `convert_test.py` raises in each of these cases. The caller drops the position without counting or warning.
- The same applies to Necropotence game selection in `after/src/necro.rs`.
- Unknown kind tokens in the header are dropped by `filter_map` instead of failing.

**Concrete case:** a WIN line such as `WIN: Reanimate (Lion's Eye Diamond in response discards Griselbrand)`. After `" (tutored)"` is stripped, the spell string still has the suffix. So it matches no kind, and the game disappears from the Griselbrand positions.
- With the current `recommended.txt` it never happens: no Reanimate. Of 2,627 WIN lines in my 4,000-game trace, 2,627 were converted.
- Any list with Reanimate, or with a two-name kind like "Animate Dead or Dance of the Dead", would lose those positions with no warning.

**Worst case:** a change to the `state:` format would leave Necropotence with 0 games. `rate.py` then values `nn == 0` as 0.0, and `pipe.py` sends the converter's stderr to DEVNULL. Necropotence would silently be worth nothing in every list.

**Fix suggestion (not applied):** count drops and fail, or at least print them, above 0.

**Impact:** none on today's numbers; the risk is to any future list with a reanimation spell. **Confidence:** high.

### 3. Reanimate attempts are scored with the table that counts removal on Rograkh (small)

**Where:** `src/bin/optimize.rs:224`. `resolves()` picks the "necro" column only for bit 2 (Necropotence) or bit 16 (natural Breach). A Reanimate win therefore uses the "poly" column, which includes removal on Rograkh.

**Origin:** this comes from `research/10_opponents/scenarios.py:70,89`. There `reanimate_free` is only applied to Snapback; it is not applied to removal in general. The Python docstring at line 18 admits this ("a Reanimate attempt is hit by ... not by removal").

**Effect:** a Reanimate-into-Griselbrand line is undervalued by roughly the removal share of the poly column. That is a few percent of those attempts. **Impact:** small, and none for the current list, which has no Reanimate. **Confidence:** high.

### 4. Natural Breach needs 6 fuel by default; the rules need only 3 (small; could matter only for Breach-package cards)

**Where:** `src/sim/expand.rs:400,444` and the `breach_fuel` default in `src/sim/mod.rs:660`.

**Why 3 is enough:**
1. Breach is cast that turn, so a Brain Freeze cast after it has storm of at least 1. That gives 2 instances, which mill 6.
2. The first escape of Brain Freeze then needs only 3 other cards in the graveyard.
3. After that, each escape mills 3 or more times more than it costs.

So 3 graveyard cards (besides LED and Brain Freeze) is enough. `docs/breach_lines.md` §8 knows this and chooses 6 on purpose, as a margin.

**Measured** (recommended list, seed 20261217, 4,000 games):

| Fuel threshold | Natural Breach wins |
|---|---|
| 3 | 15 |
| 6 | 2 |
| 9 | 0 |

The total attempt count moved from 3,719 to 3,724.

**Impact:** small for this list. It could tilt a decision on a card whose only role is the Breach package, such as a second Breach enabler. **Confidence:** high on the rules, medium on the impact.

### 5. The planner values Demonic Consultation for a Breach piece without the risk of exiling the other pieces (small)

**Where:**
- `src/sim/expand.rs:828-831`, and `push_tutor` with W_CS.
- The `wt_cs` targets are Breach, LED and Brain Freeze (`src/sim/mod.rs:816-820`).

The rules side is correct: `game.rs` `dig` exiles until the named card, and fails if the card is in the top six. But the planner values that line like any other tutor line. It does not see that exiling to Breach may take Brain Freeze, the finisher or Griselbrand with it.

**Concrete case:** game 3051 of my trace. Consultation named Underworld Breach and exiled 82 cards. Nothing was attempted by T3.

Across the trace, of 230 Consultation casts:
- 208 named Necropotence, 1 Brain Freeze, 1 Underworld Breach;
- Griselbrand was exiled in 148;
- 20 named a card in the top six and exiled the whole library.

The Necropotence case is fine, because Necropotence wins without the library.

**Impact:** small, because only 2 of 230 casts went for a Breach piece. **Confidence:** medium-high.

### 6. Missing opposing counters in the Necropotence and Breach columns (small)

**Where:** `research/10_opponents/scenarios.py:39,52,94`, carried into the `--resist` tables.

- `PAID_NECRO` has Spell Pierce but not Miscast. Neither card is in any of the 48 opponent lists, so this has **no effect**.
- Flusterstorm is in 47 of the 48 lists. It is left out of the necro column. That is correct for Necropotence and Breach themselves, which are enchantments.
  - But it can counter Beseech the Mirror (a sorcery) when Beseech is going for Necropotence or Breach.
  - It can also counter the Brain Freeze of the natural Breach line, although Breach lets you escape it again.
  - So Beseech-routed Necropotence and Breach attempts are slightly overvalued.

**Impact:** small. **Confidence:** high on the rules; low on the size, which I did not measure.

### 7. Weak and missing tests (none on results; hides future regressions)

All in `tests/test_breach.rs`:

- `consultation_not_cast_for_a_polymorph`: the consultSafe-on half is `if let Some(..)`, so it passes vacuously when no line is found. It should assert that a line exists, or assert on the whole set of lines.
- `flare_not_with_culling_the_weak`: the second half ("Flare + Dark Ritual into Necropotence") is vacuous. Underground Sea plus Dark Ritual already make BBB for Necropotence without Flare, and the printed line indeed never casts Flare. It proves nothing about Flare.
- No test covers:
  - the three lands of finding 1;
  - the pool colour suffix in the trace `state:` line;
  - a Breach attempt fetched by a bargained Beseech;
  - the Vexing Bauble extra cost.

The tests that are good: `natural_breach_t2_via_mystical` (fuel 4+3+1-2 = 6), `natural_breach_short_of_fuel` (with its control at fuel 5), and `flare_doubles_desperate_ritual` (with a negative control and the recast-for-2 check). All 6 pass.

**Confidence:** high.

### 8. Smaller after/ issues (none or tiny)

- **Natural Breach valued as Griselbrand:** `after/src/winrate.rs` and `pipeline` ignore `resolvesBreach`, so a natural Breach resolve is valued as a Griselbrand resolve (about 0.85) instead of about 0.95. These are 0.03-0.05% of games, so the effect is tiny. `research/16_engine_additions/rate.py` handles it through dump bit 16.
- **Wrong pod in a row:** `after/src/winrate.rs:135`, in `rate_row`, uses `r.first()`. If the `3farm_removal` stats are missing, it prints another pod's numbers under that header. The error text claims otherwise; Python raises KeyError instead.
- **Duplicate seeds:** `add_stats_file` does not de-duplicate the same pod and seed. Python keys by seed, so loading a file twice there replaces it; in Rust it double-counts.
- **Unknown options accepted:** `after/src/main.rs:42-43` accepts unknown `--options` silently. A typo like `--sample 30` instead of `--samples` runs with the default.
- **Floats in JSON:** `after/src/necro.rs` writes counters as f64, so integer counts show as `12.0`. Cosmetic.
- **Stale comment:** `src/sim/game.rs:377-390` still calls Breach and Brain Freeze "blanks" in the powderKeeps comment. The logic is right with breachWin on.

## Rules errors in the Python, copied faithfully by after/

These are not port bugs. The port reproduces them exactly, so the 0-mismatch check cannot catch them.

1. **Imperial Seal costs 1 life here, not 2.** `research/14_card_scan/necro_model.py` uses `loss = fetches + 2*vamp + seal + 3`. Its own docstring says 2. Small; it overvalues Necropotence draws slightly.
2. **Wishclaw Talisman in hand is costed at 3 mana.** It really costs {1} to cast plus {1} to activate, so 2. It is undervalued as a Necropotence-turn tutor.
3. **Personal Tutor finds instants.** necro_model's tutor fallback lets Personal Tutor (sorceries only) find Borne Upon a Wind or Final Fortune, which are both instants. Generous.
4. **Rain of Filth counts all permanents.** necro_model passes `lands_out = len(out)` (every permanent, not just lands) to Rain of Filth. Generous.
5. **Final Fortune is paid for twice-over too cheaply.** The Final Fortune branch reuses rituals already spent and does not subtract `extra` or Final Fortune's own cost. Generous.
6. **Reanimation spells default to 4 mana.** `SPELL_COST` lacks Animate Dead, Exhume and similar spells, so they default to 4 mana. Pessimistic.
7. **Beseech bargain fodder is not checked** after Griselbrand.
8. **scenarios.py:** removal stops Reanimate attempts in the poly column (finding 3). Flusterstorm is not counted against Beseech-for-Necropotence or Beseech-for-Breach (finding 6).

## Checked and found correct

### after/ port

- **rules.rs:** mana, ways, wins and sample_core are a line-by-line match. Checked in detail:
  - the todo closure and the EXTRA, STRICT, NO_INTENT, OPAL, GRASP and LOOP switches, and how they combine;
  - the Consultation chance `max(0, 1 - 6/max(len,6))`;
  - top tutors, Entomb, and the Demonic Tutor recast;
  - the early LED crack branch (lines 325-335);
  - `div_euclid` matching Python `//`;
  - the `sl` clamp.
- **trace.rs:** `parse_state` uses rfind, which equals the greedy Python regex. `played_lands` matches the Python `findall`.
- **necro.rs:** Necropotence game selection, the loss formula, and the deterministic tie rules.
- **main.rs:** the necro world from `cfg.for_necro()` matches the conv.py environment.
- **pod.rs:** the regex, keep rules, priorities, London mulligan and uncounterable cells.
- **winrate.rs:** rate, final and sens.
- **Thread independence:** each (seed, position, sample) gets its own RNG stream; pod chunks of 1,000 trials each get their own stream; reductions are in a fixed order. Results do not depend on thread count.
- **JSON shapes** match conv.py, plus extra keys.
- **My own run:** `convert --with-necro` on a fresh trace converted all 2,627 WIN positions. Griselbrand wins on the spot 0.823; Necropotence 1,090 games, mean 0.559.

### Engine additions

- **breach_win** (`src/sim/expand.rs:394-500`):
  - Sources: Breach only from hand, a wildcard, or a bargained Beseech (and LED is excluded as bargain fodder); LED from battlefield, hand or wildcard; Brain Freeze from hand or wildcard.
  - Costs: Breach {1}{R}, plus 1 with Vexing Bauble in play.
  - Fuel arithmetic, including Beseech going to the graveyard and the minus 1 when no finisher is left in the library.
  - Mistrise Village makes the spell uncounterable. Free counters that exile a blue card count only when there is spare fuel.
  - It does not reuse Breach, Brain Freeze or LED already in the graveyard, which is conservative.
- **Flare of Duplication** (`expand.rs:331-352`):
  - It is used only as the alternative cost (sacrifice a red creature) and targets only the ritual kinds, which are all instants or sorceries.
  - It is exclusive with the sacrifice of Culling the Weak and Infernal Plunge.
  - Birgi's mana is not counted when Birgi is the creature sacrificed.
  - It is off with Vexing Bauble in play.
  - Not checking "nontoken" is fine, because the engine has no red creature tokens.
- **Commander tax:** Rograkh's first cast is free; a recast costs 2 per earlier cast (`expand.rs:522,853-858`).
- **Consultation rule:** the cast needs a W_CS target in the library; W_CS is used only for Necropotence and the Breach pieces; the real `dig` fails when the named card is in the top six. I saw a good Consultation-for-Brain-Freeze into a T2 natural Breach in game 668.
- **Win recording:** a natural Breach win is recorded with `rec.breach` and dump bit 16.
- **Opposing interaction:** `resolves()` uses the necro column for bit 16, so removal on Rograkh does not stop a Breach. Correct.
- **Trace format:** the new `| pool=... gy=...` suffix on the `state:` line becomes one extra lib token, which both the Python and the Rust reader ignore. A "NATURAL BREACH:" line has no "WIN: ", so it is correctly not taken as a Griselbrand position.
- **Mulligans:** keep decisions see Breach lines through `find_best`.
- **tools/kinds.js costs and types:** BREACH {1}{R} enchantment, BFREEZE {1}{U} instant, BETRAYAL {1}{U}{B} sorcery, GRASP {1}{B}{B}, FLARE {1}{R}{R} instant, ROG a red creature.
- **Tests:** `cargo test --release --test test_breach` passes 6 of 6.

# research/30_engine_fixes: the queued engine and model fixes, a re-rank, and swap screens

2026-12-18. Lists are the simulated lists with the stand-ins (Peer into the Abyss for a held Demonic Consultation,
Yawgmoth's Will for a held Tainted Pact). "Full" = 4 stats seeds x 100k games, 10 trace seeds x 4000 games; "quick" = 1
stats seed x 100k, 5 trace seeds x 2000. Same seeds for every list, so differences are paired. Win rates in %, Necropotence
by the turn-cycle model (central) unless a row says otherwise. Progress log: `progress.md`.

## 1. Results in short (13:40)

**Best list unchanged: Poly-Reanimator + Tainted Pact** (`decks/custom/poly_rog_final_v3_pact.txt`) leads in the field,
with the Flare version level with it. The new model is harsher on every list (about 1.6-2.0 points lower, see section 3)
but the order of the lists barely moves. Poly-Reanimator + Ad Nauseam jumps up against Blue Farm here, because Ad
Nauseam is no longer scored as a polymorph that Otawara and Bowmasters can stop. **That row is overstated, and
research/34_ad_nauseam (run alongside this) supersedes it:** these runs still value a resolved Ad Nauseam at the old
on-the-spot 82% (Griselbrand-like draws). Paid in life card by card (research/34, `convert --adn-life`), it wins ~25%, and
the Ad Nauseam lists fall 1.1-1.9 points behind. Ad Nauseam earns no slot.

The re-rank was cut by the owner to the six most promising lists (older Hybrid versions, Poly + Necro, Pure Poly and the
earlier Poly-Reanimators were skipped). Protected Turn-2 is card for card the Poly-Reanimator and shares its row.

### Re-rank, full size (4 x 100k games, 10 traces), new engine and model, cycle central

Win rate of Poly-Reanimator + Tainted Pact, then every list as a difference from it (paired, points, ± one standard error):

| List | field_removal | 3farm_removal | 2farm_removal | 3farm |
|---|---|---|---|---|
| **Poly-Reanimator + Tainted Pact** (win rate) | **46.40** | 31.19 | 42.17 | 38.11 |
| + Flare (Luxury Suite → Flare) | +0.01 ± 0.05 | +0.06 ± 0.04 | +0.03 ± 0.05 | −0.01 ± 0.05 |
| Poly-Reanimator + Ad Nauseam (no Tainted Pact; overstated, see above) | −0.10 ± 0.03 | +0.48 ± 0.02 | +0.20 ± 0.03 | −0.20 ± 0.03 |
| Poly-Reanimator (= Protected Turn-2) | −0.17 ± 0.02 | −0.09 ± 0.01 | −0.15 ± 0.02 | −0.11 ± 0.02 |
| Hybrid | −1.09 ± 0.05 | −0.42 ± 0.04 | −0.86 ± 0.05 | −1.23 ± 0.05 |
| Hybrid, no depletion lands | −1.81 ± 0.05 | −0.81 ± 0.04 | −1.47 ± 0.05 | −1.91 ± 0.04 |

With the race before our turn (`--race-before`, with `--necro-cycle`): Poly-Reanimator + Tainted Pact 45.66 / 30.41 /
40.66; + Flare +0.00 / +0.06 / +0.02; + Ad Nauseam −0.07 / +0.50 / +0.26; Poly-Reanimator −0.16 / −0.09 / −0.14; Hybrid
−1.02 / −0.36 / −0.71; Hybrid no depletion −1.70 / −0.71 / −1.26 (field / 3farm_removal / 2farm_removal). Same order.
Files: `rank_central.txt`, `rank_central_diff.txt`, `rank_race.txt`, `rank_race_diff.txt`.

Before (research/28, old model), for comparison: Poly-Reanimator was −0.20 (field) / −0.12 behind + Tainted Pact (now
−0.17 / −0.09); the Hybrid −0.93 / −0.41 behind the Poly-Reanimator (now −0.92 / −0.33); + Ad Nauseam −0.49 / −0.25 behind
the Poly-Reanimator (now +0.07 / +0.57).

### Swap screens (rough 20k games, 2 traces; then quick 100k, 5 traces for the promising ones; all paired)

Quick-size confirmations (difference from the list's own quick base):

| Swap | field_removal | 3farm_removal | 2farm_removal |
|---|---|---|---|
| Hybrid: Scheming Symmetry → Flare of Duplication | **+0.33 ± 0.05** | **+0.26 ± 0.03** | +0.29 ± 0.05 |
| Hybrid: Scheming Symmetry → Spell Pierce / Dispel | +0.18 ± 0.05 | +0.06 ± 0.03 | +0.12 ± 0.04 |
| + Flare: Scheming Symmetry → Dispel | **+0.22 ± 0.06** | −0.02 ± 0.03 | +0.13 ± 0.05 |
| + Tainted Pact: Scheming Symmetry → Flare | +0.12 ± 0.07 | +0.06 ± 0.04 | +0.09 ± 0.06 |
| + Tainted Pact: Scheming Symmetry → Dispel | +0.09 ± 0.08 | −0.09 ± 0.05 | +0.01 ± 0.07 |
| + Tainted Pact: Ebon Stronghold → Ad Nauseam (overstated: 82% Ad Nauseam; research/34 −2.30 / −1.39) | −0.35 ± 0.07 | +0.33 ± 0.04 | −0.02 ± 0.06 |
| + Tainted Pact: Luxury Suite → Dispel | −0.10 ± 0.10 | −0.09 ± 0.06 | −0.10 ± 0.08 |

Rough only (negative or flat, not confirmed): Proteus Staff → Dispel −0.20 field (both v3 lists), Proteus Staff → Grim
Tutor −0.14, Mental Misstep → Dispel −0.18 / −0.32, Ricochet Trap → Dispel +0.03 (+ Tainted Pact) / −0.14 (+ Flare),
Symmetry → Force of Negation +0.06 / +0.00, Hybrid: Dispel → Flare −0.09 (Flare is better in Symmetry's slot), Ricochet
Trap → Spell Pierce −0.10, Mental Misstep → Spell Pierce −0.25, Symmetry → Force of Negation −0.00; Ebon Stronghold → Ad
Nauseam in + Flare −0.40 field / +0.31 3farm_removal, with Symmetry → Dispel too (+ Tainted Pact) −0.37 / +0.17. All in
`rough_diffs.txt`.

Reading:
- **Scheming Symmetry's slot is now the swap to make in the Hybrid** (Flare, +0.3 everywhere). In the two Poly lists
  replacing Symmetry is a field gain of +0.1 to +0.2 and level against Blue Farm. All of it hangs on how much Symmetry's
  free tutor helps an opponent (section 4.7): at the central 0.5 the swaps above; if the opponent always finds a free
  counter (bound 1) Symmetry costs another 0.9 (3farm_removal) to 1.4 (field) points, so every Symmetry swap gains about
  that much more; with no gift (the old model) about that much less, and Symmetry stays.
- **Ad Nauseam:** the typed model rightly lets it through Otawara, Bowmasters and removal (which the old tables, where it
  counted as a polymorph, could not see; +0.85 in 3farm_removal, section 3), but its value once resolved was still the old
  82%. With research/34's life-paid value (~25%) it loses clearly in every pod. No slot.
- Protection for speed still loses (Mental Misstep, Proteus Staff, Luxury Suite for Dispel): tutors can now fetch
  protection, so extra protection cards are worth less than before.

New lists (both pass the owner's deck rules: 100 cards with the commanders, U/B/R, no creature but Griselbrand, no banned
land; one swap each, no core card touched; Breach / LED / Brain Freeze, Mnemonic Betrayal, Praetor's Grasp and the rituals
kept):
- `decks/custom/poly_rog_final_flare.txt`: Hybrid with Scheming Symmetry → Flare of Duplication.
- `decks/custom/poly_rog_final_v3_pact_flare_dispel.txt`: Poly-Reanimator + Tainted Pact + Flare with Scheming Symmetry →
  Dispel. A candidate only: it depends on the Symmetry ruling (open question 1). Simulated as `lists/CPb_a.txt`.

## 2. Default unchanged

With every new flag off (the default), these are byte-identical to the binaries of before (kept in the scratchpad):
optimize stats dump and JSON (Poly-Reanimator + Tainted Pact, 20k games, seed 101), run.exe
trace (600 games, with win weights and mulligan values), optimize rescore against the field pod, optimize weights, scenarios
(the Blue Farm pods against research/20_adversarial/pods_otacost, the field pods against research/28_field/pods), cycle
tables against research/21_exploration/cycle, rate tables and `--diff` (Poly-Reanimator, + Tainted Pact, Hybrid; also
with `--race-before`), and convert `--with-necro` on a Hybrid trace. The research/28 pipeline run through the new
binaries with everything off (step A0 below) gives 33.09 / 44.23 / 47.92 for + Tainted Pact (rough), against 33.12 /
44.26 / 47.94 at full size in research/28.

Tests: root crate 68 pass (new: tests/test_engine30.rs 6 tests, optimize's typed-model unit tests), after/ 50 pass (new:
after/tests/typed30.rs, after/tests/necro30.rs; audit17_api and field28 updated for the new class). The last runs were
built in a scratch target folder so the release binaries in use were not touched; logs `cargo_test_root2.txt`,
`cargo_test_after2.txt`.

## 3. What each fix moved (rough, paired, + Tainted Pact; Hybrid in brackets)

| Step | field_removal | 3farm_removal | 2farm_removal |
|---|---|---|---|
| A0 → A1: tutors may fetch protection | +1.15 ± 0.09 (+0.75) | +0.96 ± 0.06 (+0.71) | +1.17 ± 0.08 (+0.80) |
| A1 → A2: typed opponents (Otawara, Bowmasters, Agent, Lavinia, Dispel, Symmetry, Ad Nauseam's class) | −2.60 (−2.50) | −2.72 (−2.60) | −3.10 (−2.97) |
| A2 → A3: Bowmasters cap on Griselbrand, Ad Nauseam's own values, Necropotence routes | −0.13 (+0.03) | −0.19 (−0.08) | −0.20 (−0.05) |
| total | −1.58 ± 0.09 (−1.72) | −1.95 ± 0.06 (−1.97) | −2.13 ± 0.08 (−2.22) |

- Tutors fetching protection is worth about a point to every list (more to the Poly lists, which run more tutors).
  Switched off on its own (`--tutorProt false`, + Tainted Pact): −0.81 / −1.06 (3farm_removal / field).
- The typed model takes 2.2-3.1 points: Otawara now beats every protection but Swat and Redirect Lightning, Defense Grid no
  longer stops it, Lavinia and Opposition Agent are new. It hits all lists alike (the Hybrid − Poly gap moves by 0.1),
  except Ad Nauseam: Poly-Reanimator + Ad Nauseam − Poly-Reanimator goes from −0.32 (A1) to +0.53 (A2) in 3farm_removal.
- The Bowmasters cap costs ~0.15-0.2 in the removal pods (nothing in 3farm, which has no Bowmasters).
- The Necropotence routes to Griselbrand raise the Hybrid's Necropotence conversion from 51.7% to 53.7%, but the rate
  barely moves (−0.08 to +0.10 with the cap): the turn-cycle model's Necropotence value is mostly decided by the race.
- Scheming Symmetry's gift: at bound 1 instead of 0.5, + Tainted Pact loses 0.90 (3farm_removal) / 1.39 (field).

## 4. Engine and model changes in detail

Every change sits behind a flag; with the flags off every output is byte-identical to the binaries of before (section
"Default unchanged"). The research/30 pipeline (`pipe30.py`, `run30.sh`) turns them all on.

### 1. Tutors may fetch protection (engine, `--tutorProt true`)

When a win attempt is assured and a tutor (Demonic, Vampiric, Imperial Seal, Mystical, Personal, Scheming Symmetry,
Wishclaw, ...) is still spare in hand at the win check, it may fetch protection instead of sitting idle. Each protection
card still in the library (Pact of Negation, Force of Will, Deflecting Swat, Fierce Guardianship, Misdirection, Daze,
Disrupting Shoal, Commandeer, Mental Misstep, Force of Negation, Redirect Lightning, red blasts, one-mana counters, An Offer
You Can't Refuse, Flare of Duplication, Defense Grid) is tried in the tutor's place; the attempt's protection is scored by
the after/ value of the attempt (the win-weights table: `ww.value(class, turn, protection)`), and the best is kept
(without a table: the protection level, then the number of pieces). The tutor is then bound to that card, so the line
really casts the tutor and the card. The tutor's own cost is already paid in the line; the fetched card is checked by the
same rule as protection drawn naturally (the mana left after the line, a blue card to pitch to Force of Will). The planner's
tie-break between lines also counts protection a tutor in hand could fetch. Not done: the Breach line (its tutors are all
spent on the combo) and tutoring for protection on a turn with no attempt (the engine never holds a tutor for a later
turn).

Two new card kinds come with it (`--splitKinds true`; off, they fold back into their old kinds): Redirect Lightning (was a
red blast; it is now also an answer to Otawara and to Bowmasters' trigger) and Scheming Symmetry (was Imperial Seal; now
it can be costed, see 7).

### 2. Orcish Bowmasters caps Griselbrand (model)

An opposing Bowmasters in play pings face for every card we draw: Griselbrand gets two activations (14 cards). The
after/ conversion now also scores every Griselbrand position with two activations (`convert --gris2`); the optimiser
writes, per game, the chance the attempt resolved but under a Bowmasters (`<dump>.bow`), and `rate` scores that share with
the two-activation values. Necropotence and Ad Nauseam lines are not capped.

### 3. Which protection answers what (model, `optimize --typed true`, pods `scenarios --typed`)

The pod tables now count, by attempt class and turn, the expected Otawara activations, Bowmasters cast in response,
Bowmasters held for a reanimated Griselbrand, Opposition Agents and Dispels (and Lavinia's share, see 6), and the
optimiser fights each one with the right cards:
- Otawara (channel, returns Griselbrand or Rograkh): only Deflecting Swat or Redirect Lightning answers it. Defense Grid
  does not.
- Bowmasters flashed in: Force of Will, Pact of Negation or Daze counter it cleanly; Swat or Redirect Lightning redirect
  its trigger (Griselbrand resolves, but the Orc stays: capped, see 2); Defense Grid taxes it like any other spell.
- A Bowmasters held until Griselbrand is reanimated must be countered by a Force of Will or Pact left over, else capped.
- Redirect Lightning used on Otawara or Bowmasters is a cheap answer and is exposed to the opponents' Mental Misstep like
  the others.

### 4. Ad Nauseam has its own class (model)

Ad Nauseam attempts are class 13 (`cls_adn`) in the optimiser's word and in the pod tables (rule like Beseech → Necropotence:
an instant at end of turn, all five protection kinds count), and get their own after/ values (`convert --adn-own`: the
Ad Nauseam positions are tallied apart and no longer mixed into Griselbrand's).

### 5. Necropotence's big turn may go to Griselbrand (after/, `convert --necro-gris`)

The Necropotence model's big turn (main phase) may now cast a polymorph on Rograkh (Polymorph, Transmogrify, Reality
Scramble, Chaos Mutation, Divergent Transformations) or Entomb plus a reanimation spell (Reanimate, Animate Dead, Exhume,
Shallow Grave, Goryo's Vengeance, Necromancy), then win with the cards Griselbrand draws (up to five activations, as life
allows after Necropotence and the fetches). The route's cards are kept among the seven at the cleanup. Hybrid (research/21
trace): Necropotence conversion 51.70% → 53.73%.

### 6. Opposition Agent, Lavinia and Dispel in the opponents' model

- Opposition Agent (from the opponents' turn 2): only when we searched our library on the attempt turn (a tutor, fetch
  land, Entomb, Beseech); it is answered by Force of Will, Pact or Daze, else the attempt fails.
- Lavinia, Azorius Renegade (on the battlefield from the opponents' turn 2 with the observed share): an attempt is blocked
  if we cast a spell for free that turn or if its mana value is above our land count; otherwise it strips our free
  protection (Force of Will's alternative cost, Pact, Fierce, Swat, Daze, Misdirection, Shoal...). Not counterable by us.
- Dispel: a second free-ish counter in the opponents' hands, paid against instants (Ad Nauseam, Divergent Transformations),
  else only added when the seat already has a counter.

### 7. Scheming Symmetry gives an opponent a tutor (model, `--symGift g`)

The engine still plays Symmetry as a one-mana tutor (its card on top next draw). The model now charges for the
opponent's tutor: when Symmetry was cast before the attempt turn, the attempt is scored as (1 − g) × normal + g × with one
extra free counterspell for the opponents. Central g = 0.5 (the opponent usually takes a counter or a win piece); g = 1 is
the bound.

## 5. Choices made without the owner (conservative, flagged)

- **Bowmasters' cap is generous to us:** after two activations Griselbrand's position is scored as if the 14 pings and the
  Orc army did not matter (stuck positions keep the stuck value).
- **Bowmasters only in the removal pods** (3farm_removal, 2farm_removal, field_removal): the pods without removal have no
  Bowmasters. A Bowmasters the opponents cast on their own turn (in play before our attempt) is not modelled.
- **Opposition Agent** from the opponents' turn 2 only, and only when we searched our library on the attempt turn.
- **Lavinia** is out from the opponents' turn 2 with the observed share and cannot be removed or countered by us. It is
  conservative in one more way: Lavinia also counters the *other* opponents' free counterspells, which the model ignores.
- **Dispel** (opponents'): paid against instants (Ad Nauseam, Divergent Transformations), otherwise only added to a seat
  that already holds a counter.
- **Scheming Symmetry**: central g = 0.5, bound g = 1 (an opponent always finds one more free counterspell).
- **Ad Nauseam's class** reuses the Beseech → Necropotence rule (an instant at the end of the turn, all five protection
  kinds count); its mana value against Lavinia is taken as 4 (5 really; the same result, since our land count is capped at
  3 in the word).
- **The win-weights tables were not regenerated**: they are untyped, so when tutors choose protection their tie between
  Pact of Negation, Force of Will and Swat falls to Pact (first in order). In the traces tutors fetched Pact of Negation
  every time. A typed table would make them pick Swat when Otawara is the threat.
- Proteus Staff already in play and uncounterable attempts keep the tables of before (untyped).
- The Necropotence routes to Griselbrand are main-phase only, and the route's cards are kept at the cleanup with
  hindsight of the route (slightly optimistic).
- Not done: tutoring for protection on the Breach line, and holding a tutor on a turn with no attempt.
- The rough screens ran beside the research/32 job; results are deterministic by seed, so this only changed their speed.

## 6. Open questions for the owner

1. **Scheming Symmetry's tutor for an opponent.** What does a cEDH opponent take with it, and when? The verdict on every
   Symmetry swap turns on it: at 0.5 (central) Symmetry → Flare (Hybrid) is +0.3 and Symmetry → Dispel (Poly lists) is
   +0.1 to +0.2 in the field; if the opponent always takes a free counterspell, each is ~1 point better still; if the
   opponent's card rarely matters to our attempt, Symmetry should stay.
2. (Settled by research/34, not here: Ad Nauseam earns no slot once the life it costs is counted. The typed model's
   protection rules for Ad Nauseam (section 4.4) should be combined with research/34's `--adn-life` value if it is ever
   looked at again.)
3. Should tutors be allowed to fetch protection on the Breach line, and to be held for a later turn?
4. Is a Bowmasters cast on the opponents' own turn (already in play at our attempt) common enough to model?

## 7. Files

- Scripts: `pipe30.py` (research/21's pipe.py with the fixes; env ENGINE30=0 / TYPED=0 / CONV30=0 switch the parts off;
  STATS_GAMES / TRACE_N / TRACE_GAMES and OPT / RUN / AFTER as research/21's), `run30.sh` (full and quick runs),
  `full30.sh` (the re-rank; cut by the owner after six lists: `runs/full/N4a` is incomplete, ignore it), `job30.sh` +
  `pool30.sh` + `jobs30.txt` (rough runs four at a time), `jobq30.sh` + `poolq30*.sh` + `jobsq30*.txt` (quick
  confirmations), `rough30*.sh` / `screen30.sh` / `ablate30.sh` (first versions, stopped; kept for the record).
- Pod tables: `pods/` (`rogsim-after scenarios --otawara --otawara-cost --typed`, the field pods with `--field`).
- Runs: `runs/full` (re-rank), `runs/quick` (quick confirmations, Q_*), `runs_rough/quick` (rough screens R_*, ablation
  R_A0/A1/A2_*), `runs_test` (the first test run; scratch).
- Lists: `lists/` (TPa_a..j, CPb_a..f, NF_a..f; the swaps are in each file's first line).
- Tables: `rank_*.txt`, `rough_table.txt`, `rough_diffs.txt`, `ablation_rough.txt`. Logs: `logs/`, `*.log`.

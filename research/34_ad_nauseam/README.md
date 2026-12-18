# research/34: does an Ad Nauseam attempt actually win, given the life it costs? (rough, 2026-12-18)

Owner's point: Ad Nauseam costs life card by card (each card's mana value), and the model valued it like Griselbrand
(7 cards for 7 life, up to five blocks). Quick and dirty by request: one stopping rule, rough screens only.

## The model (after/src/adn.rs, `convert --adn-life`, used with `--adn-own`)

- **Position:** the engine's Ad Nauseam attempt (main phase, five mana paid; `left` = floating mana beyond five, the land
  drop if unused, as the after model always took it). Griselbrand stays in the library (8 life if revealed). Rograkh in
  play is the one body to sacrifice (Culling the Weak, Diabolic Intent); without him none.
- **Life:** 40 minus what was paid that turn and before (the Griselbrand model's `loss`: fetches, Vampiric Tutor 2,
  Imperial Seal 2, shock lands 2, pain lands / City of Brass / Mana Confluence / Ancient Tomb via `land_life`).
- **Reveals:** one card at a time from the sampled (shuffled) library, losing its mana value (data/cards.json).
- **Stopping rule (cautious):** stop when the hand wins, or when life <= the highest mana value left in the library + 1
  (`--adn-margin`, default 1), or when the library is empty. With Griselbrand in the library that means stopping at 9 life
  or below. The "aggressive" variant was cut (scope).
- **Win check:** the after model's `wins_xc` (Breach + Lion's Eye Diamond + Brain Freeze with a finisher; Praetor's Grasp on
  an opponent's Oracle + Consultation / Pact; hand tutors; rituals, Moxen, Petal, an unused land drop), with
  - top-of-library tutors (Vampiric, Imperial Seal, Mystical, Personal, Symmetry) worth nothing: what they find cannot be
    drawn after Ad Nauseam (`tops` = 0);
  - **plus the owner's rule of thumb** (`led_loop`): with Breach castable and the Diamond in hand, the Diamond is cracked and
    escaped again for three graveyard cards each time; Ad Nauseam's hand, discarded by the Diamond, is the fuel. So any way
    to Brain Freeze (a hand tutor, Grasp, Entomb) plus a finisher in hand or library wins. `wins_xc` counts one crack only
    (a1 = a0 + 3): right without Breach, too strict with it. **The owner's rule is right; the model was too strict.** It
    matters little here (24.4% -> 25.8% on the first trace) because the binding limit is mana to cast Breach at all.
- No Griselbrand, no Necropotence, no Borne Upon a Wind / Final Fortune. Opposing Bowmasters irrelevant (no draws). A loss
  is valued as short (0.35), as `--adn-fix` did: nothing stays to draw again next turn.
- Off: convert is byte-identical to the old binary (checked with and without `--adn-own --gris2` on a P8d trace).
- Tests: after/tests/adn34.rs (zero-cost reveals stop on the winning card; the rule-of-thumb hand wins where `wins_xc`
  alone says no; the cautious rule stops at 9 life with Griselbrand in the library and never goes below the margin).
  Whole after/ suite passes.

## Results

Rough screens (research/rough/rough.sh: 20,000 stats games, 2 trace seeds; `--tutorProt true --wordExtra true` so the dumps
carry Ad Nauseam's class 13; same seeds, paired). Old scoring = pipe.py's convert (Ad Nauseam positions inside the Griselbrand
tally); research/30 = `--adn-own` (own tally, still 7-for-7); new = `--adn-own --adn-life`. The new scoring reuses the same
games (reconv.sh regenerates the identical traces; checked).

**What an Ad Nauseam attempt does (new model, pooled over both lists, ~280 positions each):**

| | T1 | T2 | T3 | all |
|---|---|---|---|---|
| wins on the spot, Poly-Reanimator + Ad Nauseam | 19.6% | 23.4% | 29.3% | **24.4%** |
| wins on the spot, Pact list + Ad Nauseam | 20.4% | 25.7% | 29.5% | **25.6%** |
| (old 7-for-7 model, same positions: Poly-Reanimator + Ad Nauseam / Pact list) | | | | 81.6% / 77.9% |

Poly-Reanimator + Ad Nauseam (Pact list similar): stops for life 78% (72%), library empty 0% (4.5%, after Tainted Pact),
cards revealed 20.4 (19.6), life left 9.2 (10.2), **pieces there but no win 46% (47%)**. The cause is mana: the engine casts
Ad Nauseam with exactly five mana and its land drop used in ~60% of attempts (76 of 128 on the first trace), so after it
resolves only free mana (Petal, Moxen, the Diamond after Breach) can start anything.

**Win rates (points):**

| list | scoring | 3farm_removal | 2farm_removal | field_removal |
|---|---|---|---|---|
| Poly-Reanimator | - | 33.98 | 45.27 | 48.90 |
| Poly-Reanimator + Ad Nauseam | old | 33.69 | 44.81 | 48.39 |
| | research/30 | 33.69 | 44.81 | 48.39 |
| | new | 32.86 | 43.58 | 47.01 |
| Poly-Reanimator + Tainted Pact | - | 34.10 | 45.48 | 49.14 |
| Poly-Reanimator + Tainted Pact, Ebon Stronghold -> Ad Nauseam | old | 33.50 | 44.57 | 48.14 |
| | research/30 | 33.50 | 44.57 | 48.14 |
| | new | 32.71 | 43.40 | 46.84 |

Paired differences, Ad Nauseam list minus its base (+/- one standard error):

| | 3farm_removal | 2farm_removal | field_removal |
|---|---|---|---|
| Poly-Reanimator + Ad Nauseam, old | -0.29 +/- 0.06 | -0.46 +/- 0.07 | -0.52 +/- 0.08 |
| Poly-Reanimator + Ad Nauseam, new | **-1.12 +/- 0.06** | -1.70 +/- 0.07 | **-1.89 +/- 0.07** |
| Pact list + Ad Nauseam, old | -0.60 +/- 0.06 | -0.91 +/- 0.08 | -1.00 +/- 0.08 |
| Pact list + Ad Nauseam, new | **-1.39 +/- 0.07** | -2.08 +/- 0.09 | **-2.30 +/- 0.09** |

research/30's `--adn-own` (own tally, still 7-for-7) equals the old scoring to 0.01. New minus old scoring on the same games: -0.84 / -1.23 / -1.37 (Poly-Reanimator + Ad Nauseam), -0.78 / -1.16 / -1.30
(Pact list) on 3farm_removal / 2farm_removal / field_removal.

## Verdict

**Ad Nauseam does not earn a slot.** It already lost under the old scoring (-0.3 to -1.0); counted card by card in life it
wins on the spot about a quarter of the time (against ~83% when valued like Griselbrand), and the swap costs 1.1-1.4 points
in the main pod and 1.9-2.3 on the field. Even a large error in the stopping rule cannot close that: the hands stop for
want of mana, not life.

## Not modelled / caveats

- When Ad Nauseam is cast: the engine casts it as soon as five mana are up, land drop often used. A player would hold the
  land drop or cast it with spare mana or at the end of the opponent's turn before ours (untap, land drop, draw). That would
  raise the on-the-spot rate (the 46% "pieces, no mana" share is the ceiling of that gain); not measured (scope cut). Even
  if all of it were won, the swap only gets back to roughly the old scoring, which was already negative.
- Mana colours are not checked (as everywhere in the after model). The aggressive stopping rule is not reported.
- "Pieces but no mana" hands are valued as short (0.35), not stuck; a stuck value would add at most ~0.2 x 46% of the
  Ad Nauseam share.
- Rough size only (2 trace seeds, ~280 Ad Nauseam positions per list); the differences are many standard errors wide.

Files: lists/TPa_adn.txt (mk.py --check OK), run34.sh, reconv.sh, progress.md. Runs: research/rough/runs/quick/A34_*.

## Follow-up: the Diamond escape loop in the shared win check (`convert --led-loop`)

Owner: fix it. `wins_xc` (after/src/rules.rs) now has, behind `--led-loop` (off: byte-identical, checked), an extra check
used only when the old one fails: Breach castable before the Diamond (a0), the Diamond in the pool and not exiled
(Necropotence's discard exiles: unchanged), Brain Freeze by any way; the Diamond is cracked `led_cracks` times, 1 + spare
fuel / 3. Fuel = the graveyard + the pool minus lands and artifacts (played for mana), Breach and Brain Freeze (the hand the
Diamond discards); `--led-fuel` (3) cards stay for the Brain Freeze loop, as the engine's `breach_fuel` (3 since research/17;
the "(6)" in its doc comment is the old value), and 3 more when a tutor or Grasp that fetched Brain Freeze is discarded and
escaped. With one crack it is the old condition, so nothing is counted twice. Tests: after/tests/ledloop34.rs (the
rule-of-thumb hand wins with fuel, not with one crack or too little fuel; the loop only adds wins). After/ suite passes.
Glue: run36.sh (target_t0 binaries, `--tutorProt true --caverns0 true`, rough), on = reconv.sh `--led-loop` on the same
traces (reproduced, checked).

| list | Griselbrand on the spot off -> on | 3farm_removal off / on | 2farm_removal | field_removal | on - off (paired) |
|---|---|---|---|---|---|
| Poly-Reanimator + Tainted Pact | 82.36 -> 82.44 | 34.16 / 34.17 | 45.52 / 45.53 | 49.16 / 49.18 | +0.01 / +0.02 / +0.02 (+/- 0.00) |
| Poly-Reanimator | 80.93 -> 81.03 | 34.05 / 34.06 | 45.32 / 45.34 | 48.93 / 48.95 | +0.01 / +0.02 / +0.02 |
| Pact + Flare | 82.36 -> 82.43 | 34.25 / 34.26 | 45.56 / 45.58 | 49.16 / 49.17 | +0.01 / +0.01 / +0.02 |
| Hybrid (Necropotence model 50.2% unchanged) | 83.68 -> 83.76 | 33.40 / 33.41 | 44.20 / 44.21 | 47.59 / 47.61 | +0.01 / +0.01 / +0.02 |

**The fix is right but worth about +0.01 to +0.02 points: the ranking does not move** (Pact list - Poly-Reanimator +0.11 /
+0.20 / +0.23 either way; Pact + Flare - Pact list +0.09 / +0.05 / 0.00; Hybrid - Pact list -0.76 / -1.32 / -1.57).
After Griselbrand the hand usually has mana to spare, so a second crack rarely decides; Ad Nauseam's limit is mana before
Breach, which the loop cannot supply.

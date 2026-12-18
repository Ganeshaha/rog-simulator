# Independent review of the win-rate study (2026-12-17)

The question: which 98 cards win most often against three Blue Farm decks, measured with more games than before, and
where the earlier conclusions are wrong or under-tested. Everything here uses the existing engine unchanged. The
after-Griselbrand rules run from a copy of `14_card_scan/convert_test.py` with the owner's Praetor's Grasp rule added.

## The answer in short

- **Recommended list: `recommended.txt`**, which is list A (`decks/custom/poly_rog_win_rate.txt`) with one swap:
  **Vexing Bauble -> Gamble**. It comes with one change in play: **never cast Demonic Consultation or Tainted Pact
  before the win attempt**. Keep them for after Griselbrand or Necropotence.
- Estimated win rate against three Blue Farm decks with removal: **31.3%** (± 0.03 from sampling), against 30.6% for A
  as it is. The full range under every judgment at its low or high value is **20.6% to 40.0%**. Two Blue Farm decks
  plus a passive deck: 41.4%. Three Blue Farm, counterspells only: 36.9%.
- **A beats B by 2.4 points only because of the value given to a resolved Necropotence.** The Necropotence model
  assumes nobody interferes during the turn cycle it needs. Discount that by 40%, the same discount the study already
  applies to a stuck Griselbrand, and the best A-type list and the best polymorph-only list tie (28.55 vs 28.56). With
  a 20% discount A still leads by 1.4. The A-over-B conclusion is **plausible but not robust**.
- **B's tutor cuts:** cutting Diabolic Intent was right (-0.21 if it is put back). Cutting Demonic Consultation was
  right *for the engine* and wrong for a careful player. The engine casts it before the attempt, and in about half of
  those casts it exiles Griselbrand. Held for after Griselbrand it is worth **+0.17** in B and **+0.32** in A.
- **Tendo Ice Bridge** (in B) is simulated as a full any-colour land (`RAINBOW`). It is the same kind of artefact as
  Crosis's Catacombs. Replacing it with Saprazzan Skerry costs nothing measurable (28.25 vs 28.25); Gamble in its
  slot gains +0.10.
- The owner's **Praetor's Grasp rule** (Grasp takes a missing Breach or Brain Freeze from an opponent's library) is
  used everywhere. It adds 0.05 to 0.14 points to every list and changes no ranking.

## 1. A and B measured again

Per list: `optimize stats` on 4 seeds x 100,000 games for each pod table (400,000 games), and 10 seeds x 4,000 traced
games for the after-Griselbrand model and the Necropotence model (40,000 games, 27,000 to 34,000 Griselbrand positions,
5 samples each). The standard error combines the spread over the stats seeds and over the trace seeds. Two lists are
measured on separate games, so the standard error of a difference is about 1.4 times the larger single one (about
0.06). Win rates are in percent; "res" is the chance an attempt resolves; "spot" is a resolved Griselbrand winning on
the spot; "Nmod" is `necro_model.py`'s value for this list.

| List | T1 | by T2 | by T3 | res by T3 | of which Necro | spot | Nmod | 3 Farm + removal | 2 Farm + removal | 3 Farm, counters only |
|---|---|---|---|---|---|---|---|---|---|---|
| A (as claimed: 30.4 / 40.0 / 35.8) | 8.2 | 86.4 | 90.8 | 32.6 | 11.1 | 81.6 | 59.5 | **30.64 ± 0.04** | 40.33 ± 0.05 | 36.00 ± 0.04 |
| B (as claimed: 28.1 / 38.1 / 34.8) | 6.4 | 78.7 | 86.0 | 26.1 | 0 | 78.6 | - | **28.25 ± 0.04** | 38.24 ± 0.05 | 34.93 ± 0.05 |

The earlier numbers reproduce. The small rises come from the Grasp rule (+0.13 each) and the Necropotence model's
59.5% here against the 58% used before. **The A-B gap of 2.4 points is real in the model** (about 40 standard errors).
Whether it is real at the table depends on the next table.

### What the gap rests on (main pod; every row changes one assumption)

| Assumption | Recommended (A + Gamble, tutors held) | B1 (best polymorph-only) | A | B | Recommended - B1 |
|---|---|---|---|---|---|
| central (Necropotence = model as written) | 31.28 | 28.56 | 30.64 | 28.25 | +2.72 |
| Necropotence x 0.8 | 29.91 | 28.56 | 29.31 | 28.25 | +1.36 |
| Necropotence x 0.6 | 28.55 | 28.56 | 27.98 | 28.25 | **-0.01** |
| Necropotence = 0.75 (old judgment) | 32.10 | 28.56 | 32.36 | 28.25 | +3.55 |
| stuck 0.40 / 0.70 | 30.78 / 31.78 | 27.96 / 29.16 | 30.16 / 31.12 | 27.57 / 28.92 | +2.82 / +2.62 |
| late 0.04 / 0.12 | 28.55 / 34.00 | 25.60 / 31.52 | 27.94 / 33.33 | 25.29 / 31.20 | +2.96 / +2.49 |
| after 0.90 | 30.38 | 27.50 | 29.76 | 27.22 | +2.89 |
| turn discount 1 / 0.9 / 0.7 (opponents may win first) | 28.85 | 26.39 | 28.33 | 26.14 | +2.46 |
| ... and Necropotence x 0.8 | 27.62 | 26.39 | 27.13 | 26.14 | +1.23 |
| all low, Necropotence x 0.6 | 24.39 | 23.86 | 23.86 | 23.48 | +0.52 |
| all high, Necropotence x 1 | 34.91 | 32.62 | 34.24 | 32.39 | +2.29 |

(`sens.txt`.) The stuck, short, late and after values and a time discount barely move the gap. The Necropotence value
moves it by about 1.3 points per 0.2 of factor. The break-even is near a factor of 0.6, a Necropotence worth about
0.38 to 0.40.

How large should the discount be? `calib.py` asks how often a stuck Griselbrand (judged at 0.55) wins next turn if
nobody interferes: 85% for A, 77% for B. So 0.55 already means a survival of about 0.65 to 0.72 through the turn
cycle. A resolved Necropotence also has to pass that whole cycle, sits at 1 life on the big turn, and the model lets it
use all ~35 cards on Final Fortune's turn (really seven are kept). A consistent factor is therefore about 0.65 to 0.7.
That leaves the recommended list ahead of B1 by roughly 0.3 to 0.7 points: **ahead, but by little, and on a
judgment.**

## 2. B's tutor cuts

B0 is B with Tendo Ice Bridge replaced by a real land (Saprazzan Skerry). "Held" means the card is a blank before the
attempt (a stand-in that is never cast: Peer into the Abyss for Consultation, Yawgmoth's Will for Tainted Pact) and the
real card afterwards. This is what a player who never risks Griselbrand to it would do.

| Variant (each a full pipeline run) | Cut for it | 3 Farm + removal | vs B0 | 2 Farm + removal | 3 Farm |
|---|---|---|---|---|---|
| B as it is (Tendo Ice Bridge) | | 28.25 | 0.00 | 38.24 | 34.93 |
| B0: Tendo -> Saprazzan Skerry | | 28.25 | | 38.26 | 34.95 |
| + Demonic Consultation, cast by the engine | Underground River | 28.21 | -0.04 | 38.15 | 34.85 |
| + Demonic Consultation, held | Underground River | 28.42 | **+0.17** | 38.54 | 35.20 |
| + Diabolic Intent | Rain of Filth | 28.04 | **-0.21** | 37.96 | 34.67 |
| + both, Consultation cast | River, Rain of Filth | 28.03 | -0.22 | 37.88 | 34.60 |
| + both, Consultation held | River, Rain of Filth | 28.21 | -0.04 | 38.23 | 34.92 |
| Gamble for Tendo (B0_gamble) | Tendo Ice Bridge | 28.35 | +0.10 | 38.43 | 35.10 |
| **B1: Gamble for Tendo, Consultation held** | Tendo, River | **28.56** | **+0.31** | 38.76 | 35.39 |
| B1 with Tainted Pact held too | | 28.50 | +0.25 | 38.68 | 35.32 |

Each of these is ± 0.04 to 0.05 alone, and ± about 0.06 against B0.

Why it splits (paired, 200,000 games, `search/B_packs_out.txt`, score with turn weights 1/1/1):
- Held Consultation costs 0.24 score before the attempt (one land fewer; about 0.19 win points). It returns about 0.36
  after Griselbrand: the on-the-spot rate goes from 78.8% to 81.7%, because the Oracle line (Grasp plus Consultation)
  no longer needs Lion's Eye Diamond.
- Cast by the engine, Consultation also costs 1.45 points of "attempt by turn 3". In a 5,000-game trace it was cast
  before the attempt 357 times, and **173 of those (48%) exiled Griselbrand**, killing every polymorph. That is 3.5%
  of all games. The planner values a Consultation line at 0.93 (the top-six risk only); it does not see the Griselbrand
  risk (`src/sim/plan.rs`, `plan_value`). That is why B's search cut it (`no_necro/climb.txt`: "Demonic Consultation
  -> Tendo Ice Bridge").
- Diabolic Intent loses on both sides. It is weaker than Rain of Filth before the attempt. After the attempt it
  competes with Burnt Offering for the one Griselbrand to sacrifice (the `NO_INTENT` rule), and Rain of Filth's mana
  is gone; on-the-spot falls to 78.0%.
- Tainted Pact is also costly in B (130 casts before the attempt, 32 of them lose the game outright). Holding it is
  neither better nor worse (-0.06 ± 0.06), so it can stay as the engine plays it.

**Verdict on point 4 of the brief:** the "search stops when the attempt resolves" bias is real but was not the main
reason for these cuts. The main reason is that the engine misplays Consultation. Intent was a correct cut on both
counts.

## 3. Improvements to A

`search/A_cuts_111.txt` (cuts with turn weights 1/1/1, Necropotence 0.65): the weakest cards are Vexing Bauble
(+0.20), Rain of Filth (+0.21), the one-mana counterspells and Wishclaw (+0.24). Burnt Offering (+0.02), Mox Opal
(+0.23) and Consultation (+0.17) look weak only because their value is after the attempt, or, for Consultation,
because of the misplay above. `search/A_adds_bauble.txt`: in Vexing Bauble's slot the best cards are Sandstone Needle
+0.29, Glimmervoid +0.27, Darkslick Shores / Morphic Pool +0.26, the one-mana counters +0.25, Gamble +0.24. All are
within 0.1 of Vexing Bauble on this score, so the whole pipeline decides.

| Variant of A (full pipeline) | 3 Farm + removal | vs A | 2 Farm + removal | 3 Farm | Nmod |
|---|---|---|---|---|---|
| A as it is | 30.64 ± 0.04 | | 40.33 | 36.00 | 59.5 |
| Consultation held | 30.96 ± 0.05 | +0.32 | 40.91 | 36.47 | 62.6 |
| Tainted Pact held | 30.69 ± 0.04 | +0.05 | 40.41 | 36.07 | 61.7 |
| both held | 31.11 ± 0.04 | +0.47 | 41.12 | 36.65 | 66.6 |
| both held, Vexing Bauble -> Darkslick Shores | 31.08 ± 0.03 | +0.44 | 41.15 | 36.64 | 66.1 |
| **both held, Vexing Bauble -> Gamble (recommended)** | **31.28 ± 0.03** | **+0.64** | **41.41** | **36.85** | 66.9 |

In A, Consultation cast before the attempt exiles Griselbrand 46% of the time (195 of 426 casts in 5,000 games). A
falls back on Necropotence, but the 40-odd cards exiled also weaken that line. Holding both tutors raises the
Necropotence model from 59.5% to 66.6%. That gain depends on the Necropotence value: with the factor at 0.6 the
held-both list is still +0.45 over A (28.43 vs 27.98), so it does not reverse. Gamble for Vexing Bauble is +0.17
(± 0.05) on top, and stays positive under every row of the table above (+0.08 to +0.18; the smallest is with a
time discount and Necropotence x 0.8). Gamble costs 0.26 points of turn-1 attempts and gains
turn 3, so a search weighted 1.5/1/0.1 would have rejected it. Its after-Griselbrand use as a tutor is not modelled,
so +0.17 is if anything low.

## 4. Where the method is biased

| Issue | Direction | Size | Status |
|---|---|---|---|
| Necropotence model: nobody interferes in the turn cycle; all ~35 cards usable on Final Fortune's turn (really 7); 1 life on the big turn not counted | for A | the whole A-B gap (section 1) | judgment; see the table |
| `necro_model.py` asks for 5 samples per game, but `convert_test.py`, which it executes, resets N to 1 | none | noise only | `conv.py` uses 5 |
| Engine casts Consultation before the attempt without seeing the Griselbrand risk; the planner values the line at 0.93 | against both lists, more against B | 3.5% of B's games with Consultation | measured with stand-ins (section 2) |
| Tendo Ice Bridge read from its text as a full any-colour land | for B | 0.00 here (a real land does as well) | replaced in B0 / B1 |
| Colours after Griselbrand not checked | for both, more for B | pessimistic test (Breach loop only with Lion's Eye Diamond or Lotus Petal, `LOOP=1`): on the spot A -3.0, B -6.0 points; Necropotence model 59 -> 53. About -1.0 win points for A, -0.9 for B | bound only; gap about the same |
| `LANDS` in the after-Griselbrand model leaves out Sandstone Needle, Dwarven Ruins, Glimmervoid | against B (and any list with them) | small: a land drop or one mana | noted, not changed |
| Search weights 1 / 1 / 0.1 with the win rate counting a turn-3 resolve almost fully (G_3 about 0.85) | against slower, sturdier cards (Gamble, tutors) | Gamble shows it | searches here use 1 / 1 / 1 |
| Search score ends at "resolves" | against post-Griselbrand cards | Consultation: about +0.36 hidden | whole pipeline used for every decision |
| "late" 0.08 per failed game, same for both lists | slightly for B (more failed games) | moves the gap by about ± 0.25 between 0.04 and 0.12 | in the table |
| Time: a turn-3 win counts as much as turn 1; opponents never win first | for the slower list | small; the gap holds with a 1 / 0.9 / 0.7 discount | in the table |

The `qhigh` / `qlow` pod tables (opponents keep mana open more or less often) are part of the range in section 5.
They move every list by about the same amount.

## 5. The recommended list

`recommended.txt`: A with Vexing Bauble -> Gamble. All other 97 cards and the commanders are as in
`decks/custom/poly_rog_win_rate.txt`. It respects every rule: Griselbrand is the only creature card, nothing in
`tools/poly_core.txt` is cut, no new land, and Gamble is now allowed. Play: Demonic Consultation and Tainted Pact stay
in hand until Griselbrand has resolved, or Necropotence has. (The simulated version is `lists/A2_gamble.txt`.)

| | 3 Farm + removal | 2 Farm + removal | 3 Farm, counters only |
|---|---|---|---|
| central | **31.3% ± 0.03** | 41.4% | 36.9% |
| Necropotence x 0.8 / x 0.6 | 29.9% / 28.6% | | |
| range (low: more mana open, every judgment low, Necropotence x 0.6; high: the reverse) | 20.6% to 40.0% | | |
| A as it is, same treatment | 30.6% (20.2% to 39.2%) | 40.3% | 36.0% |
| B1 (best polymorph-only: B with Tendo -> Gamble, Underground River -> Consultation held) | 28.6% (19.7% to 38.1%) | 38.8% | 35.4% |

If one believes a resolved Necropotence wins less than about 40% of the time at a real table, play B1
(`lists/B1.txt` with Demonic Consultation in place of the stand-in Peer into the Abyss, held for after Griselbrand).
At about 40% the two are equal.

## 6. The owner's two engine ideas (bounds from traces, `bounds.py`)

- **Hard-casting Griselbrand (eight mana):** an attempt is made with eight or more mana available in 0.1% (A) to
  0.2% (B) of games. Griselbrand is stuck in hand with no attempt by turn 3 in 0.6% (A) and 2.1% (B) of games. Only
  a fraction of those will ever see eight mana with BBBB, so the gain is below 0.1 point for A and at most about 0.2
  for B.
- **Natural Underworld Breach + Lion's Eye Diamond + Brain Freeze:** all three in the cards seen by turn 2 in 0.1% of
  games. Counting one tutor per missing piece regardless of mana, 1.8% (A) and 2.1% (B) of games have no attempt by
  turn 3 but could reach the three pieces. Even if every one of those were cast and resolved like a polymorph, that is
  0.5 to 0.7 points; realistically mana cuts it to a few tenths at most. It would help B a little more than A.

## What was not verified

- The real value of a resolved Necropotence. Everything about A against B rests on it, and it is a judgment.
- Colours after Griselbrand: only a pessimistic bound (section 4), not a real colour check.
- Play patterns the engine cannot express (for example "Consultation before the attempt only when naming
  Necropotence"). The stand-in runs are one bound and the engine's runs the other; the truth may be a little better
  than either.
- No new climb was run from scratch. Weak slots were found with `cuts` and filled from the candidate pools, so a
  two-card interaction that neither card shows alone could be missed.
- The pod model itself (`research/10_opponents`): taken as given.

## Files

| File | What |
|---|---|
| `recommended.txt` | the recommended 98 + 2 |
| `lists/` | every variant (written by `mklist.py`, each swap in its own line so paired shuffles stay aligned) |
| `runs/<label>/` | per list: `stats_<pod>_<seed>.json` (optimize stats), `conv_<seed>.json` / `convg_<seed>.json` (after-Griselbrand and Necropotence tallies without / with the Grasp rule) |
| `pipe.py` | the whole pipeline for one list (stats, traces, conversion; traces deleted afterwards) |
| `conv.py`, `convert_review.py` | the after-Griselbrand and Necropotence models as tallies; the copy of `convert_test.py` with `GRASP`, `STANDIN`, `LOOP` |
| `rate.py`, `final.py`, `sens.py` | win rate with standard error; the tables (`all.txt`, `final.txt`, `results.json`, `sens.txt`) |
| `calib.py` | how often a stuck Griselbrand wins next turn if unopposed |
| `bounds.py` | the bounds of section 6 |
| `search/` | cuts, adds and packs runs with their candidate lists |
| `run_all.sh` | every command, in order |

# research/25_win_weights: mulligans weighted by what an attempt adds to the win rate

2026-12-18, ~08:10-08:50. Owner's request: "adjust the weightings proportionally to how much it would help our winrate ... Mulls
can stop early though when it hits one". Change of scope during the work (owner, via the coordinator): "just picking the fastest
line is fine actually", so **in-game line choice is unchanged** (plan.rs untouched); V is used only to choose what to bottom
and when to stop mulliganing.

## 0. Results

Same pipeline, seeds and runs folder as research/21/23 (`research/21_exploration/pipe.py full`, `RUNS=research/21_exploration/runs`;
old = research/21's NF and P7a runs). Win rate %, Necropotence by the turn-cycle model (central), +/- 1 SE (`results.txt`).

| List | Mulligans | 3farm_removal | 2farm_removal | 3farm |
|---|---|---|---|---|
| NF | old | 29.27 | 39.12 | 34.68 |
| NF_ww1 | old keep rule, bottoming by V | 29.40 | 39.23 | 34.76 |
| **NF_ww** | **V: bottoming + optimal stopping** | **32.59** | **43.33** | **38.52** |
| P7a | old | 28.98 | 38.90 | 35.12 |
| P7a_ww1 | old keep rule, bottoming by V | 29.11 | 39.01 | 35.21 |
| **P7a_ww** | **V: bottoming + optimal stopping** | **33.00** | **44.08** | **39.64** |

Paired differences (main / 2farm / 3farm):

| Difference | cycle central | low | high | harsh | flat x1 | flat x0.65 |
|---|---|---|---|---|---|---|
| NF_ww - NF | **+3.33 +/- 0.04** / +4.20 / +3.84 | +3.30 | +3.36 | +3.42 | +3.21 | +3.50 |
| NF_ww1 - NF | +0.13 +/- 0.01 / +0.11 / +0.08 | | | | | |
| P7a_ww - P7a | **+4.03 +/- 0.03** / +5.18 / +4.52 | +4.03 | +4.03 | +4.03 | | |
| P7a_ww1 - P7a | +0.13 +/- 0.01 / +0.11 / +0.09 | | | | | |
| **P7a_ww - NF_ww** | **+0.41 +/- 0.04** / +0.75 / +1.11 | +0.32 | +0.54 | +0.80 | -0.26 | +0.85 |
| P7a - NF (before) | -0.29 +/- 0.04 / -0.23 / +0.44 | -0.41 | -0.13 | +0.19 | -1.07 | +0.33 |

Consistency (run.exe summaries, 100k games, `summ.py`):

| List | attempt T1 / by T2 / by T3 % | backup at attempt by T3, free / any % | free backup share of attempts T1 / T2 / T3 | kept 7 first / 7 free / 6 / 5 / 4 / 3 % | cards kept |
|---|---|---|---|---|---|
| NF | 8.1 / 83.9 / 89.6 | 21.8 / 29.6 | 18 / 26 / 15 | 34.0 / 22.2 / 14.8 / 9.5 / 5.0 / 14.5 | 5.93 |
| NF_ww | 7.2 / 67.4 / 91.1 | 35.3 / 44.8 | 21 / 37 / 49 | 19.5 / 17.2 / 24.9 / 18.5 / 9.0 / 10.8 | 5.68 |
| P7a | 6.6 / 78.3 / 85.3 | 20.2 / 27.4 | 14 / 26 / 14 | 30.6 / 21.1 / 15.2 / 9.5 / 4.4 / 19.1 | 5.76 |
| P7a_ww | 6.0 / 62.8 / 90.2 | 35.3 / 44.4 | 17 / 37 / 48 | 17.1 / 19.9 / 26.7 / 18.2 / 7.5 / 10.5 | 5.72 |

Where the gain comes from (`turns.py`, main pod, worth points by the attempt's turn; share of games in brackets):

| List | T1 | T2 | T3 | no attempt | total |
|---|---|---|---|---|---|
| NF | 3.28 (8.0 %) | 24.10 (76.1 %) | 1.05 (5.5 %) | 0.83 (10.4 %) | 29.27 |
| NF_ww | 3.06 (7.0 %) | 21.72 (60.4 %) | 7.25 (23.6 %) | 0.71 (8.9 %) | 32.74* |

\* with NF's after-values; rate's own conversions give 32.59.

**Answers:**
- **Bottoming by V alone is worth +0.13** (both lists): small, real (SE 0.01).
- **The optimal-stopping rule is worth +3.2 to +3.9 more.** It keeps fewer bare seven-card hands (19.5 % against 34.0 %), more
  sixes and fives, and fewer forced threes (10.8 % against 14.5 %); attempts by turn 2 fall from 84 % to 67 %, by turn 3 rise to
  91 %, and the share of attempts with backup goes from 30 % to 45 %. In the model, a bare turn-2 polymorph resolves only about
  16 % of the time against three Blue Farm with removal, so a protected hand that is a turn slower, or a fresh hand, is worth
  more.
- **The turn-3 caveat (CONTEXT section 12) does not undo it:** the per-turn attempt tables leave out Fierce Guardianship and
  Deflecting Swat and so overrate turn-3 attempts. NF_ww stays ahead of NF unless turn-3 resolve chances are cut to x0.27 of
  the table (P7a: x0.26).
- **The Necropotence verdict flips under the new mulligans:** P7a_ww beats NF_ww by 0.41 +/- 0.04 (central; +0.32 to +0.80
  over low / high / harsh; flat x1 still favours NF by 0.26). It is not robust to the same caveat: P7a_ww relies more on
  turn 3 (27 % of games), and the two tie if turn-3 resolve chances are x0.66 of the table. Treat it as close, leaning towards
  the list without Necropotence.
- **The owner's guess ("turn 1 less, turn 2 more, turn 2 with protection most") is half right.** By the tables, earlier is
  always better at equal protection, and turn 1 bare beats turn 2 with one paid counter or Daze; turn 2 with a free counter
  beats turn 1 bare. See section 1.

**Default:** the new mulligans (wwMull 2) are now the default of the binaries run, optimize and lab, with the table
`research/25_win_weights/ww_3farm_removal.json`. `--winWeights false` gives the old mulligans byte for byte. `Cfg::default()`
in the library is unchanged (no weights), so library tests and callers keep the old rule unless they set it.

## 1. V, the value of an attempt

    V(attempt) = P(resolve | class, turn, protection) x P(win | resolved, class, turn) + (1 - P(resolve)) x late

exactly the per-game worth `rogsim-after rate` gives (after/src/rate.rs `worth`), so the mulligan maximises the pipeline's own
number. Nothing is invented:

- P(resolve) for every (uncounterable or not, attempt class, turn 1-3, protection cell) is what `optimize stats` gives that
  attempt with `research/20_adversarial/pods_otacost/scn_3farm_removal.json` (the 13 attempt classes, the warned-Staff model,
  the `fight` / `stand` rule). The protection cell is the optimiser's encoding: free / dear counters 0-3, one-mana counters
  and red blasts 0-2, Misstep, Daze, Bauble, Defense Grid / Flail.
- P(win | resolved): Griselbrand G_t = wins on the spot x 0.95 + stuck x 0.55 + short x 0.35 from the list's conversions
  (NF: 0.852 / 0.882 / 0.888 on turns 1 / 2 / 3); Necropotence by the turn-cycle model, central (NF: 0.405 / 0.437 / 0.377);
  the natural Breach 0.95; late 0.08.
- Risky tutors in the line are discounted as plan_value does (Consultation x0.93, Tainted Pact in a polymorph list x0.75,
  Gamble (h-1)/h), the failure counted as late.

V, main pod, NF's values (`optimize weights` prints it; "1 free" = Force of Will, "2 free" = Force + Pact):

| Polymorph | none | 1-mana | Daze | Misstep | 1 free | 1 free + 1-mana | 2 free |
|---|---|---|---|---|---|---|---|
| turn 1 | 0.408 | 0.650 | 0.620 | 0.463 | 0.691 | 0.794 | 0.812 |
| turn 2 | 0.206 | 0.402 | 0.390 | 0.308 | 0.451 | 0.633 | 0.678 |
| turn 3 | 0.128 | 0.238 | 0.238 | 0.188 | 0.275 | 0.435 | 0.489 |

| Necropotence | none | 1-mana | Daze | Misstep | 1 free | 1 free + 1-mana | 2 free |
|---|---|---|---|---|---|---|---|
| turn 1 | 0.249 | 0.345 | 0.333 | 0.264 | 0.361 | 0.392 | 0.397 |
| turn 2 | 0.205 | 0.313 | 0.306 | 0.245 | 0.340 | 0.396 | 0.409 |
| turn 3 | 0.153 | 0.233 | 0.234 | 0.181 | 0.260 | 0.315 | 0.334 |

Transmogrify is 0.01-0.05 above Polymorph; Reanimate and the other reanimation spells (no removal on Rograkh) are higher
from turn 2 (turn 2 bare 0.279, with a one-mana counter 0.565).

**A kept hand's V** is V of the line the game will play from it (`find_best` as in the game, the protection tie-break on),
with the attempt's protection as the planner computes it (mana left, a blue card to pitch, Rograkh in play, an Island for
Daze). The draws before the attempt are unknown, so their chance of bringing a free counterspell is added: d = (turn - 1) +
0.75 draws (the turn-1 draw unless we start), each a free piece of kind k with the library's share of k, gain counted per kind.
Paid protection from draws is left out (its mana is not known): V of later hands is still a little low. Only the library's
contents are used, never its order; the first two draws never affect the decision (owner's rule).

## 2. The mulligan rule

- **Bottoming:** of the C(7, n) keeps, the one whose line has the highest V; ties by the order of before (risk, real win,
  turn, no Griselbrand, card priorities). Griselbrand in a subset leaves it only its Necropotence lines, as before.
- **Stopping (optimal):** after L mulligans, keep the best subset when its V >= M[L + 1], the expected V of mulliganing again;
  at the floor (3 cards) any hand is kept (by V, else card priorities). M is simulated for the list: M[floor] = E[V of the best
  keep of a random seven], M[L] = E[max(V of the best keep, M[L + 1])], with Serum Powder (`--powderLondon`) redrawing a hand
  that is not kept; 8,000 random sevens a level, a fixed seed, so every run of a list uses the same numbers (2 s). NF:
  M = 0.327 / 0.303 / 0.273 / 0.224 / 0.161 / 0.102 for L = 0..5 (keep 7, 7, 6, 5, 4, 3); P7a: 0.337 / 0.310 / 0.276 / 0.221 /
  0.150 / 0.092. So the first seven is kept at V >= 0.303, the free-mulligan seven at 0.273, six at 0.224, five at 0.161, four
  at 0.102. "Stop early when it hits one" holds: a hand is kept as soon as it is worth what a fresh one would be on average.
- **Owner's rules kept:** a hand with Griselbrand is mulliganed unless it can cast Necropotence instead (its subsets with him
  have only Necropotence lines; tested); from keep 6 on he can go to the bottom (tested); the first two draws never affect the
  decision (only expectations over the library's contents).
- `--wwMull 1` keeps the old keep rule (any sure line by keepTurn) and only bottoms by V (the +0.13 row).

## 3. Engine changes, switches and tests

| Change | Where | Switch |
|---|---|---|
| V table: load, class, protection cell, line value | `src/sim/ww.rs` (new); `attempt_class_of` and `prot_cell` moved there from optimize.rs, unchanged | `--winWeights <file>` / `false` |
| table generator | `src/bin/optimize.rs`, mode `weights --resist <pod> --after <values> --pod 3farm_removal --out <file>` | |
| after-attempt values of a list | `after/src/rate.rs` `values_json`, `after/src/main.rs` | `rogsim-after rate ... --values FILE` |
| mulligans by V, optimal stopping, thresholds | `src/sim/game.rs`: `hand_value`, `best_keep_v`, `decide_v`, `mull_values_for` | `--wwMull 1|2` (2), `--mullValues v0,...` (else simulated), `--mullHands 8000` |
| thresholds of a list | `optimize mull --deck <list> [engine options]` | |
| default on in the binaries | `sim::default_win_weights` in run.rs, optimize.rs, lab.rs | `--winWeights false` |
| keep log line carries V | game.rs `run` | |

Checks: `--winWeights false` reproduces research/21's NF stats dump byte for byte (seed 101, 100k games); the default run
reproduces NF_ww's dump byte for byte. Tests (`tests/test_win_weights.rs`, 6): the table loads and adding any protection
component never lowers P(resolve) (every class, turn, cell); earlier is better at equal protection and turn 2 with free counters
beats turn 1 bare (Polymorph, Transmogrify, Animate Dead, Necropotence); V = r x after + (1 - r) x late; the stopping rule
(mulligan when M is higher, keep when lower, ties keep, always keep at the floor, thresholds non-increasing); the Griselbrand
rules; bottoming keeps Pact of Negation over a land (V 0.05+ higher). `tests/test_lab.rs` now compares the lab with the engine
under the same default. `cargo test --release`: root 51 pass (`cargo_test_root.txt`), after/ 41 pass (`cargo_test_after.txt`).

The new mulligans cost about twice the time per game (100k games: 23 s against 12 s on 24 threads).

## 4. Caveats and open

- **Turn-3 attempts are overrated by the attempt tables** (no Fierce / Swat for the opponents, per-turn tables blind to earlier
  turns). The policy gain survives any cut down to x0.27; the Necropotence verdict flips back below x0.66.
- The V of a hand is a planner estimate (no draws except the free-protection expectation); M is on the same scale, so the
  comparison is like with like, but hands that improve with draws (mana, paid protection) are slightly undervalued.
- The V table is built from NF's after-values for every list unless a list's own table is given (P7a got its own; the two
  differ by < 0.01).
- The table is for the main pod (3farm_removal); the other pods are scored with the same mulligans.
- In-game line choice is still "fastest line" (owner). A turn-2 hand that is kept still attempts as early as it can.

## 5. Files

`README.md`, `progress.md`; `ww_3farm_removal.json` (the default table, NF's values), `ww_P7a_3farm_removal.json`;
`after_NF.json`, `after_P7a.json` (after-attempt values); `results.txt` (all rates and differences); `run.sh`, `all.sh`
(glue), `*.out`; `summ.py`, `turns.py` (throwaway tallies, no model); `cargo_test_*.txt`. Runs: `research/21_exploration/runs/full/
{NF_ww, NF_ww1, P7a_ww, P7a_ww1}`.

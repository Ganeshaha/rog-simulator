# research/26_verify_mull: adversarial check of the mulligans weighted by win rate (research/25)

2026-12-18, 08:49-~10:40. research/25 made a new mulligan rule the default: keep a hand when its value V (P(resolve) x win
after, by turn and protection) is at least the expected V of mulliganing again, and bottom by V. It reported NF 29.27 -> 32.59
(+3.33) and P7a 28.98 -> 33.00 (+4.03). The rule is tuned on the same opponents' model it is scored with, so this round looks
for leaks, double counting and model artefacts, adds the opponents' race before our attempt, re-ranks the lists and writes a
mulligan guide for play.

## 0. Verdict

**The gain is real inside the model, a little smaller once the opponents' race is counted: +2.9 to +3.6 instead of +3.3 to
+4.0. No bug inflates it.** It is not a mirage of the value table: the score comes from the games actually played (with
their real draws) and scored by the same pipeline as every list before; V is only used to decide. It is a property of the
model's opponents: three Blue Farm decks that stop a bare turn-2 polymorph about 84 % of the time. Against a softer table the
gain would be smaller; against every table we have (3farm_removal, 2farm_removal, 3farm counters only, all cycle variants,
flat Necropotence) it is +2.8 to +5.2.

| Check | Result |
|---|---|
| Information the player does not have | One leak: the mulligan's planner reads the game's own drawn turn of the first opposing creature (Divergent Transformations' second target). Fixed behind `--mullDivBlind true` (expectation over the odds). Effect **0.00 +/- 0.02** (NF), +0.03 +/- 0.01 (P7a). Library order, future draws and opponents' hands are never read (code read: `ctx.fut = None`, only library counts). |
| V counts draws or protection twice | No. V uses the planner's protection at the attempt plus the chance that the draws before it bring a free counterspell, per kind, skipping kinds already held. Calibration (`calib_NF*.txt`: every hand kept and played, V against the game's worth by the same table) shows V is *below* the realized worth overall (first sevens 0.188 vs 0.259): bare hands are underrated by 0.01-0.07, hands with no sure line by 0.03-0.12 (V counts them as late, 0.08), protected hands are within -0.08..+0.05. |
| Thresholds | Right library (the full deck, the hand shuffled back), right sizes (7, free 7, 6, 5, 4, floor 3), the threshold of mulligan L is M[L+1]. Mean V of the policy matches its realized rate (NF: M[0] 0.327 vs 32.6 %). |
| Owner's rules | Griselbrand in a seven without a Necropotence line is mulliganed (seen in the guide: such sevens appear only under "Necropotence"); from six on he goes to the bottom; the first two draws never enter the decision (`eval_hand` clears the future; only library counts are used). Existing tests in `tests/test_win_weights.rs` pass. |
| Race (new) | Counting the chance an opponent has already won before our attempt (1.4 % before our turn 2, 6.5 % before turn 3): NF +3.33 -> **+2.96**, P7a +4.03 -> **+3.60** (scoring only). Re-tuning the rule with the race in V moves its thresholds by ~0.01 and changes the results by -0.02 to -0.07: no improvement. |
| Pods and variants | Gain +2.8 to +5.2 in every pod and variant (section 2). |

What the rule really does (guide, section 4): it throws back bare turn-2 polymorph sevens (kept ~10 %) and, in the
Necropotence list, every Necropotence seven without a free counterspell, even a turn-1 one; it keeps turn-2 lines with any
protection and turn-3 lines with a free counterspell. Those keeps follow directly from the opponents' tables (bare turn-2
polymorph resolves ~16 %, with Force of Will ~46 %) and from Necropotence's after-value (0.40-0.44 against 0.85-0.89 for
Griselbrand). A human cEDH player would agree with throwing back bare turn-3 hands and with valuing protection, and would
disagree about the Necropotence sevens; the model's view of Necropotence is the weakest input here.

**Best list: P7a** (no Necropotence), saved as `decks/custom/poly_rog_final_v2.txt`. Under the new mulligans it leads the
final hybrid NF by 0.41 +/- 0.04 (0.37 with the race), and leads in every cycle variant and every pod; only the flat
Necropotence x1 model (the most generous to Necropotence) prefers NF (by 0.26-0.33).

## 1. Race discount (`rogsim-after rate --race-before DIR`, V table "before")

research/21's cycle model gives race[t], the chance an opponent wins (Oracle / Consultation or Ad Nauseam) in the turn cycle
after our turn t: 3 Blue Farm central 1.43 % / 5.10 % / 9.87 %. The chance an opponent has already won before our turn t is
before[1] = 0, before[2] = race[1] = 1.43 %, before[3] = 1 - (1 - race[1]) (1 - race[2]) = 6.45 % (2farm_removal: 1.80 % /
9.12 %; variants low / high and `--race-scale` follow the cycle file). A game whose attempt is on turn t is worth (1 -
before[t]) of its worth, resolved or not; a game with no attempt by turn 3 keeps late (0.08, a judgment value of the long
game). It is the same for every list. Necropotence's own race (the cycle after it is cast) is untouched, so nothing is counted
twice. Opponents before us on their turn 1 are left out (a tiny optimism, the same for all).

- after/: `rate::before_from_race`, `rate::worth_b`, `Lst::race_before`; switch `--race-before DIR` (off = unchanged byte for
  byte); `rate ... --values` writes "before" per pod when it is on. Test `after/tests/verify26.rs`.
- engine: `WinWeights::before` (src/sim/ww.rs), read from the table's optional "before"; V on turn t is (1 - before[t]) x
  V. `optimize weights` copies it from the values file. Tables `ww_rb_3farm_removal.json` (NF's values),
  `ww_rb_P7a_3farm_removal.json`. A table without "before" is unchanged (research/25's table regenerates identically). Test
  `tests/test_verify26.rs`.

Effect (main pod, cycle central):

| | NF | P7a | P7a - NF |
|---|---|---|---|
| old mulligans | 29.27 | 28.98 | -0.29 |
| research/25 rule | 32.59 | 33.00 | +0.41 |
| research/25 rule, scored with the race | 31.82 | 32.16 | +0.34 |
| rule re-tuned with the race (V table with "before"), scored with the race | 31.77 | 32.14 | +0.37 |
| gain of the rule, no race / race | +3.33 / +2.96 | +4.03 / +3.60 | |

Thresholds with the race (NF): 0.318 / 0.294 / 0.264 / 0.217 / 0.156 / 0.101 (were 0.327 / 0.303 / 0.273 / 0.224 / 0.161 /
0.102). The re-tuned rule keeps slightly faster hands (attempts by turn 2 68.9 % vs 67.5 %) and scores the same or slightly
less (-0.05 +/- 0.02 NF, -0.02 +/- 0.01 P7a; -0.07 to -0.21 in the other pods): V is a proxy (section 3), so re-tuning it on
a finer objective does not help. Keep research/25's table as the default.

## 2. Re-rank under the new mulligans (full size, paired seeds)

Win rate %, main pod 3farm_removal / 2farm_removal / 3farm. Lists: NF (final hybrid), ND_held (no depletion lands,
research/23), N4a (reviewed), P7a (no Necropotence), P8d (P7a + Ad Nauseam). `_ww`: research/25's rule (NF's V table for the
Necropotence lists, P7a's for the others); `_wwr`: re-tuned with the race. All in `rerank.txt`.

| List | old, central | **new, central** | new, race-scored | new re-tuned, race | low | high | flat x1 |
|---|---|---|---|---|---|---|---|
| **P7a** | 28.98 | **33.00** / 44.08 / 39.64 | 32.16 / 42.48 / 38.58 | 32.14 / 42.45 / 38.51 | 33.00 | 33.00 | 33.00 |
| P8d | 28.97 | 32.75 / 43.65 / 39.39 | 31.95 / 42.14 / 38.39 | 31.93 / 42.11 / 38.31 | 32.75 | 32.75 | 32.75 |
| NF | 29.27 | 32.59 / 43.33 / 38.52 | 31.82 / 41.87 / 37.56 | 31.77 / 41.74 / 37.35 | 32.69 | 32.46 | 33.26 |
| N4a | 29.03 | 32.39 / 43.23 / 38.61 | 31.61 / 41.76 / 37.64 | 31.55 / 41.60 / 37.44 | 32.51 | 32.23 | 33.21 |
| ND_held | 29.11 | 32.23 / 42.79 / 37.91 | 31.49 / 41.41 / 37.00 | 31.44 / 41.30 / 36.87 | 32.33 | 32.09 | 32.98 |

Paired differences (main / 2farm / 3farm, +/- 1 SE about 0.02-0.05):

| | central | central, race | low | low, race | high | high, race | flat x1 | flat x1, race |
|---|---|---|---|---|---|---|---|---|
| P7a - NF (new rule) | **+0.41** / +0.75 / +1.11 | +0.37 / +0.71 / +1.16 (re-tuned) | +0.32 / +0.74 / +1.02 | +0.25 / +0.67 / +1.02 | +0.54 / +0.80 / +1.24 | +0.53 / +0.78 / +1.32 | -0.26 / +0.17 / +0.45 | -0.33 / +0.10 / +0.45 |
| P7a - NF (old rule) | -0.29 / -0.23 / +0.44 | -0.30 / -0.25 / +0.41 | -0.41 | -0.42 | -0.13 | -0.13 | -1.07 | |
| P8d - P7a | -0.25 / -0.43 / -0.24 | | | | | | | |
| ND_held - NF | -0.36 / -0.54 / -0.61 | | | | | | | |
| N4a - NF | -0.20 / -0.10 / +0.09 | | | | | | | |
| gain of the rule: NF / ND_held / N4a / P7a / P8d | +3.33 / +3.12 / +3.37 / +4.03 / +3.78 | +2.96 / +2.78 / +3.00 / +3.60 / +3.39 | | | | | +3.21 (NF) | +2.84 (NF) |

Ranking: P7a > P8d > NF > N4a > ND_held in the main pod in every cycle variant, with or without the race. Under the flat
Necropotence x1 model NF and N4a lead P7a by ~0.2-0.3 (that model ignores the turn cycle before the big turn; research/21
replaced it). Ad Nauseam (P8d) now costs 0.25. Without the depletion lands (ND_held) costs 0.36 (was 0.16 under the old
mulligans).

## 3. How V compares with what the games make of a hand (`optimize calib`)

`optimize calib --deck L [--keepN n]`: each game keeps its first seven (or its best n by V) whatever its value, takes V as
the mulligan would, plays the game as usual and scores its attempt with the same table (r x after + (1 - r) x late). By kind
of hand (NF, 40,000 sevens; 20,000 per size for 6, 5, 4, 3; `calib_NF*.txt`):

| Kind (line of the kept cards) | share of sevens | V | worth | worth - V |
|---|---|---|---|---|
| no sure line by turn 3 | 51 % | 0.080 | 0.196 | +0.116 |
| turn 2 polymorph, bare | 14 % | 0.251 | 0.283 | +0.031 |
| turn 3 polymorph, bare | 6.5 % | 0.169 | 0.241 | +0.072 |
| turn 2 Necropotence, bare | 4.4 % | 0.216 | 0.240 | +0.024 |
| turn 2 reanimation, bare | 3.3 % | 0.331 | 0.338 | +0.007 |
| turn 2 polymorph, 1-mana counter / Daze / Misstep | 2.9 % | 0.455 | 0.442 | -0.013 |
| turn 2 polymorph, 1 free counter | 2.4 % | 0.498 | 0.497 | -0.001 |
| turn 3 polymorph, 1 free counter | 2.0 % | 0.335 | 0.380 | +0.045 |
| all | | 0.188 | 0.259 | +0.071 |

No sure line, by size: 7 cards 0.196, 6 0.166, 5 0.143, 4 0.127, 3 0.109; all three-card keeps 0.124.

- V does not double count: protected hands are on target, bare and slow hands are undervalued (draws bring paid protection
  and faster lines, which V leaves out).
- The rule therefore leans a little towards mulligans, but the thresholds are on the same V scale, so the errors largely
  cancel. The largest one is at four cards: a four-card hand with no sure line is worth 0.127, about what going to three is
  (0.124), so the 10.8 % of games that go to three lose almost nothing. A what-if switch `--mullNoLine v7,v6,v5,v4,v3`
  values no-line hands at these numbers (section 6).

## 4. Mulligan guide for play (P7a, research/25's rule; from `guide_P7a.txt`, `guide_NF.txt`)

How to read a hand: find the fastest line that is sure without draws (Rograkh is free; rituals, rocks, tutors and Entomb
count), then ask what protects the attempt **on that turn with the mana left**: a free counterspell (Force of Will, Pact of
Negation, Fierce Guardianship, Deflecting Swat, Misdirection), a one-mana counterspell or red blast with its mana open, Daze
with an Island to return, Mental Misstep, or Defense Grid already in play.

**First seven (no free mulligan used yet). Keep about 1 hand in 6.**
- Keep: any turn-1 line. Any turn-2 line with protection. The natural Breach line (Underworld Breach + Lion's Eye Diamond +
  Brain Freeze, no Griselbrand needed) on turn 2 or 3. Turn-3 lines with Defense Grid or with a free counterspell plus something more.
- Coin flip: turn-2 Entomb + reanimation with nothing behind it (Goryo's / Shallow Grave / Exhume lines just keep, Reanimate
  lines just miss); turn-3 polymorph with one free counterspell.
- Mulligan: a bare turn-2 polymorph (kept 1 in 100 in P7a; in NF about 1 in 10, mostly Lukka or the natural Breach line); anything turn 3 without a free
  counterspell; any seven with no sure line by turn 3 (half of all sevens); Griselbrand in hand (P7a has no Necropotence).
- Examples, mulligan: *Polymorph, Grim Monolith, Wishclaw Talisman, Chaos Mutation, Imperial Seal, Cabal Ritual, a fetch*
  (bare turn 2, V 0.23); *a red blast x2, Gemstone Caverns, Polymorph, Phyrexian Tower, Burnt Offering, Grim Monolith* (the
  blasts have no mana left on turn 2, V 0.23); *Daze, Defense Grid, Underground Sea, a fetch, Diabolic Intent, Sandstone
  Needle, Imperial Seal* (turn 3, V 0.27).
- Examples, keep: *a fetch, Pact of Negation, Desperate Ritual, City of Traitors, a red blast, Diabolic Intent, Grim
  Monolith* (turn 3 with Pact, V 0.34); *Underworld Breach, Culling the Weak, a fetch, Blackcleave Cliffs, Badlands, Wishclaw
  Talisman, Brain Freeze* (natural Breach turn 2, V 0.42); *Defense Grid, two red blasts, Thran Quarry, Sandstone Needle, Divergent
  Transformations, a five-colour land* (turn 3 behind Grid, V 0.66); *Diabolic Intent, Goryo's Vengeance, a red blast, Entomb,
  Ancient Tomb, a five-colour land, Blackcleave Cliffs* (turn-2 Entomb + Goryo's, V 0.36).

**Free-mulligan seven. Keep about 1 in 5.** As above, plus: keep turn-2 Entomb + reanimation even bare (92 %), turn-3
polymorph with one free counterspell (92 %), turn-3 reanimation bare (2 in 3). Still mulligan the bare turn-2 polymorph (kept
1 in 9: only the strongest, e.g. Transmogrify with spare mana) and bare turn-3 polymorphs.

**Six (bottom one). Keep 2 in 5.** Keep any turn-2 line, bare included (94 %), any turn-3 line with protection, turn-3
reanimation. Mulligan only bare turn-3 polymorphs and no-line hands. Bottom: Griselbrand first, then the card that adds
least; with a choice, keep the protection over a spare land (Pact over a land is worth +0.05 V).
- Keep: *a fetch, Mox Amber, Transmogrify, Sandstone Needle, Brain Freeze, a red blast* (bottom Serum Powder; bare turn 2,
  V 0.25); *Lukka, Desperate Ritual, a fetch, Swan Song, Imperial Seal, Grim Monolith* (bottom Serum Powder, V 0.31);
  *Personal Tutor, Lion's Eye Diamond, a five-colour land, Swan Song, Blackcleave Cliffs, Underworld Breach* (natural Breach
  on turn 3, V 0.35).
- Mulligan: *a five-colour land x2, City of Traitors, Transmogrify, Underground Sea, Ebon Stronghold* (bottom Rain of Filth;
  bare turn 3, V 0.17); *Lotus Petal, Mystical Tutor, Mox Diamond, Proteus Staff, a fetch, Sol Ring* (a bare Staff line,
  V 0.17: Staff lines are weak, research/18's warned Staff).

**Five. Keep about half.** Keep every sure line by turn 2, and turn-3 lines (bare turn-3 polymorph 4 in 5). **Four: keep
any four.** The rule as built goes to three with a four that has no sure line (10 % of games), but keeping every four scores
the same (section 6), and it is easier to play.

**NF (with Necropotence) differs:** Necropotence sevens are thrown back unless a free counterspell backs them (turn-1 or
turn-2 bare Necropotence: mulligan the first and the free seven; keep at six); Necropotence with a one-mana counter on turn 2
is kept about 2 in 3. This follows from the model's after-value of a resolved Necropotence (~0.40); if you trust Necropotence
more than the model does, keep the turn-1 one.

**The rule in one line:** against three Blue Farm decks a bare turn-2 polymorph is about a 1 in 6 shot; spend the free
mulligan and the sixth card looking for protection, and stop as soon as the hand is a protected turn-2 or a turn-1 line.

## 5. Swap screen (protection for speed; quick, research/25's rule)

Quick paired runs (1 stats seed x 100,000 games, 5 trace seeds), research/25's rule, the list's own thresholds; main pod /
2farm_removal / 3farm, cycle central (`screen.txt`; with the race discount every number moves by 0.00-0.03).

| Swap | P7a | | Swap | NF |
|---|---|---|---|---|
| Steam Vents -> Spell Pierce | -0.01 / +0.00 / -0.10 | | Sandstone Needle -> Spell Pierce | -0.17 / -0.34 / -0.39 |
| Ebon Stronghold -> Spell Pierce | -0.14 / -0.19 / -0.26 | | Luxury Suite -> Spell Pierce | -0.03 / -0.09 / -0.04 |
| Luxury Suite -> Spell Pierce | -0.05 / -0.05 / -0.12 | | Blackcleave Cliffs -> Spell Pierce | -0.01 / -0.05 / -0.02 |
| Proteus Staff -> Spell Pierce | -0.03 / -0.08 / -0.21 | | Diabolic Intent -> Spell Pierce | -0.10 / -0.21 / -0.00 |
| Diabolic Intent -> Spell Pierce | -0.19 / -0.26 / -0.16 | | Needle + Cliffs -> Spell Pierce + Swan Song | -0.25 / -0.49 / -0.47 |
| Steam Vents + Ebon -> Spell Pierce + Flusterstorm | -0.10 / -0.09 / -0.12 | | Sandstone Needle -> Commandeer | -0.21 / -0.35 / -0.41 |
| Steam Vents + Staff -> Spell Pierce + Flusterstorm | +0.02 / +0.01 / -0.12 | | Sandstone Needle -> Vexing Bauble | -0.29 / -0.48 / -0.49 |
| Steam Vents -> Commandeer | -0.05 / -0.04 / -0.05 | | Sandstone Needle -> Proteus Staff | -0.28 / -0.35 / -0.27 |
| Steam Vents -> Force of Negation | -0.23 / -0.28 / -0.35 | | Sandstone Needle -> Force of Negation | -0.30 / -0.49 / -0.50 |
| Steam Vents -> Vexing Bauble | -0.13 / -0.19 / -0.20 | | | |
| Steam Vents -> Disrupting Shoal | +0.39 / +0.38 / +0.40 (full: **+0.37 +/- 0.02**) | | | |

(+/- 0.03-0.09 quick.) Spell Pierce stands for any one-mana blue counter (Flusterstorm, Swan Song, Dispel, Mystical Dispute
and Spell Pierce are one engine kind); the red blasts are all in already.

- **No protection-for-speed swap gains.** Protection is worth more per attempt under the new mulligans, but the mulligan
  already buys it (it digs for protected hands with the free mulligan, the sixth card and Serum Powder), and a land fewer costs
  the hands it keeps. Both lists stay at their local optimum.
- **Disrupting Shoal +0.37 at full size is the known artefact**: the engine plays it as a second Force of Will (exile a blue
  card, counter anything); the real card needs a pitched card whose mana value equals the target's, which answers only 4-7 %
  of Blue Farm's free counterspells (research/17, research/18, research/21). Not adopted; fixing its model is still open.
- Nothing else is over +0.15, so nothing else was run at full size.

## 6. What-if: valuing hands with no sure line (`--mullNoLine`)

`--mullNoLine v7,v6,v5,v4,v3` gives a hand with no sure line the worth measured for it (section 3; NF 0.196 / 0.166 / 0.143
/ 0.127 / 0.109, P7a 0.198 / 0.166 / 0.140 / 0.123 / 0.104), in the keep decision and in the thresholds; it is kept (cards by
priority, Griselbrand never kept in a seven and bottomed first) when that is at least the value of mulliganing again. The only
change it makes is at four cards: no hand goes to three any more (three-card keeps 10.8 % -> 0 %, four-card keeps 9 % -> 21 %).

| Full, main / 2farm / 3farm | NF | P7a |
|---|---|---|
| research/25's rule | 32.59 / 43.33 / 38.52 | 33.00 / 44.08 / 39.64 |
| with `--mullNoLine` | 32.59 / 43.31 / 38.54 | 33.02 / 44.09 / 39.67 |
| difference | -0.00 +/- 0.02 | +0.02 +/- 0.01 |

The same win rate. For play this means: **never go to three; keep any four.** The switch stays off by default (it changes
nothing measurable; the guide uses it).

## 7. Engine changes, switches and tests

| Change | Where | Switch (default = unchanged) |
|---|---|---|
| Divergent blind mulligan (no peeking at the opponents' creature turn) | `Game::hand_value` (src/sim/game.rs) | `--mullDivBlind true` |
| Race before our attempt, scoring | after/src/rate.rs `before_from_race`, `worth_b`; after/src/main.rs | `rate --race-before DIR` |
| Race before our attempt, in V | src/sim/ww.rs `WinWeights::before`; `optimize weights` copies "before" | table field "before" |
| No-line hands valued (what-if) | `Cfg::no_line_value`, `Game::no_line_keep`, `decide_v`, `mull_hand_value` | `--mullNoLine v7,..,v3` |
| Mulligan guide tally | `optimize guide` (src/bin/optimize.rs), `Game::line_v` | |
| Calibration of V | `optimize calib [--keepN n]` | |

Tests: root `tests/test_verify26.rs` (the race row multiplies V by (1 - before[t]) and the generated table holds research/21's
race; the Divergent-blind V is the probability-weighted mean of the V's per creature turn, the same whatever the game drew,
and hands without Divergent are untouched); after/ `tests/verify26.rs` (before_from_race compounds the cycles; worth_b
discounts attempt games only and equals worth with no race). `cargo test --release`: root 53 pass (`cargo_test_root.txt`), after/ 43 pass (`cargo_test_after.txt`). The default
run is unchanged: NF's stats dump (seed 101, 100,000 games) is byte for byte research/25's NF_ww.

## 8. Files

`README.md`, `progress.md`; `rerank.txt` (every rate table); `guide_NF.txt`, `guide_P7a.txt`; `calib_NF*.txt`;
`ww_rb_3farm_removal.json`, `ww_rb_P7a_3farm_removal.json`, `after_NF_rb.json`, `after_P7a_rb.json`; `run.sh`, `all.sh`,
`quick.sh`, `screen.sh` (glue), `*.out`, `all.log`, `screen.log`; `lists/` (swap lists); `screen.txt`. Runs:
`research/21_exploration/runs/full/{N4a_ww, ND_held_ww, P8d_ww, NF_wwd, P7a_wwd, *_wwr, ...}`, quick `V26_*`.

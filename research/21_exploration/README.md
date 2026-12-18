# research/21_exploration: Necropotence modelled, packages, new lands

2026-12-18, 03:52-07:00. Starting point: research/20_adversarial (N4a = `decks/custom/poly_rog_reviewed.txt`, 29.99 % in
3farm_removal at Necro x1; P4a, the best list without Necropotence, 28.62). Same pipeline and settings as research/18/20
(`pipe.py` here is research/20's with its paths changed and `--goryo-exile` added to the conversion, `--adn-fix` from 06:22; pod tables
`research/20_adversarial/pods_otacost`, `--powderLondon true`, paired seeds; quick = 1 stats seed x 100k + 5 x 2,000 traces,
full = 4 x 100k + 10 x 4,000 traces). Ranking on 3farm_removal; differences paired, +/- 1 SE.

## 0. Results

**Verdict on Necropotence: keep it.** Under the new turn-cycle model (section 1) the best Necropotence list beats the best
list without it by **0.29 +/- 0.04** in 3farm_removal (central case). It stays ahead at both ends of the race assumption and
of the answers-open assumption (low / high), and loses only in the "harsh" bound, which counts Fierce Guardianship and
Deflecting Swat as free answers on the big turn and is unfair to Necropotence. The model's effective Necropotence factor is
about **0.82** (Necro-model value 43.7 against 53.2 at x1); the break-even factor between the two finalists is about
**0.73**, so the margin is real but not wide. In the counters-only pod (3farm) the list without Necropotence is ahead
(+0.44).

**Final list: NF = `decks/custom/poly_rog_final.txt`** = N4a (`poly_rog_reviewed.txt`) with four swaps:
Goryo's Vengeance -> Animate Dead, Blood Crypt -> Flusterstorm, Ebon Stronghold -> Shallow Grave,
Sulfurous Springs -> Blazemire Verge. Full runs (4 x 100k stats games, 10 x 4,000 traces), win rate %, +/- 1 SE:

| List | Necro model | 3farm_removal | 2farm_removal | 3farm | attempts T1 / by T2 / by T3 | kept 5 or fewer |
|---|---|---|---|---|---|---|
| **NF (final)** | cycle, central | **29.27** | 39.12 | 34.68 | 8.0 / 84.1 / 89.6 | 29.0 % |
| N4a (reviewed) | cycle, central | 29.03 | 38.99 | 34.61 | 7.8 / 85.5 / 91.0 | 27.0 % |
| NF | flat x1 | 30.05 | 39.80 | 35.47 | | |
| N4a | flat x1 | 29.98 | 39.78 | 35.56 | | |
| NF | flat x0.65 | 28.65 | 37.99 | 34.07 | | |
| N4a | flat x0.65 | 28.51 | 37.89 | 34.09 | | |
| **P7a** (best without Necropotence, `lists/P7a.txt`) | none | **28.98** | 38.90 | 35.12 | 6.7 / 78.3 / 85.5 | 33.0 % |
| P4a (research/20) | none | 28.61 | 38.56 | 35.21 | 6.1 / 78.5 / 85.9 | 33.3 % |

SE of each rate 0.03; of the paired differences:

| Difference (main / 2farm / 3farm) | cycle central | flat x1 | flat x0.65 |
|---|---|---|---|
| NF - N4a | **+0.24 +/- 0.02** / +0.14 / +0.07 | +0.08 +/- 0.03 / +0.01 / -0.09 | +0.14 +/- 0.03 / +0.10 / -0.02 |
| P7a - P4a | +0.37 +/- 0.02 / +0.34 / -0.09 | same | same |
| P7a - NF | **-0.29 +/- 0.04** / -0.23 / +0.44 | -1.07 | +0.33 |

Sensitivity (`sens_final.txt`), main pod, P7a - NF and NF - N4a:

| Variant (qw = chance a paid answer has mana open) | race x0.5 | race x1 | race x2 | NF - N4a |
|---|---|---|---|---|
| low (qw 0.5) | -0.53 | -0.41 | -0.18 | +0.20..+0.21 |
| central (qw 0.75) | -0.37 | **-0.29** | -0.13 | +0.24 |
| high (qw 1.0) | -0.18 | -0.13 | -0.02 | +0.28 |
| harsh (high + Fierce / Swat free from turn 2) | +0.14 | +0.19 | +0.28 | +0.31..+0.32 |

NF beats N4a in the main pod in every variant and at both flat factors (in 3farm: -0.09 flat, +0.07 cycle). It is 1.4
points less likely to have made a win attempt or cast Necropotence by turn 2 (84.1 vs 85.5 %), and keeps 5 cards or fewer
slightly more often (29.0 vs 27.0 %): consistency is the price of the extra counter and reanimation spell. The same deck
reached through a different swap order (N11j: Blightstep Pathway in Goryo's slot and Luxury Suite cut, the same engine
kinds) measured +0.28 +/- 0.03 / +0.18 / +0.11 (cycle) and +0.12 (flat); the two runs differ only in card order, so +0.24
to +0.28 is the range for this deck.

N4a vs P4a under the model (research/20's pair, priority 1): P4a - N4a = -0.42 +/- 0.04 central; -0.70 .. -0.11 over the
low / central / high variants and race x0.5 / x2; +0.09 .. +0.23 only in harsh (`cycle_sens_N4a_P4a.txt`).


## 1. The Necropotence turn-cycle model (replaces the flat factor)

Before: a resolved Necropotence was worth the Necro model's win chance (~0.53) x a flat factor (x1, or x0.65 as a
discount), the same on every turn. The model left out the opponents' turn cycle between our Necropotence turn and our big
turn, and that on the big turn they meet the Borne Upon a Wind / Final Fortune line untapped and warned.

Now (`rogsim-after rate ... --necro-cycle research/21_exploration/cycle`), a Necropotence cast on our turn t is worth

    (1 - race(t)) x sum over our protection cells c of  wins(t, c) x big(t, c) / samples(t)

- **wins(t, c)**: the Necro model's wins (after/src/necro.rs, unchanged), now tallied by the turn Necropotence was cast and by
  our protection on the big turn (`prot_cell`, the optimiser's encoding): free counterspells among the cards of the line
  (the seven kept plus the big turn's draws; Force of Will, Pact of Negation (not in Final Fortune's line, its upkeep is due),
  Fierce Guardianship, Deflecting Swat, Misdirection; up to three), one-mana counterspells and red blasts (Dispel, An Offer,
  Pyroblast, Red Elemental Blast, Redirect Lightning, Ricochet Trap...; up to three), Mental Misstep, Daze, and Defense Grid
  if it was among the seven kept (cast in the big turn's main phase).
- **big(t, c)**: the chance the line gets through the Blue Farm opponents on our turn t + 1, by the optimiser's own `fight` /
  `stand` rule (ported to after/src/pod.rs as `fight_n` / `stand_n`). What they hold comes from a new opponent simulation
  (`pod::necro_cycle`, same 48 Blue Farm lists, mulligans and cards-seen-by-turn as the attempt tables, own random streams so
  the attempt tables are untouched): free counterspells as the attempt tables count them (Force of Will / Negation with a blue
  card to pitch, Pact of Negation with chance 0.5, Commandeer and Misdirection with blue cards to spare) plus Mindbreak Trap,
  always live against a line of many spells; one-mana answers (Swan Song, Flusterstorm, An Offer, Spell Pierce, Miscast,
  Dispel, red blasts, Silence / Orim's Chant), each live with chance qw; Mental Missteps.
- **race(t)**: the chance one of them wins in the cycle. Each opponent, on its turn in the cycle (t for those seated after us,
  t + 1 for those before), attempts Thassa's Oracle + Demonic Consultation / Tainted Pact when its cards seen hold both pieces
  or tutors for them (Vampiric, Imperial Seal, Gamble, Demonic, Diabolic Intent, Wishclaw, Lim-Dul's Vault, Intuition;
  Mystical for the Consultation only) and its mana (lands in play, one a turn, plus fast mana) pays 3 plus the tutors; or Ad
  Nauseam with six mana. The attempt is fought by the other Blue Farm players' answers (counterspells, red blasts and Misstep
  for the Oracle / Consultation, instant removal or bounce for the Oracle on the stack; paid ones live with chance qw) with its
  own free counterspells. Our own cards are left out of the race (a pessimism: we would counter a win attempt, at the cost
  of a counter on the big turn).
- Result (`cycle/cycle_summary.txt`, 200,000 trials): an opponent attempts a win on about 10 % of its turns in the cycle and
  succeeds on about 2 % (3 Blue Farm; 4.5 % with two, where fewer players answer). Race by our Necropotence turn 1 / 2 / 3:
  **1.4 / 5.1 / 9.9 %** (3farm, central); 1.8 / 7.4 / 16.9 % (2farm). Necropotence mostly resolves on turn 2 (78 % of the
  samples).
- **Sensitivity**: variants low / central / high (qw = 0.5 / 0.75 / 1.0: how often a paid answer has its mana open; more
  answers mean a smaller race but a harder big turn), race x 0.5 / x 1 / x 2, and **harsh**: as high, and Fierce Guardianship
  / Deflecting Swat counted as free counterspells on the big turn from the opponent's second turn (Tymna taken to be out). The
  attempt tables never count those two (for polymorphs either), so harsh is a bound that is unfair to Necropotence, not a
  central case.
- The flat mode is unchanged and is the default (`rate` without `--necro-cycle`); research/20's numbers reproduce exactly
  (N4a 29.99, P4a 28.62 from research/20's runs; N4a reconverted here 29.99 before the Goryo fix).

## 2. Goryo's Vengeance (research/20 item 4) and Ad Nauseam

`convert --goryo-exile` (Config `goryo_exile`, off by default): a Griselbrand returned by Goryo's Vengeance that does not win
on the spot is valued as short (0.35; the cards drawn stay), not stuck (0.55): Goryo's exiles him at the end step. Effect:
N4a 29.99 -> 29.98, P4a 28.62 -> 28.61 (flat). The reviewer's estimate (~0.05) was high. Every research/21 run uses it.
Shallow Grave (which also exiles at the next end step) is read the same way; it matters once Shallow Grave is in the list.

**Ad Nauseam (found here, `convert --adn-fix`).** The engine counts Ad Nauseam as a winning spell, and the conversion valued
a resolved Ad Nauseam as a Griselbrand in play: when it did not win on the spot it kept the stuck value (0.55, a Griselbrand
that draws again next turn), and it was charged the default mana value 4 instead of 5. With the switch (Config `adn_fix`,
off by default) it costs 5 and has no stuck value. Effect: Ad Nauseam in P7a's weakest slot went from +0.19 +/- 0.03 to
-0.02 +/- 0.03 (P8d), and P8d - P5e at full size from +0.37 to +0.16 (= P7a's +0.16: Ad Nauseam is a tie). In the
Necropotence lists it is -0.22 to -0.30. research/18's "Ad Nauseam is a tie" was measured without the fix; it is worse
than that. Every research/21 run after 06:22 uses the switch; it changes nothing for lists without Ad Nauseam.

## 3. New lands

Blazemire Verge, Blightstep Pathway and Raucous Theater added to `data/cards.json` from the Scryfall API (exact card data;
`scryfall/` holds the responses; Blightstep's oracle text is both faces'), classified in `tools/kinds.js` (Verge and Pathway
as LANDG_BR, untapped B/R; the Pathway's choice of face is taken as either colour, an optimism; Theater as LANDT_6, tapped
B/R, surveil not modelled), `npm run tables`, engine rebuilt. Check: N4a rerun after the rebuild is identical (+0.00 +/- 0.00).

Results (quick, cycle model, main pod): Blazemire Verge for Sulfurous Springs +0.01 (the life), level with Exotic Orchard /
Thran Quarry, -0.13 for Crystal Vein; Raucous Theater -0.23 (tapped). Blightstep Pathway is the same engine kind as Luxury
Suite, so the two measure identically (N10b = N10c to the digit); in the final list the slot is written as **Luxury Suite**,
which really makes both colours (the Pathway makes one, chosen once). Verge is in the final list.

## 4. Packages and combinations

Method: paired seeds throughout; quick screens (1 x 100k stats + 5 x 2,000 traces; paired SE 0.01-0.08), a small beam (two
or three lists carried per round), full confirmation of the leaders (paired SE 0.01-0.03). Cut screens (each card ->
blank) found the weak slots, add screens filled the weakest one. All results in `screen_quick.txt` / `screen_full.txt`
(cycle central and flat for the three pods), cut screens in `cut_screen_*.txt`, queues `q*.txt` / `f*.txt`. Quick runs take
about 20 s and full runs about 2 min, so 300+ lists were measured.

**Necropotence side, in order** (main pod, cycle central; full where marked):

| Step | Change | Result |
|---|---|---|
| singles on N4a | 30 swaps | none beyond noise; best Luxury Suite -> Animate Dead +0.08, Rain of Filth -> Flusterstorm +0.07 |
| N5a / N6b (full) | both, then + Sulfurous Springs -> Blazemire Verge | +0.11 / +0.12 +/- 0.01 (flat -0.02 / -0.01) |
| cut screen of N6b | 56 cards -> blank | weakest Ebon Stronghold 0.16, Diabolic Intent 0.23, Blood Crypt 0.25, Flusterstorm 0.25, Dispel 0.27 |
| add screen, Ebon's slot | 27 cards | Shallow Grave +0.14, Swan Song +0.09, Rain of Filth +0.06, Luxury Suite +0.05, Staff +0.02; the rest -0.02 to -0.24 |
| beam (full) | N8c Ebon -> Rain; N8i + Blood Crypt -> Swan Song; **N9h** Ebon -> Shallow Grave, Blood Crypt -> Rain | +0.17 / +0.22 / **+0.25 +/- 0.02** vs N4a |
| cut screen of N9h | 55 cards | every card worth 0.28 or more (`cut_screen_N9h.txt`); weakest Blackcleave Cliffs, Goryo's, Dispel, Exhume, Flusterstorm |
| round 7 into those slots | Swan Song, Staff, Ad Nauseam, B/R land | all negative except Goryo's -> a B/R land: **N11j** full +0.03 +/- 0.02 / +0.11 / +0.17 over N9h |
| round 9-10 around N11j | second land back, Goryo's back, Swan Song | all -0.02 to -0.13: local optimum at this resolution |

N11j is NF (section 0) with the swaps in a different order.

Cut screen of NF itself (`cut_screen_NF.txt`, quick): every card is worth 0.24 or more; the weakest are Diabolic Intent
0.24, Sandstone Needle 0.26, Exhume 0.29, then lands and the one-mana counters at 0.30-0.34. Entomb is 2.3, the free
counterspells and tutors 0.8-1.0. Every swap tried into the weak slots lost, so NF is a local optimum at quick resolution.

**Package findings:**
- **Reanimation**: Entomb plus four reanimation spells (Reanimate, Animate Dead, Exhume, Shallow Grave) is the size. Each
  is worth about 0.3 (cut screen), Entomb 2.7. A fifth (Goryo's back, Necromancy) is -0.04 to -0.19; one fewer (Exhume for a
  land) -0.07. Goryo's Vengeance and Shallow Grave are a tie (+0.02) once both exile at the end step; Animate Dead is worth a
  little more (0.34 against 0.29 / 0.33).
- **Protection vs speed**: the cycle model values counters more than the flat model (cut screen of N9h: Dispel 0.29 vs 0.19
  flat, Flusterstorm 0.29 vs 0.20, Daze 0.45 vs 0.36, Defense Grid 0.54), because the big turn now meets untapped, warned
  opponents. The final list has one more one-mana counter than N4a (Flusterstorm for Blood Crypt); a third (Swan Song) is
  -0.07 to +0.02. Mental Misstep, Daze, Defense Grid and the free counters are all clearly needed (worth 0.42 to 0.99).
- **Red blasts vs one-mana blue counters**: slot for slot the blasts win by 0.06-0.10 (Pyroblast, REB, Redirect Lightning,
  Ricochet Trap each beat Swan Song / Flusterstorm); An Offer You Can't Refuse beats Flusterstorm by 0.10. Keep all of them;
  the extra counter came out of a land, not a blast.
- **Gamble, Spell Pierce, Proteus Staff**: Gamble is worth 0.42 (keep). Spell Pierce, Dispel, Flusterstorm, Swan Song and
  Mystical Dispute are one engine kind, so the choice among them is outside the model. Staff is -0.12 to +0.02 in the
  Necropotence lists (six slots tried) and worth 0.23 in the list without it (keep there).
- **Lands**: the final list has 30 lands to N4a's 32. Three lands out (N9h) was one too many: a B/R land back for Goryo's gained +0.03
  in the main pod and +0.11 / +0.17 in the others. research/20's "fewer lands hurt" (-4 lands -0.24) holds beyond two.
- **Smaller Necropotence package**: nothing to cut: Necropotence, Final Fortune and Borne Upon a Wind are the core while
  Necropotence is in, and its support on the big turn is the counterspells, which gained value.
- **Ad Nauseam**: a tie in the list without Necropotence and -0.22 to -0.30 in the Necropotence lists, after the fix of
  section 2 (before it, it looked like +0.19 / +0.37).

**Without Necropotence** (P side): P5e = P4a + Jeweled Amulet -> Animate Dead, Dispel -> Diabolic Intent, Dwarven Ruins ->
Phyrexian Tower, Sulfurous Springs -> Blazemire Verge (full +0.21 +/- 0.02); **P7a** = P5e + Watery Grave -> Shallow Grave
(full +0.16 +/- 0.01; +0.37 over P4a). Necromancy, Flusterstorm and Talisman / Night's Whisper swaps are negative; a B/R
land for Steam Vents or Ebon Stronghold +0.06 +/- 0.01 / 0.03 quick (P10e / P10d), not confirmed at full and partly the
Pathway's colour optimism. Cut screen of P8d (`cut_screen_P8d.txt`, measured before the Ad Nauseam fix, so the Ad Nauseam
line is high; the other worths stand): weakest Steam Vents 0.21, Diabolic Intent 0.22, Staff 0.23, Swan Song 0.24.

## 5. Opponent-turn plays: design only (not built)

End-of-turn Entomb, instant-speed Goryo's Vengeance and Emergence Zone all need a phase the engine does not have: the last
opponent's end step before our turn t. What it would take, in order:

1. **State**: at `end_turn` (src/sim/expand.rs, the `AT::Pass` transition) keep the lands and rocks left untapped on turn t - 1
   and allow a short list of instant-speed actions on them before the untap step: Entomb, Goryo's Vengeance, Vampiric /
   Mystical Tutor, Shallow Grave, and Emergence Zone's `{1}, {T}, sacrifice` (flash for the rest of that turn).
2. **What it is worth in the engine as it is**: little for Entomb. The engine has no graveyard hate and no information
   model, and the mana an end-step Entomb uses is mana left untapped on our own turn, which the planner could already spend on
   a sorcery-speed Entomb; the gain is only on turns the planner chose not to cast it. Goryo's is different: cast in the end
   step, Griselbrand is exiled at the *next* end step, ours, so he stays for our whole turn (draw sevens on our turn, the
   exile no longer matters: the --goryo-exile discount would not apply). Emergence Zone lets a sorcery-speed polymorph be cast
   with the untapped lands of turn t - 1 plus the new turn's mana.
3. **Opponents**: an attempt in their end step meets them untapped. It needs its own attempt table (the warned-Staff style:
   paid answers live with qw, not with the attempt-turn q of 0.3 / 0.5 / 0.6), and the plan search must compare "attempt now
   at their end step" with "attempt on our turn".
4. **Tests**: Goryo's in the end step keeps Griselbrand through our turn; Entomb at the end step uses only untapped
   permanents; Emergence Zone's flash ends with that turn; the old results reproduce with the switch off.

Estimated size: a day's work in expand.rs / game.rs / plan.rs plus a new pod-table class; not doable correctly in this round.

## 6. Engine changes and their tests

All in `after/` (Rust), each behind a switch, so earlier results reproduce (flat mode: N4a 29.99 / P4a 28.62 exactly).

| Change | Where | Switch | Test (after/tests/exploration21.rs) |
|---|---|---|---|
| opponent turn-cycle tables (race, answers held on the big turn) | `pod.rs`: `necro_cycle`, `race_attempt`, `fight_n`, `stand_n`; `main.rs`: `cycle` command | `rate --necro-cycle DIR --cycle-variant --race-scale` | `fight_rule`, `race_attempt_rule`, `cycle_tables` (determinism, rows sum to 1, race grows with t, high < low, paid answers high > central > low, 2 farms hold less) |
| Necro wins tallied by turn and protection cell | `necro.rs`: `prot_cell`, `necro_core_c`, `NecroResult.cyc`; `winrate.rs`; `rate.rs`: `CycleModel` | conversion output (always written; used only with `--necro-cycle`) | `prot_cell_encoding`, `cycle_value` |
| Goryo's / Shallow Grave end-step exile | `trace.rs`, `convert.rs`, `rules.rs` | `convert --goryo-exile` | `goryo_exile_no_stuck` |
| Ad Nauseam cost 5, no stuck value | `trace.rs`, `convert.rs`, `rules.rs` | `convert --adn-fix` | `adn_fix_cost_and_no_stuck` |
| three new lands | `data/cards.json` (Scryfall), `tools/kinds.js`, `src/sim/tables.rs` (generated) | none (new names only) | root `tests/test_new_lands.rs` |

`cargo test --release`: after/ 41 tests pass (adversarial20 4, audit17 10, audit17_api 4, exploration21 7, fixes 12,
overnight18 4); root all pass (`cargo_test_root_final.txt`). Backups of the edited data: `cards_before.json`,
`kinds_before.js`, `tables_before.rs`.

## 7. Open

- **Opponent-turn plays** (section 5): not built.
- **Our own counters in the race**: left out (a pessimism for Necropotence; using one also costs a counter on the big turn).
- **Fierce Guardianship / Deflecting Swat** are not in the opponents' attempt tables (for polymorphs either); the harsh
  variant bounds them. This is the one assumption that flips the verdict.
- **Ad Nauseam** after the fix is still valued from Griselbrand's draw rule on the spot (life and draw count not modelled).
- **Pathway / Verge colours**: Blightstep Pathway and Blazemire Verge are modelled as untapped B/R (Pathway: one colour in
  reality; Verge's red needs a Swamp or Mountain). The final list uses Luxury Suite for the Pathway's slot; Verge is +0.01.
- Dance of the Dead failed in the conversion (exit 2); it is the same engine kind as Animate Dead, so not needed.
- Disrupting Shoal measures +0.32 but is known to be overvalued (research/18): fix its model before trusting it.
- The one-mana blue counters are one kind (CTR_U): Flusterstorm / Swan Song / Dispel / Spell Pierce are not told apart.
- The counters-only pod (3farm) prefers the list without Necropotence by 0.44; if the real pod has little removal, the
  verdict narrows.

## 8. Files

- `README.md`, `progress.md` (timestamped milestones).
- `lists/`: every list measured (`NF`, `N11j`, `N9h`, `P7a`, `P8d` ...); `decks/custom/poly_rog_final.txt` is NF with the
  real names (Demonic Consultation, Tainted Pact for the stand-ins Peer into the Abyss, Yawgmoth's Will).
- `cycle/`: the cycle tables (`cycle_<pod>.json`, `cycle_summary.txt`; `rogsim-after cycle --trials 200000 --seed 20261221`).
- `sens_final.txt` (NF / P7a / N4a / P4a, all variants), `cycle_sens_N4a_P4a.txt`, `sens_N6b_P5e.txt`.
- `screen_quick.txt`, `screen_full.txt`, `screen_adnfix.txt`, `cut_screen_*.txt`, `add_screen_N6b_raw.txt`.
- `runs/full/`: stats, dumps and conversions of the full runs. `runs/quick/`: conversions and stats of the quick runs; their
  per-game dumps (~800 MB) were deleted at the end, so to re-rate a quick list delete its `stats_*.json` and rerun `pipe.py`.
- Glue (no model): `pipe.py`, `screen.py`, `sens.sh`, `tab.py`, `final.py`, `adnfix_pipe.py`, `rerun_adn.sh`; `scryfall/`.

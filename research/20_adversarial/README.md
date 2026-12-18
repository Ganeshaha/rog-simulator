# research/20_adversarial: an adversarial review of research/18_overnight

2026-12-18. Reviewer's job: attack the overnight pick (N3 = `decks/custom/poly_rog_overnight_necro.txt`, 28.72 % in
3farm_removal) and its alternatives, find modelling errors, and find a better list if one exists. Same pipeline and
settings as research/18 (`pipe.py`, `--powderLondon true`, paired seeds, quick = 1 stats seed x 100k + 5 x 2,000 traces,
full = 4 x 100k + 10 x 4,000 traces). Ranking on 3farm_removal; all differences paired, +/- 1 SE.

## Verdict

| list (research/18 label) | research/18 said | verdict |
|---|---|---|
| N3 (Necro + Reanimate/Entomb) | best, 28.72 | **Right that it beats the other overnight lists in the main pod**, but its absolute number was ~1 point low (Otawara bug) and it is not the best list: two swaps add +0.26 (below). |
| N2_nodep_a (no Depletion) | 28.48, close 2nd | Right: still -0.25 +/- 0.03 behind N3 after the fixes. |
| P2 (reanimator, no Necro) | 27.13; ties N3 at Necro x0.65 | **Uncertain, as research/18 said**, but the break-even moved from x0.65 to x0.69 (main pod). At my central Necro factor (~0.73, below) the Necro lists lead by ~0.2; the plausible range (0.57-0.87) spans the break-even. In 2farm and counters-only pods the Poly lists win at any factor below ~0.8 / ~0.92. |
| P0 (poly only) | 26.27 | Right: clearly worst (-2.16 vs N3 at x1, -0.57 at x0.65). |
| "Goryo's / third reanimation spell loses" | -0.87, unexplained | **Wrong**: a scoring bug (class). Corrected, a third and fourth reanimation spell gain. |
| "Buried Alive loses" | | Right, and the reason is cost ({2}{B} sorcery vs Entomb's {B}): attempts by T2 84.6 vs 85.9. |

## Bugs and flaws found (effect in points, 3farm_removal unless stated)

1. **Otawara, Soaring City cost (fixed; `after/src/pod.rs`, scenarios `--otawara-cost`).** The opponents' tables let
   Otawara's channel cost {1}{U} on our turns 1-3. Blue Farm's commanders are Tymna (3 mana, assumed in play from their
   turn 2) and Kraum (5): the channel is {3}{U} on turn 1 and {2}{U} after, payable from their lands and rocks only.
   Gated by a mana check (`otawara_payable`). Effect, full runs rescored: N3 28.72 -> 29.73 (+1.01), N2_nodep_a 28.48 ->
   29.48, P2 27.13 -> 28.31 (+1.18), P0 26.27 -> 27.57 (+1.30). Ranking unchanged; P2-N3 at x0.65 moves from 0.00 to
   +0.17 +/- 0.04, break-even Necro factor 0.65 -> 0.69. The warned-Staff answer still uses the old rule (a warned
   opponent has had a turn to set up), so Staff numbers are unchanged.
2. **Reanimation class (fixed; `src/bin/optimize.rs` class 12 `cls_reanimate2`, `after/src/pod.rs`).** Animate Dead,
   Goryo's Vengeance, Necromancy, Exhume and Shallow Grave were scored with the polymorph table, i.e. as if removal on
   Rograkh stopped them. They now get Reanimate's rule (removal irrelevant, Mental Misstep only for one-mana spells:
   none of these). Reanimate -> Goryo's: -0.87 before, -0.23 +/- 0.05 after (3farm +0.03). No effect on N3/P2 themselves
   (Reanimate only), but research/18 rejected every second reanimation spell because of it. Old tables have no
   `cls_reanimate2` key and map class 12 to class 0, so research/18 results reproduce byte for byte.
3. **after/ trace reader (fixed; `after/src/trace.rs`).** Lines "WIN: Exhume (Lion's Eye Diamond in response discards
   Griselbrand)" were "unknown spell": Exhume lists could not be converted at all, Necromancy lists silently lost those
   games. Now read (hand emptied, LED spent).
4. **Goryo's Vengeance's end-step exile (not fixed, estimated).** The after-model values a "stuck" Griselbrand (resolved,
   no win on the spot) at 0.55 also when Goryo's exiles him at end of turn. Goryo's is ~2.4 % of N4a's winning lines and
   15.5 % of Griselbrand positions are stuck: overstatement ~0.05 points (of N4a's +0.26). The owner's rule "once
   Griselbrand resolves we should just win" makes it smaller still.
5. **Necropotence model (`after/src/necro.rs`), checked and measured.** Correct by the rules: Final Fortune's hand trim to
   7 (CR 514.1), Pact of Negation's upkeep debt, Necrodominance text. Measured its fixed choices on N3 (53,190 samples,
   `necro_sens.py`, new switches `--necro-early`, `--necro-main`, defaults reproduce research/18):
   dig before the big turn 2 / 4 / 6 / **8** / 12 / 16 / 20 cards -> Nmod 0.467 / 0.502 / 0.522 / **0.527** / 0.492 /
   0.387 / 0.246; a main-phase win on the big turn +0.005. So the model's own pessimisms are small (~+2-4 %), not the
   ~10 % I first assumed. What it leaves out is larger and all optimistic: a Necro win is valued 1.0 (Griselbrand's
   on-the-spot win 0.95); there is a full opponent turn cycle between casting Necropotence and the big turn, in which 3
   Blue Farm players (T3-4 decks) can win, and after which they are untapped with full hands on our big turn (Silence
   48/48 lists, Mindbreak Trap 45, Ranger-Captain 43, Grand Abolisher 36; 0.478 of the 0.527 wins hold a free
   counterspell, but one counter is not much against three untapped blue players). My estimate of the factor:
   0.95 x (1 - race ~0.12) x (1 - warned interaction ~0.15) x 1.03 = **~0.73, plausible range 0.57-0.87**.

Other checks that held up: the four overnight deck files match the simulated lists (stand-ins mapped back) and the
owner's rules; Reanimate's rule (8 life is fine at 40, Rograkh not needed, Misstep hits it and Entomb); no graveyard
hate in the 48 Blue Farm lists; Entomb modelled at sorcery speed only (a pessimism: it is an instant, end-of-turn Entomb
is not modelled); the Griselbrand mulligan rule is followed; the plan search (`plan.rs find_best`) prefers non-Necro
lines at equal risk up to turn 2, which is reasonable. Reproduction: research/18 pod tables regenerated byte-identical;
N3 rescored with the new class tables gives 28.72 / 38.51 / 35.56 as before.

## Best list: `decks/custom/poly_rog_reviewed.txt` (N4a)

N3 with **Tarnished Citadel -> Exhume** and **Flusterstorm -> Goryo's Vengeance**. Full runs, corrected model
(`pods_otacost`), Necro x1:

| list | 3farm_removal | 2farm_removal | 3farm | d main vs N3 | byT2 attempts | kept <= 5 |
|---|---|---|---|---|---|---|
| **N4a (reviewed)** | **29.99** | 39.81 | 35.58 | **+0.26 +/- 0.03** (2farm +0.27, 3farm +0.02) | 85.5 | 27.0 |
| N4c (N4a + Luxury Suite -> Animate Dead) | 30.00 | 39.77 | 35.46 | +0.27 (3farm -0.10) | 84.9 | 27.7 |
| N3 (overnight pick) | 29.73 | 39.53 | 35.56 | | 85.8 | 26.7 |
| N2_nodep_a | 29.48 | 39.17 | 35.19 | -0.25 | 85.2 | 27.0 |
| N0 | 28.76 | 38.25 | 34.99 | -0.97 | 85.1 | 27.6 |
| P4a (P2 + Shivan Reef -> Goryo's, Tarnished Citadel -> Exhume) | 28.62 | 38.58 | 35.23 | -1.11 | 78.5 | 33.3 |
| P2 | 28.31 | 38.33 | 35.27 | -1.42 | 79.1 | 32.7 |
| P0 | 27.57 | 37.56 | 35.27 | -2.16 | 77.5 | 33.0 |

Necro x0.65: N4a 28.53 (+0.38 vs N3 28.14), P4a 28.62, P2 28.31. P4a - N4a by factor (main pod): x0.6 +0.31, x0.65
+0.10, x0.7 -0.11, x0.75 -0.32, x0.8 -0.53, x0.9 -0.95, x1 -1.37 (+/- 0.04); break-even ~0.67. N4c ties N4a in the main
pod but is worse in the counters-only pod and less consistent, so N4a is the pick. If the owner rejects Necropotence,
the Poly-side equivalent is `research/20_adversarial/lists/P4a.txt` (+0.31 over P2); the same two reanimation cards
help both shells.

Quick screens (d main vs N3, pods_otacost):
- **Fewer lands do not help.** -2 lands (+Swan Song, Arcane Signet) -0.05 +/- 0.06; -4 -0.24 +/- 0.09; -6 -0.72 +/- 0.07
  (hands of 5 or fewer rise 26.7 -> 33.0 %). The field's ~23 lands are not comparable: Rograkh's free-mana pieces and the
  rituals need land drops here.
- Tarnished Citadel's slot: Swan Song -0.02, Vexing Bauble -0.04, Infernal Plunge -0.09, Gitaxian Probe -0.11, Arcane
  Signet -0.03, Steam Vents +0.02, a B/R land standing in for Blazemire Verge / Blightstep Pathway +0.04 +/- 0.03 (all
  noise); Exhume +0.16 +/- 0.04; Goryo's / Animate Dead +0.11; Necromancy -0.06; Buried Alive (extra) -0.14.
- Goryo's for Flusterstorm +0.12 +/- 0.04, Luxury Suite +0.11, Dispel +0.06.
- P3 (N3 with Necropotence -> Proteus Staff, Borne -> Swan Song, Final Fortune -> Jeweled Amulet) ties P2 (+0.01).
- The N3 cut screen with the corrected tables (`cut_screen_N3.txt`) barely moves; the weakest cards are Tarnished
  Citadel 0.17, Dispel and Flusterstorm 0.19, which is where the two swaps came from.

## Not resolved

- **Necropotence's real value.** Everything between "N lists ahead" and "P lists ahead" hangs on a factor the model
  cannot measure (opponent turn cycle, race, big-turn interaction); my 0.73 is a judgment, the break-even is 0.67-0.69.
- Emergence Zone (flash lands, opponent-turn plays), end-of-turn Entomb and Goryo's: need opponent-turn actions in the
  engine; not done.
- Blazemire Verge, Blightstep Pathway, Raucous Theater are not in `data/cards.json`; only approximated (+0.04, noise).
- Exhume's symmetry (opponents return a creature) is not modelled; Blue Farm graveyards are near empty on turns 1-2.
- Demonic Consultation / Tainted Pact as Necro-turn enabler tutors are excluded (pessimism, unmeasured, small).
- More lands than N3 were not tested.

## Ideas for the next round

1. Model the Necropotence turn cycle in the engine: opponents' turn (their win chance by turn from the Blue Farm data,
   their answers to an enchantment / to the big turn), instead of a flat factor. This decides N vs P.
2. Opponent-turn actions: end-of-turn Entomb, Goryo's at instant speed, Emergence Zone.
3. Goryo's: value a stuck Griselbrand at ~0 when Goryo's exiles him (bug 4).
4. Add the missing lands to `data/cards.json` and test them properly.
5. With two extra reanimation spells the deck is a reanimator with Necro backup: rerun the swap search (cut screen + add
   screen) around N4a, including a fifth reanimation target line and Unmask/Thoughtseize-style protection.

## Files

- Engine changes: `after/src/pod.rs` (Otawara cost gate, class 12), `after/src/main.rs` (`--otawara-cost`,
  `--necro-early`, `--necro-main`), `after/src/rules.rs`, `after/src/verify.rs`, `after/src/necro.rs` (switches),
  `after/src/trace.rs` (LED-discard lines), `src/bin/optimize.rs` (class 12). Tests: `after/tests/adversarial20.rs`
  (new), `after/tests/fixes.rs` (example updated), `optimize` test `reanimate2_class`. `cargo test --release` passes in
  both packages.
- Tables: `pods_ota13/` (research/18 tables + class 12; old classes identical), `pods_otacost/` (with the Otawara cost;
  all numbers above).
- Runs: `runs/quick`, `runs/full` (research/18 full runs rescored + N4a, N4c, P4a), `runs_otacost/` (research/18 full
  runs rescored); lists in `lists/`; glue `pipe.py`, `report.py`, `rescore.py`, `queue.sh`, `necro_sens.py`, `mk.py`.

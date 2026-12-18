# research/28_field: a field pod from real TopDeck tables, Flare of Duplication as protection, Tainted Pact as a real card

2026-12-18. Everything here is full size and paired unless a row says "quick". Lists are the simulated lists with the
stand-ins (Peer into the Abyss for a held Demonic Consultation, Yawgmoth's Will for a held Tainted Pact).

## 1. The field re-rank of the Poly-Reanimator and the Hybrid (10:20)

Runs: research/25's full runs `P7a_ww` (Poly-Reanimator, `decks/custom/poly_rog_final_v2.txt` with Peer into the Abyss
for Demonic Consultation) and `NF_ww` (Hybrid, `decks/custom/poly_rog_final.txt` with both stand-ins), research/25's V
tables, mulligan thresholds simulated per list, 4 stats seeds x 100k games, traces as research/21. The field pods are
rescored from the same games (same seeds), so all differences are paired. `field_main.sh` added them.

`field_removal`: each trial draws one of 25,461 observed TopDeck tables (research/27_topdeck/field), all three opponents
play their real lists under the rules the Blue Farm pods use. `field_removal_x` is a sensitivity variant (see section 2).

Win rate %, Necropotence by the turn-cycle model (central):

| List | field_removal | 3farm_removal | 2farm_removal | 3farm | field_removal_x |
|---|---|---|---|---|---|
| Poly-Reanimator (P7a) | **47.74** ± 0.03 | 33.00 ± 0.03 | 44.08 ± 0.03 | 39.64 ± 0.03 | 41.77 ± 0.03 |
| Hybrid (NF) | 46.81 ± 0.04 | 32.59 ± 0.03 | 43.33 ± 0.04 | 38.52 ± 0.04 | 41.19 ± 0.04 |
| Hybrid − Poly-Reanimator | **−0.93 ± 0.05** | −0.41 ± 0.04 | −0.75 ± 0.05 | −1.11 ± 0.05 | −0.58 ± 0.05 |

With `--race-before` (an opponent's Oracle / Consultation / Ad Nauseam win before our turn counted against us), together
with the cycle model (`rate --necro-cycle DIRS --race-before DIRS`, as research/26; reproduces its 31.82 / 32.16 / +0.34):

| List | field_removal | 3farm_removal | 2farm_removal | 3farm | field_removal_x |
|---|---|---|---|---|---|
| Poly-Reanimator (P7a) | **46.98** ± 0.03 | 32.16 ± 0.03 | 42.48 ± 0.03 | 38.58 ± 0.03 | 41.16 ± 0.03 |
| Hybrid (NF) | 46.11 ± 0.04 | 31.82 ± 0.03 | 41.87 ± 0.04 | 37.56 ± 0.04 | 40.64 ± 0.04 |
| Hybrid − Poly-Reanimator | **−0.87 ± 0.05** | −0.34 ± 0.04 | −0.61 ± 0.05 | −1.02 ± 0.05 | −0.53 ± 0.05 |

(A first version of this table, sent at 10:20, ran `--race-before` without `--necro-cycle`: the Hybrid's Necropotence was
then scored by the flat model, not the cycle model, which gave the Hybrid 32.47 in 3farm_removal and 46.50 in the field.
Those numbers are wrong; the ones above are right. The Poly-Reanimator has no Necropotence and was unaffected.)

Answer: **the Poly-Reanimator stays ahead in the field**, by 0.9 points (also 0.9 with the race counted before our turn). The
field is softer than three Blue Farm seats (its free and paid counters sit near 2farm level), so the win rates are higher
and the Hybrid's Necropotence big turn, which pays most against heavy interaction, is worth less. The Poly-Reanimator leads
in every column, with and without the race.

## 2. Summary of everything else (11:10)

- **Re-rank in the field** (section 5): the best list does not change. Poly-Reanimator 47.74, then Pure Poly 47.35 (it
  moves up from fifth: −0.39 in the field against −1.68 in 3farm_removal), Poly-Reanimator + Ad Nauseam 47.25, Hybrid
  46.81, Hybrid without depletion lands 46.21, Poly + Necro 45.35.
- **Tainted Pact as the real card in the Poly-Reanimator** (section 4): Steam Vents → Tainted Pact is the best swap:
  +0.20 ± 0.03 in the field, +0.12 ± 0.02 in 3farm_removal, positive in every pod. Most of its value comes after Griselbrand;
  casting it before him adds +0.15 ± 0.04 over holding it.
- **Flare of Duplication as protection** (section 3): it earns a slot against Blue Farm (Steam Vents → Flare +0.17 ± 0.01
  in 3farm_removal) but is worth little in the softer field (+0.07 ± 0.02). With Tainted Pact already in for Steam Vents,
  Flare for Luxury Suite adds +0.08 ± 0.04 in 3farm_removal and −0.04 ± 0.06 in the field.
- **Scheming Symmetry's slot** (coordinator's question, quick screen): Symmetry → Tainted Pact −0.53 ± 0.07, Symmetry →
  Dispel −0.70 ± 0.07 in 3farm_removal (field −0.60 / −0.87). These measure what the model credits Symmetry with, not its true
  value: the engine plays it as Imperial Seal and gives the opponent no tutor.
- New lists: `decks/custom/poly_rog_final_v3_pact.txt` (Poly-Reanimator, Steam Vents → Tainted Pact; best in the field)
  and `decks/custom/poly_rog_final_v3_pact_flare.txt` (also Luxury Suite → Flare; best Flare version, ahead of final v2 in
  every pod). Both use the real names; simulated as research/28_field/lists/TPa.txt and CPb.txt (Peer into the Abyss for the
  held Demonic Consultation).

## 3. Flare of Duplication as protection

### Model (owner rulings 2026-12-18)

- Flare is free when we sacrifice a nontoken red creature: in these lists only Rograkh. It copies an instant or sorcery
  (never an enchantment). The copy of our spell resolves if the original is countered, and it can copy an opponent's
  counterspell retargeted at that counterspell. So it protects any spell, Necropotence and the Breach line included.
- Free Flare (Rograkh on the battlefield and not needed by the line: Necropotence, reanimation, Entomb, Breach / LED, Oracle)
  is a free counterspell: bit P_FLARE, level "free". On polymorph and Proteus Staff lines Rograkh is the target, so Flare
  only counts when {1}{R}{R} is spare after the line: bit P_FLARE_HARD, level "paid". Both count as "strong" in the pod
  model's cells (like Force of Negation) and in after/'s Necropotence big turn (`PROT_STRONG`).
- Flare copying Entomb or a tutor is not modelled: a copied Entomb adds nothing (Griselbrand is the only target), and a copied
  tutor would need a second free card choice in one step, which the engine's line search does not have. Not simple and not
  clearly worth it.
- Known approximations: hard-cast Flare on a polymorph line is counted as strong though it cannot answer removal on Rograkh
  (rare: three spare mana in about 1% of attempts); Rograkh sacrificed to Flare before a Necropotence big turn is not removed
  from that turn's bodies; Flare is not in the "free draw" set of the V tables (V slightly low for hands with it).
- `--flareProt false` gives research/16's model (Flare only copies a ritual). A list without Flare is the same either way.

### Engine changes

- src/sim/mod.rs: the protection mask is now `Bk = u32` (was u16, full). Bits 0..15 unchanged; P_FLARE = 1<<16,
  P_FLARE_HARD = 1<<17; `pb(k)`, `flare_mode`, `backup_mask(…, flare)`, Cfg `flareProt` (default true), Ctx `flare_prot`.
  Also Cfg `digLog` (default false, log only): the game log names each card a Tainted Pact / Consultation dig exiles.
- src/sim/expand.rs, plan.rs, game.rs, ww.rs, src/bin/optimize.rs: Bk everywhere the mask is carried; the Flare mode per
  line (free only when the line does not need Rograkh). The pod dumps store `prot_cell(bk)` (8 bits), so the dump format, the
  ww tables and after/'s readers are unchanged.
- after/src/necro.rs: Flare in `PROT_STRONG`.
- Tests: tests/test_flare28.rs (3), after/tests/field28.rs (5). All suites pass: root 56, after/ 48
  (research/28_field/cargo_test_root.txt, cargo_test_after.txt).

### Default unchanged

Old and new binaries give byte-identical results for lists without Flare: P7a's stats dump and json (seed 101, 100k games,
3farm_removal) equal research/21's `P7a_ww/dump_3farm_removal_101.bin`; NF's dump and a 2000-game NF trace are identical;
after/ convert of the trace, the Blue Farm scenario and cycle tables, and `rate` tables (with --necro-cycle, --race-before,
--diff, --dd) are identical. Rechecked with the final binaries at 11:05. The FPa list with `--flareProt false` equals the old
binary.

### Results

Quick screen (1 stats seed, 5 trace seeds; paired with research/26's V26_P7a / V26_NF; cycle central):

| Swap | 3farm_removal | 2farm_removal | 3farm | field_removal | field_removal_x |
|---|---|---|---|---|---|
| Poly-Reanimator: Steam Vents → Flare | +0.18 ± 0.03 | +0.13 ± 0.05 | +0.07 ± 0.04 | +0.08 ± 0.05 | +0.10 ± 0.04 |
| Luxury Suite → Flare | +0.16 ± 0.04 | +0.11 ± 0.05 | +0.08 ± 0.04 | +0.07 ± 0.05 | +0.10 ± 0.05 |
| Ebon Stronghold → Flare | +0.09 ± 0.04 | −0.00 ± 0.06 | −0.03 ± 0.05 | −0.05 ± 0.06 | +0.02 ± 0.05 |
| Proteus Staff → Flare | +0.21 ± 0.03 | +0.12 ± 0.04 | +0.01 ± 0.04 | −0.03 ± 0.04 | −0.03 ± 0.04 |
| Diabolic Intent → Flare | +0.01 ± 0.05 | −0.12 ± 0.06 | +0.03 ± 0.06 | −0.15 ± 0.07 | −0.06 ± 0.06 |
| Redirect Lightning → Flare | +0.12 ± 0.03 | +0.05 ± 0.04 | +0.03 ± 0.03 | +0.02 ± 0.04 | +0.05 ± 0.04 |
| Hybrid: Sandstone Needle → Flare | +0.05 ± 0.07 | −0.18 ± 0.08 | −0.24 ± 0.07 | −0.28 ± 0.09 | −0.15 ± 0.08 |
| Luxury Suite → Flare | +0.16 ± 0.04 | +0.03 ± 0.06 | +0.05 ± 0.05 | −0.02 ± 0.06 | +0.04 ± 0.05 |
| Blackcleave Cliffs → Flare | +0.16 ± 0.08 | +0.04 ± 0.11 | +0.06 ± 0.08 | −0.02 ± 0.11 | +0.04 ± 0.10 |
| Diabolic Intent → Flare | +0.04 ± 0.04 | −0.16 ± 0.06 | +0.02 ± 0.05 | −0.22 ± 0.07 | −0.12 ± 0.06 |
| Dispel → Flare | +0.25 ± 0.04 | +0.22 ± 0.06 | +0.18 ± 0.05 | +0.20 ± 0.06 | +0.22 ± 0.05 |
| Redirect Lightning → Flare | +0.16 ± 0.03 | +0.09 ± 0.04 | +0.05 ± 0.03 | +0.06 ± 0.04 | +0.10 ± 0.04 |

Full size (4 x 100k stats games, research/21's trace seeds), paired:

| List | 3farm_removal | 2farm_removal | 3farm | field_removal | field_removal_x |
|---|---|---|---|---|---|
| Poly-Reanimator, Steam Vents → Flare (FPa) − Poly-Reanimator | +0.17 ± 0.01 | +0.12 ± 0.01 | +0.07 ± 0.01 | +0.07 ± 0.02 | +0.09 ± 0.01 |
| Poly-Reanimator, Proteus Staff → Flare (FPd) − Poly-Reanimator | +0.19 ± 0.01 | +0.09 ± 0.02 | −0.02 ± 0.01 | −0.05 ± 0.02 | −0.05 ± 0.01 |
| Hybrid, Dispel → Flare (FNe) − Hybrid | +0.21 ± 0.02 | +0.16 ± 0.03 | +0.12 ± 0.03 | +0.13 ± 0.04 | +0.17 ± 0.03 |
| Tainted Pact for Steam Vents + Flare for Luxury Suite (CPb) − Poly-Reanimator | +0.20 ± 0.04 | +0.20 ± 0.05 | +0.07 ± 0.04 | +0.16 ± 0.05 | +0.18 ± 0.04 |
| Tainted Pact for Steam Vents + Flare for Proteus Staff (CPd) − Poly-Reanimator | +0.29 ± 0.04 | +0.24 ± 0.04 | +0.12 ± 0.04 | +0.10 ± 0.04 | +0.08 ± 0.04 |
| CPb − Tainted Pact only (TPa) | +0.08 ± 0.04 | +0.02 ± 0.06 | −0.08 ± 0.05 | −0.04 ± 0.06 | +0.02 ± 0.05 |
| CPd − Tainted Pact only (TPa) | +0.17 ± 0.04 | +0.05 ± 0.05 | −0.03 ± 0.05 | −0.10 ± 0.05 | −0.08 ± 0.05 |

With `--race-before` every row moves by 0.02 at most.

Answer: Flare is now a real gain against Blue Farm (+0.17 to +0.21 in 3farm_removal, against research/16's −0.25 to −1.0
with the ritual-only model): free on the reanimation and Breach lines, it raises resolves by turn 3 by about 0.2 points
(31.77 → 31.96). In the field, where counters are rarer, it is worth about +0.07 alone and nothing on top of Tainted Pact.
The best Flare version over all pods is CPb (`decks/custom/poly_rog_final_v3_pact_flare.txt`); CPd is best in
3farm_removal (+0.29) but weaker in the field. In the Hybrid, Dispel → Flare is +0.21 / +0.13 (field); the Hybrid still
trails the Poly-Reanimator.

## 4. Tainted Pact as a real card in the Poly-Reanimator

Tainted Pact is in the list as itself (not the Yawgmoth's Will stand-in) and the engine may cast it before Griselbrand as a
tutor; its dig stops at any card that gives a line no later, no riskier and as real as the one planned (research/23's NF_pact
rule). After Griselbrand, after/ counts it like Demonic Consultation (Praetor's Grasp an opponent's Thassa's Oracle).
Demonic Consultation stays held (stand-in Peer into the Abyss). Weakest slots from research/26's screen, plus the
coordinator's Scheming Symmetry swaps.

Quick screen (paired with V26_P7a; cycle central):

| Swap | 3farm_removal | 2farm_removal | 3farm | field_removal | field_removal_x |
|---|---|---|---|---|---|
| Steam Vents → Tainted Pact (TPa) | +0.13 ± 0.03 | +0.20 ± 0.05 | +0.16 ± 0.04 | +0.22 ± 0.05 | +0.18 ± 0.04 |
| Luxury Suite → Tainted Pact | +0.08 ± 0.04 | +0.13 ± 0.06 | +0.13 ± 0.05 | +0.16 ± 0.06 | +0.12 ± 0.05 |
| Proteus Staff → Tainted Pact (TPc) | +0.14 ± 0.02 | +0.16 ± 0.03 | −0.00 ± 0.03 | +0.07 ± 0.03 | +0.02 ± 0.03 |
| Ebon Stronghold → Tainted Pact | +0.01 ± 0.03 | +0.02 ± 0.04 | −0.06 ± 0.03 | +0.01 ± 0.04 | +0.05 ± 0.03 |
| Diabolic Intent → Tainted Pact | −0.01 ± 0.04 | −0.01 ± 0.05 | +0.07 ± 0.04 | +0.01 ± 0.05 | +0.04 ± 0.05 |
| Redirect Lightning → Tainted Pact | +0.06 ± 0.06 | +0.09 ± 0.08 | +0.08 ± 0.07 | +0.12 ± 0.09 | +0.08 ± 0.07 |
| Scheming Symmetry → Tainted Pact | −0.53 ± 0.07 | −0.62 ± 0.08 | −0.45 ± 0.08 | −0.60 ± 0.08 | −0.57 ± 0.08 |
| Scheming Symmetry → Dispel | −0.70 ± 0.07 | −0.85 ± 0.08 | −0.66 ± 0.08 | −0.87 ± 0.08 | −0.80 ± 0.08 |

(The Symmetry rows measure what the model credits Symmetry with. The engine plays it as Imperial Seal; the real card also
gives one opponent a tutor, which is not modelled, so the true cost of cutting it is smaller than these numbers.)

Full size, paired with the Poly-Reanimator (P7a_ww):

| List | 3farm_removal | 2farm_removal | 3farm | field_removal | field_removal_x |
|---|---|---|---|---|---|
| Steam Vents → Tainted Pact (TPa) | **+0.12 ± 0.02** | +0.19 ± 0.03 | +0.15 ± 0.02 | **+0.20 ± 0.03** | +0.16 ± 0.03 |
| Proteus Staff → Tainted Pact (TPc) | +0.10 ± 0.01 | +0.11 ± 0.02 | −0.05 ± 0.02 | +0.01 ± 0.02 | −0.03 ± 0.02 |
| Steam Vents → held Tainted Pact (stand-in Yawgmoth's Will, HPa) | −0.02 ± 0.03 | +0.03 ± 0.04 | −0.04 ± 0.04 | +0.06 ± 0.04 | +0.04 ± 0.04 |
| TPa − HPa (casting it before Griselbrand) | +0.15 ± 0.04 | +0.16 ± 0.04 | +0.19 ± 0.04 | +0.14 ± 0.05 | +0.12 ± 0.04 |

With `--race-before`: TPa +0.12 ± 0.02 in 3farm_removal and +0.20 ± 0.03 in the field.

**The engine's reason, in a line:** cast before Griselbrand (2.5% of games; 59% of casts on turn 2; 44% from a hand of five or fewer) it
digs about 19 cards (median 12) and finds a polymorph effect in about 41% of casts (Transmogrify, Polymorph, Divergent
Transformations, Reality Scramble, Lukka, Chaos Mutation), a reanimation spell in about 13% and Lion's Eye Diamond in 5%; the
price is that a cast exiles a reanimation spell half the time, a polymorph 43%, a Breach / LED / Brain Freeze piece 34%, and
in about one cast in five it passes Griselbrand and the game is lost (no Necropotence here); after Griselbrand it is a second
Oracle-exile piece, which lifts the on-the-spot win from 81.3% to 82.5%. Held only, the after-Griselbrand gain just pays for
the dead card before him (−0.02); the early casts, in hands with no surer line (77% of them go on to an attempt), add the rest.
(Source: 20,000 traced games of TPa with `--digLog true`, research/28_field/progress.md; resolves by turn 3: P7a 31.77,
HPa 31.44, TPa 31.69.)

Not modelled: taking Griselbrand himself with Pact (the dig treats him as exiled).

## 5. Re-rank in the field

Full runs paired with the Poly-Reanimator (research/21_exploration/runs/full; P0_ww and N0_ww are new runs of research/23's
Pure Poly and Poly + Necro under the mulligans by V: P7a's V table for P0, NF's for N0). Win rate %, cycle central:

| List | field_removal | 3farm_removal | 2farm_removal | 3farm | vs Poly-Reanimator, field | 3farm_removal | 2farm_removal |
|---|---|---|---|---|---|---|---|
| Poly-Reanimator (P7a) | **47.74** | **33.00** | **44.08** | 39.64 | | | |
| Pure Poly (P0) | 47.35 | 31.32 | 42.80 | **40.74** | −0.39 ± 0.03 | −1.68 ± 0.03 | −1.28 ± 0.03 |
| Poly-Reanimator + Ad Nauseam (P8d) | 47.25 | 32.75 | 43.65 | 39.39 | −0.49 ± 0.03 | −0.25 ± 0.02 | −0.43 ± 0.03 |
| Hybrid (NF) | 46.81 | 32.59 | 43.33 | 38.52 | −0.93 ± 0.05 | −0.41 ± 0.04 | −0.75 ± 0.05 |
| Hybrid, no depletion lands (ND_held) | 46.21 | 32.23 | 42.79 | 37.91 | −1.53 ± 0.05 | −0.77 ± 0.04 | −1.29 ± 0.05 |
| Poly + Necro (N0) | 45.35 | 30.65 | 41.27 | 38.26 | −2.39 ± 0.05 | −2.35 ± 0.04 | −2.81 ± 0.05 |
| Poly-Reanimator + Tainted Pact (TPa) | 47.94 | 33.12 | 44.26 | 39.78 | +0.20 ± 0.03 | +0.12 ± 0.02 | +0.19 ± 0.03 |
| Poly-Reanimator + Tainted Pact + Flare (CPb) | 47.90 | 33.21 | 44.28 | 39.71 | +0.16 ± 0.05 | +0.20 ± 0.04 | +0.20 ± 0.05 |

SEs of the single rates: 0.03 to 0.04. With `--race-before` (and the cycle model), vs the Poly-Reanimator, field /
3farm_removal / 2farm_removal: Pure Poly −0.41 / −1.66 / −1.29; + Ad Nauseam −0.45 / −0.21 / −0.34; Hybrid −0.87 / −0.34 /
−0.61; no depletion −1.42 / −0.67 / −1.08; Poly + Necro −2.30 / −2.23 / −2.59. Full tables: rerank_central.txt,
rerank_race.txt, rerank_diff.txt, rerank_diff_race.txt.

Answer: ranked by the field, the best list is unchanged (the Poly-Reanimator; with Tainted Pact for Steam Vents it gains
0.2). The order below it changes: Pure Poly climbs from fifth to second, since the field has far less of the removal and free
counters that punish a list with no reanimation backup; the Necropotence lists fall further behind.

## 6. The field mode

- `rogsim-after scenarios --field research/27_topdeck/field/field.json --field-cards research/27_topdeck/field/cards_field.json
  [--field-extra]` and the same for `cycle`. Each trial draws one of the 25,461 observed tables; the three seats get those
  real lists (8,424 decks, 98 or 99 cards; `Pod::new_field` accepts both) and play them through the same rules as the Blue
  Farm pods. Cards without a flag are passive; the 16 names missing from the card data are blank non-lands.
- Files: research/28_field/pods/scn_field_removal{,_qlow,_qhigh}.json, scn_field_removal_x{…}; research/28_field/cycle/
  cycle_field_removal.json, cycle_field_removal_x.json (200k trials, --otawara --otawara-cost, default seeds). The Blue Farm
  tables regenerate byte for byte.
- `field_removal_x` (sensitivity, `--field-extra`): also counts 2-mana counters, Daze and early Fierce Guardianship /
  Deflecting Swat from non-Blue-Farm commanders.
- Pipeline: research/21_exploration/pipe.py adds field_removal and field_removal_x (tables from $FIELD_PODS, default
  research/28_field/pods; FIELD=0 leaves them out); `rate` shows them after the three old columns when every list has them
  (rate::OPT_PODS); `--necro-cycle` / `--race-before` take comma-separated folders. winrate's `PODS3` (the older table) is
  unchanged.
- Known gaps, not fixed: stax and graveyard hate in the field are not in play; in the cycle race only Thassa's Oracle,
  Demonic Consultation and Ad Nauseam wins count, not other combo decks' wins.
- Field level: free and paid counters per attempt are close to the 2farm pod's (polymorph, blue, turn 2: free 0.52 / paid 1.02
  against 0.55 / 1.26); the race before our turn is 0.8% / 3.2% / 7.5% by turns 1 / 2 / 3.

## Files

- Scripts (glue): field_main.sh, flare_screen.sh, pact_screen.sh, screen2.sh, full.sh, full2.sh, quick.sh, run.sh.
- Lists: lists/FP*.txt, FN*.txt (Flare), TP*.txt, TDg.txt, HPa.txt (Tainted Pact), CPb.txt, CPd.txt (both), P0.txt, N0.txt.
- Runs: research/21_exploration/runs/quick/V28_*, runs/full/F28_*, P0_ww, N0_ww (field pods added to P7a_ww, NF_ww, P8d_ww,
  ND_held_ww).

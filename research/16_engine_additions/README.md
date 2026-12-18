# 16: natural Underworld Breach win, Demonic Consultation held for the right targets, Flare of Duplication

Three additions to the engine, and what they change for the recommended list (research/15_review) and for B1, the
polymorph-only list. The full table is in `quick.txt`.

## In short

| Question | Answer |
|---|---|
| Play Flare of Duplication? | **No.** It loses in every list and every slot tried, by 0.25 to 0.9 points of win rate (5 to 40 standard errors). |
| Cast Demonic Consultation now that the engine only names Necropotence or a Breach piece with it? | **Still no.** Holding it (only using it after Griselbrand) is worth 0.25 to 0.55 points more. The review's way of measuring it as a held card stays right. |
| Did the gap between the Necropotence list and polymorph only change? | **Barely.** +0.06 to +0.09 points toward the Necropotence list, so the review's conclusion stands. |
| How often is the natural Breach the attempt? | In 0.08 to 0.12 % of games. It resolves in 0.03 to 0.05 %, worth at most about +0.03 points. |

No full-size run was made. No comparison that could change the list was within three standard errors.

## What was added

**Natural Underworld Breach win** (`--breachWin`, on by default).
- The line: cast Underworld Breach ({1}{R}) with Lion's Eye Diamond (in hand or on the battlefield) and Brain Freeze in
  reach. Once the Diamond is cracked there must be at least 6 cards in the graveyard besides the Diamond and Brain Freeze.
  Brain Freeze and the Diamond then loop by escape, and Mnemonic Betrayal or Praetor's Grasp finds Thassa's Oracle.
- The line needs a finisher that has not been exiled.
- Tutors can fetch every piece, top-of-library tutors included. Beseech the Mirror (bargained) can cast the Breach.
- The mulligan keeps hands that hold the line, also when Griselbrand is in the hand.
- The opponents get the same chance to stop it as they have against Necropotence.
- A resolved natural Breach counts as a win, scored like a Griselbrand that wins on the spot (0.95).
- Results show it separately:
  - `NATURAL BREACH:` in traces;
  - `breach` and `resolvesBreach` in the `optimize` JSON;
  - bit 16 of the per-game result word, which is now 32 bits;
  - byte 2 bit 2 of a lab result, with a `breach` trace filter in the lab.
- With the flag off, the four cards become blanks again and the engine plays exactly as before.

**Demonic Consultation held for the right targets** (`--consultSafe`, on by default). Demonic Consultation is cast
before Griselbrand only to name Necropotence or a Breach piece, never for a polymorph. A polymorph needs Griselbrand to
stay in the library, and Consultation risks exiling it. Tainted Pact is unchanged.

**Flare of Duplication.**
- It copies a ritual by sacrificing Rograkh. Recasting Rograkh then costs {2}.
- It cannot be used together with Culling the Weak, because there is only one creature to sacrifice.
- A polymorph afterwards needs Rograkh back on the battlefield. Necropotence and the Breach do not.
- It is not counted as protection.

**Also:**
- Trace state lines end with `,| pool=<colour mask>:<count> ... gy=<graveyard count>`.
- Tendo Ice Bridge, Crosis's Catacombs and Undiscovered Paradise are read as plain colourless lands (see below).

## How it was checked

**Tests.** `cargo test --release` passes everything, including 6 new tests in `tests/test_breach.rs`:
- a turn-2 Breach through Mystical Tutor;
- no Breach with only 5 graveyard cards, or with both finishers gone;
- with the flag off, the old engine;
- Consultation not cast for a polymorph but cast for Necropotence;
- Flare doubling Desperate Ritual for a turn-1 win;
- Flare not with Culling the Weak.

**Flags off = the old engine.** With `--breachWin false --consultSafe false`, `optimize stats` gave the same numbers as
the engine before these changes in all three pod tables. The only difference is the two new JSON keys, both zero.
3,000-game traces of both lists are identical line for line, apart from the new pool field.

**Traces read by hand.**
- 44 natural Breach wins (37 from the recommended list, 7 from B1). All were legal. For each one, the graveyard count,
  the colours paid and the finisher left in the library were checked.
- 32+ of 49 Flare uses (recommended list with Serum Powder -> Flare, 3,000 games). All were legal.
- An automated scan found no game where Rograkh was sacrificed twice without being recast in between.

**Measurement pipeline.**
- The traces are converted by `rogsim-after convert --with-necro` (`after/`), the Rust port of
  `research/15_review/conv.py`.
- On a trace of this engine (with the new pool field and natural Breach games), `after/verify/dump.py` +
  `rogsim-after verify` found 0 mismatches in every function, including the reading of 1,315 positions and 547
  Necropotence games. Natural Breach games have no `WIN:` line, so neither reader takes them as Griselbrand games. The
  pool field is an unknown card kind to both readers, and both drop it. No change to `after/src` was needed.
- On the same five traces, the Python and Rust conversions give win rates about 0.1 apart. That is sampling noise; the
  rules are identical.
- All lists were then converted with Rust, 30 samples per position. The first Python conversions are kept as
  `pyconv_*.json`.

## Results (quick pass)

Setup:
- `optimize stats`: 100,000 games per pod table, seed 101.
- Traces: 5 x 2,000 games.
- Every list uses the same seeds, so the comparisons are paired.

The table gives win rate (%) in the three pod tables (3farm_removal / 2farm_removal / 3farm). Standard errors are 0.05 to
0.12; paired differences are in `quick.txt`.

| List | T1 | by T2 | Win rate |
|---|---|---|---|
| A2_gamble (the recommended list as the review measured it), old engine | 7.9 | 85.3 | 31.23 / 41.33 / 36.79 |
| A2_gamble, new engine | 7.9 | 85.3 | 31.29 / 41.42 / 36.85 |
| ... with real Demonic Consultation | 8.9 | 87.4 | 31.04 / 40.87 / 36.36 |
| ... with Wishclaw Talisman -> Flare | 8.0 | 84.5 | 30.64 / 40.51 / 36.11 |
| recommended.txt (real Consultation and Tainted Pact), old engine | 8.0 | 86.5 | 30.76 / 40.56 / 36.13 |
| recommended.txt, new engine | 8.8 | 88.2 | 30.91 / 40.71 / 36.22 |
| ... with Consultation held | 7.9 | 86.4 | 31.14 / 41.21 / 36.66 |
| ... with Wishclaw Talisman -> Flare | 9.1 | 87.6 | 30.28 / 39.83 / 35.51 |
| ... with Burnt Offering -> Flare | 8.9 | 88.4 | 30.66 / 40.33 / 35.89 |
| B1, old engine | 6.2 | 78.1 | 28.51 / 38.72 / 35.35 |
| B1, new engine | 6.2 | 78.1 | 28.51 / 38.72 / 35.35 |
| B1 with real Consultation | 6.2 | 78.1 | 28.48 / 38.67 / 35.29 |
| B1 with Wishclaw Talisman -> Flare | 6.3 | 77.7 | 28.24 / 38.30 / 34.97 |

**Flare's slot.**
- The weakest non-core slots came from `optimize cuts --keep tools/poly_core.txt` (`search/`).
- In the recommended list, Burnt Offering costs least (+0.03). It is a blank to the engine; its value is after Griselbrand
  resolves. Next is Wishclaw Talisman (+0.19).
- In B1: Burnt Offering, Peer into the Abyss, Tainted Pact, then Wishclaw Talisman.
- Flare was measured in Wishclaw Talisman's slot, the cheapest card whose value the engine itself measures. In the
  recommended list it was also measured in Burnt Offering's slot.
- In Burnt Offering's slot Flare shows its own value as an engine card: T1 +0.1, by T2 +0.2. Losing Burnt Offering
  costs much more after Griselbrand (Griselbrand wins on the spot 83.0 -> 79.4 %).

**Necropotence against polymorph only.** The gap between A2_gamble and B1 moved by +0.06 / +0.09 / +0.07:
- Necropotence model at full value: +2.72 / +2.61 / +1.44 before, +2.78 / +2.69 / +1.51 now.
- Necropotence model x 0.65: +0.36 / -0.46 / -0.93 before, +0.40 / -0.39 / -0.88 now.

Most of this small change does not come from Breach wins. The new traces name Underworld Breach as its own card, where the
old engine put it in one blank kind with Final Fortune. The Necropotence model reads that kind, so it now knows which card
it is.

## Example games

Natural Breach, recommended list, turn 2. Graveyard after the crack: Imperial Seal and both fetch lands, then the
Diamond's discards (Final Fortune, Blackcleave Cliffs, Personal Tutor), 6 cards. Breach is paid with Underground
Sea and Badlands.

    T1: cast Rograkh
    T1: cast Lion's Eye Diamond
    T1: land Bloodstained Mire or Polluted Delta or Scalding Tarn -> Underground Sea or Watery Grave
    T1: tutor with Imperial Seal or Scheming Symmetry
       fetched Brain Freeze
    T2 upkeep: draw
       drew Brain Freeze
    T2: land Arid Mesa or Wooded Foothills -> Badlands or Blood Crypt
    T2: NATURAL BREACH: cast Underworld Breach -> Underworld Breach from hand; Lion's Eye Diamond already on the battlefield;
        Brain Freeze from hand; 6 graveyard cards besides the Diamond and Brain Freeze once it is cracked; ...

Natural Breach, recommended list, turn 2, from a hand with Demonic Consultation, Diabolic Intent, a five-colour land,
Imperial Seal, Final Fortune, a fetch land and Brain Freeze. Dark Ritual pays for Diabolic Intent (sacrificing Rograkh)
for the Diamond. Imperial Seal finds the Breach. On turn 2 the fetch and the five-colour land pay {1}{R}.

    T1: cast Rograkh / land a five-colour land / cast Dark Ritual / tutor with Diabolic Intent -> Lion's Eye Diamond
    T1: cast Lion's Eye Diamond / tutor with Imperial Seal -> Underworld Breach
    T2: land fetch -> Underground Sea;  NATURAL BREACH (graveyard 4 + 2 cards in hand)

Flare, turn 2.
- Mana: Underground Sea + a five-colour land pay Desperate Ritual (RRR). The Flare copy is free (Rograkh sacrificed) and
  adds RRR, for 6.
- Rograkh is recast for {2}, leaving 4 for Transmogrify on Rograkh.

    T2: land Bloodstained Mire ... -> Underground Sea or Watery Grave
    T2: cast Desperate Ritual or Pyretic Ritual + Flare copy
    T2: cast Rograkh
    T2: WIN: Transmogrify            (state: mana=4 ... | pool=4:4)

Flare, turn 1.
- Mana: Gemstone Caverns (Daze exiled) + a five-colour land pay Cabal Ritual (BBB), and the Flare copy adds BBB, for 6.
  Mox Opal gives no mana: there is no metalcraft.
- Rograkh is recast for {2}. Beseech the Mirror (4) bargains Mox Opal and casts Polymorph for free.

    T1: cast Rograkh / cast Mox Opal / land a five-colour land
    T1: cast Cabal Ritual + Flare copy
    T1: cast Rograkh
    T1: WIN: Beseech the Mirror (bargained) -> Polymorph

## Still simplified

**The Breach line**
- The loop itself is not played out. The line is a win once Breach resolves with the Diamond, Brain Freeze, 6 graveyard
  cards and a finisher in the library or hand. Two things are assumed:
  - the colours for the loop (the Diamond's mana pays the escapes and Brain Freeze);
  - the finisher (Mnemonic Betrayal or Praetor's Grasp taking an opponent's Thassa's Oracle, as the task gave it).
- The graveyard is counted conservatively. Counted:
  - spells cast;
  - fetch lands and sacrificed lands;
  - discards (Mox Diamond, loot effects, the Diamond's own discard of the hand);
  - Entomb and Buried Alive;
  - wheels.
  Not counted: permanents that die in other ways, and cards milled by Demonic Consultation or Tainted Pact. So a few real
  Breach lines are missed, never the other way round.
- The opponents get the Necropotence table's chance to stop the Breach. It has no table of its own.
- The planner takes a natural Breach before a polymorph on the same turn if it is no riskier, like any other real win.

**Consultation and Flare**
- With `--consultSafe`, Consultation is still allowed for Necropotence even though that can exile Griselbrand. The
  measurement says this costs more than it gains.
- Flare is not modelled as protection (copying a counterspell). After Griselbrand it is a dead card.

**Lands**
- Tendo Ice Bridge, Crosis's Catacombs and Undiscovered Paradise are read as plain colourless lands (their colour and
  bounce are not modelled).
- No list uses them; lands that tap Rograkh are not added to any list.

**Not done**
- Hard-casting Griselbrand is not modelled. The task said to leave it out.
- The GUI (`gui/index.html`) has no `breach` filter. Only `gui/server.js`'s card notes were updated.

## Files

- `pipe.py`: the review pipeline for one list:
  `python research/16_engine_additions/pipe.py <quick|full> <label> <list.txt> [off]`.
  - It writes `runs/<mode>/<label>/`, which holds:
    - `stats_<pod>_<seed>.json`;
    - `dump_<pod>_<seed>.bin` (8 bytes per game: result word, chance to resolve);
    - `convg_<seed>.json` (the conversions);
    - `list.txt`.
  - The traces it makes are deleted after conversion.
  - Settings: `CONV=py` uses `conv.py`; `RECONV=1` redoes the conversions; `THREADS` sets the threads for `optimize`.
- `rate.py`: win rates with standard errors.
  - `python research/16_engine_additions/rate.py quick <labels>` prints the table.
  - `--diff A B` gives a paired difference; `--dd A B C D` gives (A - B) - (C - D).
  - `NECRO_FACTOR=0.65` multiplies the Necropotence model.
- `lists/`: the variant lists. `search/`: the `optimize cuts` runs used to pick Flare's slot. `quick.txt`: the quick pass.

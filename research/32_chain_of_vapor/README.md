# research/32: Chain of Vapor as a mana card (2026-12-18)

**Question (owner):** are we underrating Chain of Vapor? It is in all 48 real Rograkh/Silas Breach lists (research/19_web). The
idea: sacrifice lands that are already tapped to bounce our own tapped mana rocks and cast them again, going mana-positive,
"sort of like Rain of Filth".

**Answer: no, not in this deck as the simulator sees it.** Modelled as a mana card, Chain of Vapor loses in every slot tried,
by 0.2 to 0.35 points. It is cast in well under 1% of games: its line needs a tapped rock that is worth recasting *and*
mana still to spend, which almost never happens before the attempt. After Griselbrand it is worth about a fifth of what Rain
of Filth is. Its real job in the Breach lists is interaction (bouncing a blocker, a stax piece or a creature), which is not
modelled here; see "What is not modelled".

## What was modelled

**Engine (Rust, `src/sim`).**
- New kind `CHAIN` (id 206, appended so every other id is unchanged): a blue instant, mana value 1, cost {U}. It is pitchable
  to Force of Will, and Mental Misstep-able in principle (opposing Misstep only ever targets our attempt in the pod model, so
  that changes nothing). It is in `NAME2KEY`, keep priority 40 (like Twiddle / Hidden Strings), and **last** in `WANY_ORDER` /
  `WIS_ORDER`: a tutor takes it only when no other card makes the line (cheap to add, and right: you would never tutor for it
  as a ritual over a real ritual).
- The play (`expand.rs`, `CHAIN`): cast for {U}, return n >= 1 of our own tapped nonland permanents to hand; the first is free,
  each further one sacrifices a tapped land (the least valuable first: colourless, then mono, then two-colour, then rainbow,
  then Ancient Tomb / City of Traitors / depletion lands with counters; `chain_land_worth`). The land goes to the graveyard
  (`gy_add`) and our land count drops. The bounced cards are then in hand and the normal move generator casts them again.
- Targets, by net mana once recast (`chain_yield`): tapped Mana Vault +2, tapped Grim Monolith +1, tapped Sol Ring +1, tapped
  Mox Opal +1 with metalcraft, tapped Mox Amber +1 with a legend in play, tapped Chrome Mox +1 if a card to imprint is in hand,
  tapped Mox Diamond +1 if a land card is in hand. The moxen are no targets while Vexing Bauble is in play. Basalt Monolith,
  the one-mana rocks, signets, talismans (net 0 or less) are not targets.
- **Rograkh is not a target.** Bounced to hand he is recast for {0} with no tax, untapped, but summoning sick: Paradise
  Mantle's ability needs his tap and does nothing while he is sick, and Springleaf Drum has tapped itself on its first use, so
  he nets nothing. (A polymorph that needs him is unaffected either way.) Commander tax and `rog_n` are therefore untouched.
- Variants: only the best 1..k targets (k <= 4, k <= 1 + tapped lands), and only those whose total nets mana after paying
  {U}; nothing is generated otherwise.
- Game log: `T2: cast Chain of Vapor: return Mana Vault, Sol Ring to hand (1 land sacrificed for copies; nets 2 mana once recast)`.

**After-attempt model (`after/`).** After Griselbrand, a drawn Chain of Vapor is counted like a ritual on the rocks the
attempt's state line shows still tapped (`chain_on_rocks`: Mana Vault (recast 1, taps for 3), Sol Ring (1, 2), Grim Monolith
(2, 3), best first, a copy per land; used only if the total nets mana). `Rules::chain` is None unless the trace's lists name
the card, so every other list converts byte-identically. The moxen are left out (their conditions are not in the position),
and the land a copy costs is not taken from Rain of Filth's count (a small optimism; the two are rarely together).

**GUI:** `gui/server.js` KEY_NOTE for CHAIN, `gui/index.html` CHAIN in the 'Rituals' group; `lab.rs` `role_of` already gives
"mana" for it (no change).

**Tests:** `tests/test_chain32.rs` (the kind; Chain bounces a tapped Mana Vault and the line recasts it: 2 mana before, 3
after; a second copy costs the least valuable tapped land, none without a land; nothing generated without a worthwhile
target, without blue mana, for an Opal without metalcraft, or under Vexing Bauble) and `after/tests/chain32.rs`. Root suite
68 passed, after/ suite 52 passed (`cargo_test_root.txt`, `cargo_test_after.txt`).

**Identity:** with lists that do not run the card, everything is byte-identical to the binaries of before (research/30's
`target/release`): `identity.sh` (optimize stats dump + json, 20k games, and a 600-game run trace of Poly-Reanimator + Tainted
Pact: identical); the rough base R32_base equals research/rough's R_TPa in every stats, dump and conversion file; the quick
base Q32_base equals Q30_TPa_tutorprot in all 18 files (`quick_identity.txt`).

Built in `target_chain` / `target_chain_after` because research/30 was still running from `target/release`.

## Results

Base: Poly-Reanimator + Tainted Pact (`research/28_field/lists/TPa.txt`; Demonic Consultation held as the Peer into the Abyss
stand-in). Engine options `--powderLondon true --tutorProt true`, win weights `ww_P7a_3farm_removal.json`, mulligan thresholds
simulated per list; rated with `--necro-cycle research/21_exploration/cycle,research/28_field/cycle`. Win rates in %.
Lists in `lists/`, all pass `mk.py --check`.

The land cut is Luxury Suite: a black-red land with no blue (Chain needs {U}), and the land slot research/28 and research/30
already used for one-card swaps. The rainbow lands are never cut.

### Rough screens (research/rough/rough.sh: 20k stats games, 2 trace seeds)

| list | spot | stuck | by T2 | field_removal | 3farm_removal | 2farm_removal |
|---|---|---|---|---|---|---|
| Poly-Reanimator + Pact (base) | 82.4 | 14.4 | 62.6 | 49.14 | 34.10 | 45.48 |
| Rain of Filth -> Chain of Vapor | 81.2 | 15.5 | 62.1 | 48.78 | 33.85 | 45.15 |
| Proteus Staff -> Chain of Vapor | 82.8 | 13.8 | 61.3 | 48.78 | 33.93 | 45.21 |
| Ricochet Trap -> Chain of Vapor | 82.5 | 14.3 | 62.7 | 48.85 | 33.85 | 45.17 |
| Luxury Suite -> Chain of Vapor | 82.9 | 14.0 | 62.2 | 48.96 | 33.93 | 45.28 |

Paired differences, base minus variant (points; `rough_diff.txt`):

| swap | field_removal | 3farm_removal | 2farm_removal | 3farm |
|---|---|---|---|---|
| Rain of Filth -> Chain | +0.36 +/- 0.09 | +0.25 +/- 0.06 | +0.33 +/- 0.08 | +0.32 +/- 0.07 |
| Proteus Staff -> Chain | +0.36 +/- 0.06 | +0.17 +/- 0.04 | +0.27 +/- 0.05 | +0.29 +/- 0.05 |
| Ricochet Trap -> Chain | +0.29 +/- 0.04 | +0.25 +/- 0.03 | +0.31 +/- 0.04 | +0.28 +/- 0.04 |
| Luxury Suite -> Chain | +0.18 +/- 0.07 | +0.17 +/- 0.05 | +0.20 +/- 0.06 | +0.18 +/- 0.06 |

### Quick test (research/31 protocol: 100k stats games, 5 trace seeds), the closest variant only

| list | spot | stuck | by T2 | field_removal | 3farm_removal | 2farm_removal |
|---|---|---|---|---|---|---|
| Poly-Reanimator + Pact (base, Q32_base = Q30_TPa_tutorprot) | 82.4 | 14.3 | 62.5 | 49.13 | 34.11 | 45.47 |
| Luxury Suite -> Chain of Vapor | 82.9 | 13.9 | 61.9 | 48.88 | 33.88 | 45.21 |

Base minus variant: field_removal **+0.25 +/- 0.04**, 3farm_removal +0.22 +/- 0.03, 2farm_removal +0.26 +/- 0.04, 3farm
+0.25 +/- 0.03 (`quick_diff.txt`). The other three were clearly negative in the rough screens and were not re-run.

### How often Chain of Vapor does anything

From the game logs of each variant (`run_traces.sh`: the quick test's 5 trace seeds x 2,000 games; `tally.py`, `tally.txt`):

| list | Chain in hand at some point (kept, drawn or tutored) | cast | cast on the attempt turn | mana netted per cast | lands sacrificed per cast | still in hand, unused, at the attempt |
|---|---|---|---|---|---|---|
| Rain of Filth -> Chain | 4.4% of games | 0.10% | 0.08% | 1.20 | 0.40 | 3.6% of attempts |
| Proteus Staff -> Chain | 4.2% | 0.10% | 0.08% | 1.20 | 0.40 | 3.6% |
| Ricochet Trap -> Chain | 4.1% | 0.12% | 0.10% | 1.08 | 0.58 | 3.5% |
| Luxury Suite -> Chain | 4.1% | 0.11% | 0.10% | 1.18 | 0.45 | 3.4% |

When Chain is in hand it is cast about once in forty games, and then it nets one mana (rarely two). The card is seldom kept:
its keep priority is low, so mulligans bottom it first and Gemstone Caverns exiles it.

Sample games where it mattered (Proteus Staff -> Chain list, `tmp/tr_staff.txt`; names as the log gives them):

```
--- game 1422: win attempt on turn 1
  T1: cast Rograkh
  T1: land Flooded Strand or Misty Rainforest -> Underground Sea
  T1: cast Chrome Mox [Imperial Seal or Scheming Symmetry]
  T1: cast Mana Vault
  T1: use Mana Vault
  T1: cast Springleaf Drum
  T1: cast Chain of Vapor: return Chrome Mox, Mana Vault to hand (1 land sacrificed for copies; nets 2 mana once recast)
  T1: cast Chrome Mox [Entomb]
  T1: cast Mana Vault
  T1: use Mana Vault
  T1: tutor with Demonic Tutor
     fetched Polymorph
  T1: WIN: Polymorph
--- game 1890: win attempt on turn 2
  T1: cast Rograkh / land fetch -> Underground Sea / cast Mox Amber / cast Wishclaw Talisman / pass
  T2: land Phyrexian Tower
  T2: use Phyrexian Tower (sac)
  T2: tutor with Wishclaw Talisman
     fetched Mana Vault
  T2: cast Mana Vault
  T2: use Mana Vault
  T2: cast Rograkh
  T2: cast Chain of Vapor: return Mox Amber, Mana Vault to hand (1 land sacrificed for copies; nets 2 mana once recast)
  T2: cast Mox Amber
  T2: cast Mana Vault
  T2: use Mana Vault
  T2: WIN: Lukka, Coppercoat Outcast
--- game 1311: win attempt on turn 3 (a Mana Vault left from turn 2, used, bounced and used again)
  T3: land a five-colour land
  T3: use Peat Bog / use Crystal Vein / use Mana Vault
  T3: cast Chain of Vapor: return Mana Vault to hand (0 lands sacrificed for copies; nets 1 mana once recast)
  T3: cast Mana Vault
  T3: use Mana Vault
  T3: tutor with Wishclaw Talisman
     fetched Entomb
  T3: cast Entomb: Griselbrand goes to the graveyard
  T3: WIN: Animate Dead
```

The owner's line does happen (game 1422 is a turn-1 Polymorph that needs it), but rarely.

After Griselbrand (after/ model): converting the Rain -> Chain traces with Chain read as a blank (`--standin`) instead of
as itself moves on-the-spot wins from 80.98% to 81.17%: **Chain is worth ~0.2 points of on-the-spot wins there, Rain of
Filth ~1.2** (82.4 base vs 81.2 without Rain). Rain of Filth turns every land into a black mana; Chain needs a tapped Mana
Vault (or a Sol Ring and a Vault) left over from the attempt.

## Why it loses

- **Before the attempt** the planner already spends every rock it has; a tapped Mana Vault from an earlier turn plus Chain plus
  the {U} and the 1 to recast is a narrow window, and the moxen gain only one mana each. Chain is cast in a fraction of a
  percent of games (above), and is a dead card otherwise. Each of the cards it replaces does something more often: Rain of
  Filth after Griselbrand, Proteus Staff as an attempt, Ricochet Trap as protection, Luxury Suite as a land (cutting it costs
  speed: by T2 62.5 -> 61.9).
- **Sacrificing lands** costs nothing this turn (their mana is in the pool) but the next turn's mana, which matters for the
  many games that attempt on turn 3.
- The owner's "Rain of Filth"-style loop would need several tapped rocks worth recasting at once; the lists have at most Mana
  Vault, Grim Monolith and Sol Ring (+2 / +1 / +1), so even the best case is about +3 mana for a card and two lands.

## What is not modelled (all of it would favour Chain)

- **Chain as interaction:** bouncing an opposing Opposition Agent, a stax piece (Drannith Magistrate, Grand Abolisher-style
  effects), an Orcish Bowmasters before Griselbrand draws, a blocker, or a Rhystic Study; or, in response to removal on Rograkh,
  bouncing him to save the polymorph target for a later turn. This is why the real Breach lists play it: they are
  interaction decks with Breach as the finish. None of it is in the goldfish engine or the pod tables (the pods count
  opponents' interaction against us, not ours against them).
- **Bouncing our own permanents for other reasons:** Lion's Eye Diamond, Lotus Petal and Treasures are gone once used; a
  replayed Mox Diamond / Chrome Mox costs a card; Wishclaw is the opponent's after use.
- **Storm count / Breach fuel:** Chain adds one card to the graveyard like any instant (counted), but its copies are not
  spells cast.
- In the after model: the moxen as targets, and the copy's land against Rain of Filth's count.

## Verdict

Keep Chain of Vapor out of the Poly-Reanimator. As a mana card it is worse than every card it could replace (-0.18 to -0.36
in the rough screens, -0.25 +/- 0.04 on the field for the best slot in the quick test). It would only earn a place as
interaction against a hate-piece-heavy table, which this simulator cannot measure; the owner's own judgement of that is the
deciding input.

Files: `run_rough.sh`, `run_quick.sh`, `run_traces.sh`, `identity.sh`, `tally.py` (glue), `rough_rate.txt`, `rough_diff.txt`,
`quick_rate.txt`, `quick_diff.txt`, `quick_identity.txt`, `tally.txt`, `progress.md`.

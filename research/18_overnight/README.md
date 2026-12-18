# research/18_overnight: the best 98 for Rograkh + Silas Renn, measured by win rate

## Summary (one screen)

**Best list: `decks/custom/poly_rog_overnight_necro.txt`** (label N3). It is the research/15 list A2 (Necropotence +
polymorphs) with three swaps:

- Swan Song -> Reanimate
- Watery Grave -> Entomb
- Underground River -> Sandstone Needle

Simulated win rate against three Blue Farm opponents with creature removal: **28.7% ± 0.03** (400,000 games). That ±
is sampling error only. The honest range is wider, because two modelling choices move it by more than any card does:

- **How often a resolved Necropotence really wins.** This is the "Necropotence factor". At x0.65 the best list falls to
  27.1%.
- **The opponents' model.** Under the opponent model of research/17 (no Otawara, Proteus Staff treated as nearly free)
  the same list is at 30.1%.

So read it as about **27–30%**. N3 is the clear leader as long as you trust the Necropotence model at x1. The win comes
from three things:

- **Reanimation (Entomb + Reanimate), +1.0 points.** A reanimated Griselbrand dodges the creature removal (Otawara,
  Chain of Vapor, Swords) that stops polymorphs on Rograkh.
- **Necropotence.**
- **The fastest attempts of all the lists**: 85.8% of games make an attempt by turn 2.

If Necropotence wins only 65% as often as modelled, the polymorph + reanimation list without Necropotence
(`poly_rog_overnight_reanimator.txt`, P2) ties N3 in the main pod (27.13 vs 27.13) and beats it in the other two pods.

| list (file in decks/custom) | 3 Blue Farm + removal | 2 Blue Farm + passive | 3 Blue Farm, counters | d main vs N3 | Necropotence x0.65, main |
|---|---|---|---|---|---|
| **N3** `poly_rog_overnight_necro.txt` | **28.72 ± 0.03** | 38.51 ± 0.04 | 35.56 ± 0.03 | – | 27.13 ± 0.03 |
| N2_nodep_a `poly_rog_overnight_no_depletion.txt` | 28.48 ± 0.03 | 38.16 ± 0.04 | 35.19 ± 0.03 | −0.24 ± 0.03 | 26.95 ± 0.03 |
| P2 `poly_rog_overnight_reanimator.txt` | 27.13 ± 0.03 | 37.14 ± 0.03 | 35.27 ± 0.03 | −1.59 ± 0.04 | 27.13 ± 0.03 (tie) |
| P0 `poly_rog_overnight_poly_only.txt` (= B1) | 26.27 ± 0.03 | 36.25 ± 0.03 | 35.27 ± 0.03 | −2.44 ± 0.04 | 26.27 ± 0.03 |
| N0 (A2, the previous recommendation) | 27.68 ± 0.03 | 37.16 ± 0.03 | 34.99 ± 0.03 | −1.04 ± 0.03 | 25.85 ± 0.02 |

How the table was made:

- Full size: 4 seeds × 100,000 games per list, traces 10 × 4,000 games, 30 samples per position.
- Every list plays the same shuffles (paired). "d" is the paired difference to N3 in the main pod.
- Model: Serum Powder played as the London mulligan, warned Proteus Staff, Otawara counted, Final Fortune hand cap.
  Each is explained in "Engine changes".

One-line answers:

1. **Necropotence vs. polymorph only.** The Necropotence list wins:
   - +2.4 over B1 and +1.6 over the polymorph + reanimation list in the main pod, at x1;
   - a tie with the polymorph + reanimation list at x0.65.
   - Most of the gap comes from this study's model corrections (Staff, Otawara). Under the research/17 opponent model
     the gap is +0.6 to +1.3.
2. **Rain of Filth is worth about +0.3** over a blank.
   - It beat every replacement tested except Sandstone Needle, which is a tie (+0.02 ± 0.05 in its slot).
   - Keep it.
3. **Paradise Mantle beats Jeweled Amulet.**
   - Mantle → Amulet costs −0.24 ± 0.03.
   - Mantle is worth +0.46 over a blank, Amulet +0.21.
   - Run Mantle, and Amulet too if there is room (B1 runs both).
4. **Reanimation (Entomb + Reanimate) is the one real gain found: +1.0 over N0.** It goes in the best list.
   - Buried Alive instead of Entomb: −1.1.
   - Goryo's Vengeance instead of Reanimate: −0.9.
   - Animate Dead or Necromancy as a third piece: −0.2.
5. **Keep all three five-mana polymorphs.**
   - Removing Divergent Transformations costs −0.76.
   - Removing Lukka costs −0.57.
   - Removing Chaos Mutation costs −0.19.
   - Removing Chaos Mutation and Lukka together costs −0.78.
   - They add turn-2 attempts (by turn 2: 85.1% → 84.0% without Chaos Mutation and Lukka).
6. **No creative card beat the list.**
   - Necrodominance looks good (+0.6) only while the engine plays it as Necropotence. Read as Necrodominance it loses
     −0.2 to −1.6.
   - Ad Nauseam is a tie (−0.13 / +0.07).
   - Proteus Staff in the Necropotence list is a tie (−0.16 to +0.05).
   - Also tested and lost (−0.1 to −0.3): Grim Tutor, Spell Pierce, Goryo's Vengeance, Necromancy, Lim-Dûl's Vault,
     Snap, Infernal Tutor.
   - Disrupting Shoal measured +0.22, but the engine models it too generously. Not adopted.
7. **Without depletion lands the best list loses −0.24 ± 0.03** (N2_nodep_a: Glimmervoid, Arcane Signet, Underground
   River). It is a fine alternative if the owner dislikes depletion lands.

## The lists

All four deck files are 98 cards plus the two commanders, checked by `mk.py --check`:

- colours U/B/R only;
- no creature except Griselbrand;
- no forbidden land;
- no duplicates.

The simulated lists used two stand-ins for the held cards:

- Peer into the Abyss for Demonic Consultation;
- Yawgmoth's Will for Tainted Pact.

The deck files have the real cards back. Hold Demonic Consultation (and, in the Necropotence lists, Tainted Pact) for
after Griselbrand or Necropotence.

| file | from | changes |
|---|---|---|
| `poly_rog_overnight_necro.txt` (N3) | research/15 A2 | Swan Song → Reanimate; Watery Grave → Entomb; Underground River → Sandstone Needle |
| `poly_rog_overnight_poly_only.txt` (P0) | research/15 B1 | none: no swap tested beat it (best: Ad Nauseam for Rain of Filth, +0.07 ± 0.04) |
| `poly_rog_overnight_reanimator.txt` (P2) | B1 | Rain of Filth → Entomb; Tainted Pact → Reanimate; Strike It Rich → Rain of Filth |
| `poly_rog_overnight_no_depletion.txt` (N2_nodep_a) | N3 | Sandstone Needle → Underground River; Peat Bog → Glimmervoid; Ebon Stronghold → Arcane Signet |

N2 is N3 without its last swap (Underground River instead of Sandstone Needle). N2 is 0.06 ± 0.01 behind N3. They are
practically the same list, so Sandstone Needle versus Underground River is a matter of taste.

### Strengths and weaknesses

**N3 (Necropotence + reanimation)**

Strengths:
- the fastest list: attempts on turn 1 in 7.6% of games, by turn 2 in 85.8%;
- the most resolved attempts by turn 2: 28.9% of games;
- the fewest hands kept at five cards or fewer: 26.7% (tied with N2);
- three kinds of win (polymorph, reanimation, Necropotence), so one kind of answer does not stop it;
- the best list in every pod at x1.

Weaknesses:
- about a third of its edge rests on Necropotence. Necropotence attempts are 8.6 of its 29.9 resolved attempts by
  turn 3, and the after/ model says a resolved Necropotence wins 52.7% of the time (Nmod). That number is a model, not
  a measurement;
- the worst list in the counters-only pod at x0.65.

**N2_nodep_a (no depletion lands)**
- The same play pattern as N3, 0.24 slower in win rate.
- A good choice if depletion lands are unwanted.

**P2 (polymorph + reanimation, no Necropotence)**
- Does not depend on the Necropotence model, and ties N3 at x0.65.
- About 6 points fewer attempts by turn 2 (79.1%).
- Keeps a hand of five cards or fewer in 32.7% of games (N3: 26.7%).

**P0 (B1, polymorph only)**
- The simplest list, and the slowest: 77.5% of games attempt by turn 2.
- The most mulligans: keeps 3 cards in 19.5% of games, five or fewer in 33%.
- In the main pod it is the most exposed to creature removal: no reanimation, no Necropotence.

### How the consistency rule was applied

Lists were ranked by the main pod (3 Blue Farm + removal); the other two pods were checks. Two cases were within or near
noise:

- **N3 vs N2 (+0.06 ± 0.01).** Same attempts by turn, same mulligans, same reliance on any single risky line. The rule
  does not separate them. N3 is named best only because it is ahead in all three pods. Either is fine.
- **N3 vs P2 at x0.65 (0.00 ± 0.03 main).** The rule favours N3:
  - more games with a resolved attempt by turn 2 (28.9% vs 23.7%) and by turn 3 (29.9% vs 24.6%);
  - fewer hands of five or fewer (26.7% vs 32.7%);
  - neither list casts Demonic Consultation before the attempt (it is held in both).
  - Against that, P2 does not lean on the Necropotence model at all. If the owner doubts that model, P2 is the safer
    pick.

No pre-attempt Consultation is in any list. Unprotected turn-1 attempts are about the same in all lists: attempts on
turn 1 are 6–8% of games, and about half of them resolve.

## Answers to the questions

All numbers below are win rate in percentage points, paired against the base list. They are quick runs (100,000 games ×
1 seed; traces 5 × 2,000) unless marked full, with the final model.

### Q1. The Necropotence package against a rebuilt polymorph-only list

Win rate (full) by opponent model. Necropotence x1 except the last column.

| list | main (final model) | 2farm | 3farm | main, research/17 opponents | main, warned Staff without Otawara | main, x0.65 |
|---|---|---|---|---|---|---|
| N3 (Necropotence + reanimation) | 28.72 | 38.51 | 35.56 | 30.13 | 30.13 | 27.13 |
| N0 (Necropotence, research/15 A2) | 27.68 | 37.16 | 34.99 | 29.19 | 29.19 | 25.85 |
| P2 (polymorph + reanimation) | 27.13 | 37.14 | 35.27 | 29.50 | 28.83 | 27.13 |
| P0 (polymorph only, B1) | 26.27 | 36.25 | 35.27 | 28.87 | 28.15 | 26.27 |
| N3 − P2 | +1.59 ± 0.04 | +1.37 | +0.29 | +0.64 | +1.31 | 0.00 ± 0.03 |
| N3 − P0 | +2.44 ± 0.04 | +2.26 | +0.29 | +1.26 | +1.99 | +0.86 |

What "rebuilt" covered: about 25 single swaps of B1 were tested by win rate (Q2, Q3, Q5, Q6 lists, P_* labels). The
only gains were:

- the reanimation pair (P_rean2 +0.68);
- Rain of Filth for Strike It Rich on top of it (+0.15).

Everything else was within noise or worse.

**Verdict.**
- The Necropotence list is better by 1.6 points (main pod) when the Necropotence model is trusted. The break-even is
  about x0.65.
- The research/17 numbers flattered the polymorph-only list, because a Proteus Staff already in play was treated as
  almost unstoppable.

### Q2. Rain of Filth: its value against a blank and against its best replacement

In the Necropotence list (N0 slot; last row in N3):

| Rain of Filth → | d main | d 2farm | d 3farm |
|---|---|---|---|
| blank | −0.31 ± 0.03 | −0.46 | −0.45 |
| Sandstone Needle | +0.02 ± 0.05 | +0.03 | +0.04 |
| Glimmervoid | −0.09 ± 0.03 | −0.16 | −0.16 |
| Ad Nauseam | −0.13 ± 0.05 | −0.03 | +0.14 |
| Arcane Signet | −0.16 ± 0.02 | −0.22 | −0.21 |
| Proteus Staff | −0.16 ± 0.05 | −0.18 | −0.11 |
| Grim Tutor | −0.27 ± 0.04 | −0.39 | −0.39 |
| Entomb (with Reanimate for Swan Song), against N2 | −0.19 ± 0.04 | −0.31 | −0.31 |

In the polymorph-only list (P0):

| Rain of Filth → | d main |
|---|---|
| blank | −0.34 ± 0.02 |
| Ad Nauseam | +0.07 ± 0.04 |
| Spell Pierce | −0.14 ± 0.02 |
| Glimmervoid | −0.15 ± 0.02 |
| Spirebluff Canal | −0.16 ± 0.02 |
| Underground River | −0.18 ± 0.02 |

**Verdict.**
- Rain of Filth earns its slot: about +0.3 over a blank.
- The best replacement found ties it: Sandstone Needle in the Necropotence list, Ad Nauseam in B1.
- Keep it. In the reanimation lists Rain of Filth was even worth putting back in place of Watery Grave (+0.19) and of
  Strike It Rich (+0.15).

### Q3. Paradise Mantle vs Jeweled Amulet

| list | Mantle → Amulet | Mantle → blank | Amulet → blank | both → blank |
|---|---|---|---|---|
| N0 (Mantle only) | −0.24 ± 0.03 | −0.46 ± 0.03 | – | – |
| P0 (both) | – | −0.38 ± 0.02 | −0.21 ± 0.03 | −0.56 ± 0.02 |

The mechanism is the same as in the earlier paired comparison (N0, 40,000 games, `search/cmp_mantle_amulet_N0.txt`):

- With Amulet, 121 games attempt later and 41 earlier.
- Mantle on Rograkh taps for one mana of any colour from turn 2 on. Rograkh is summoning sick on turn 1, so not before.
- Amulet only stores one mana from turn 1 for turn 2: net zero mana, plus a colour fix.
- Some hands are keeps only with Mantle (example game 482).

**Verdict.** Mantle is worth about twice what Amulet is. Both are positive: in B1, cutting either loses.

### Q4. Reanimation (Entomb + Reanimate)

| change | d main | d 2farm | d 3farm |
|---|---|---|---|
| N0: Rain of Filth → Entomb, Swan Song → Reanimate (N_rean) | +0.77 ± 0.03 | +0.90 | +0.08 |
| N0: Watery Grave → Entomb, Swan Song → Reanimate (N2) | +0.96 ± 0.03 | +1.21 | +0.39 |
| N_rean: Entomb → Buried Alive | −1.09 ± 0.04 | −1.37 | −0.73 |
| N3: Reanimate → Goryo's Vengeance | −0.87 ± 0.05 | −0.94 | −0.08 |
| N_rean: + Animate Dead (for Wooded Foothills) | −0.17 ± 0.02 | −0.19 | −0.12 |
| N3: + Necromancy (for Sulfurous Springs) | −0.24 ± 0.06 | −0.30 | −0.24 |
| P0: Rain of Filth → Entomb, Tainted Pact → Reanimate (P_rean2) | +0.68 ± 0.03 | +0.63 | −0.26 |
| P0: Tainted Pact → Entomb, Wishclaw → Reanimate (P_rean) | +0.51 ± 0.04 | +0.37 | −0.44 |

Entomb and Reanimate are each worth about +0.95 in N3 on the score screen. That is the largest of any card outside the
tutors and the free counterspells. The gain is mostly in the removal pods: a reanimated Griselbrand is not exposed to
the creature removal that stops a polymorph on Rograkh. In the counters-only pod the gain is small, or slightly negative
in B1.

Earlier research (decks/custom/poly_rog_win_rate.txt) had cut Entomb and Reanimate. The opponents' model then counted
less removal: no Otawara, and the Staff was nearly free.

Animate Dead and Goryo's Vengeance are read by after/ as polymorph-style positions: no life paid, one body. Goryo's large
loss comes from the engine making fewer attempts with it. This was not investigated further and may be an engine
limitation.

**Verdict.** Play Entomb + Reanimate. They are in N3 and P2.

### Q5. Five-mana polymorphs (Chaos Mutation, Lukka, Divergent Transformations)

| list, cut to blank | d main | d 2farm | d 3farm | attempts by turn 2 |
|---|---|---|---|---|
| N0 | – | – | – | 85.1 |
| N0 − Chaos Mutation | −0.19 ± 0.02 | −0.29 | −0.28 | 84.8 |
| N0 − Lukka | −0.57 ± 0.03 | −0.73 | −0.88 | 84.4 |
| N0 − Chaos Mutation and Lukka | −0.78 ± 0.04 | −1.04 | −1.19 | 84.0 |
| N0 − Divergent Transformations | −0.76 ± 0.03 | −1.07 | −1.15 | 83.7 |
| P0 | – | – | – | 77.5 |
| P0 − Chaos Mutation | −0.20 ± 0.02 | −0.30 | −0.25 | 76.6 |
| P0 − Lukka | −0.89 ± 0.02 | −1.11 | −1.22 | 75.8 |
| P0 − Chaos Mutation and Lukka | −1.10 ± 0.02 | −1.42 | −1.50 | 74.9 |
| P0 − Divergent Transformations | −0.97 ± 0.03 | −1.32 | −1.33 | 74.6 |

These cards are turn-2 wins on rituals, and turn-1 or turn-2 wins on fast mana:

- Each removes 0.3 to 2.9 points of attempts by turn 2.
- Lukka (a planeswalker: Swan Song, Flusterstorm and Miscast cannot counter it) is the best of them.
- Chaos Mutation is the weakest, but still positive.

**Verdict.** Keep all three.

### Q6. Creative cards

Tested by win rate. Candidates came from research/14_card_scan picks and polish candidates, plus the owner's
suggestions.

| card | where | d main |
|---|---|---|
| Necrodominance | N0, for Rain of Filth | +0.60 ± 0.04 as the engine plays it (as Necropotence); about −0.2 to −1.6 read as Necrodominance (below) |
| Ad Nauseam | N0 / P0 / P2, for Rain of Filth / Rain of Filth / Wishclaw | −0.13 / +0.07 / −0.05 |
| Proteus Staff | N0 (5 slots); P0 vs blank; P2 vs Glimmervoid | −0.17 to +0.05; +0.44; +0.20 |
| Grim Tutor | N0, for Rain of Filth | −0.27 ± 0.04 |
| Spell Pierce | P0, for Rain of Filth | −0.14 ± 0.02 |
| Disrupting Shoal | N2, for Flusterstorm | +0.22 ± 0.02 (not trusted, below) |
| Goryo's Vengeance | N3, for Sulfurous Springs / Burnt Offering | −0.19 / −0.16 |
| Lim-Dûl's Vault, Snap, Infernal Tutor, Necromancy | N3, for Sulfurous Springs | −0.14, −0.22, −0.28, −0.24 |
| Glimmervoid, Steam Vents, Arcane Signet, Darkslick Shores, Swan Song | N3, for Burnt Offering | −0.08 to −0.17 (Burnt Offering is worth +0.32 over a blank) |

**Necrodominance.** The engine (src/) maps it to the Necropotence kind, but the card is much weaker here:

- Maximum hand size is five.
- "If a card or token would be put into your graveyard from anywhere, exile it instead": Underworld Breach then has
  nothing to escape, so the main Necropotence kill is gone.
- after/ now has a `--dominance` reading. A position read as Necrodominance wins 19.7% of the time against 52.6% for
  Necropotence (N_ndom_rain traces).
- With two copies in the deck, the share of Necropotence-kind attempts that are really Necrodominance is between 19%
  (only the extra attempts) and about 50% (either copy).
- That gives a win rate of 27.51 to 26.17, against 27.73 for N0. Necrodominance loses.

**Disrupting Shoal.** The engine plays it like Force of Will: exile a blue card, counter anything. The real card needs
the exiled card's mana value to equal the target's (X). Our blue one-drops would have to be pitched to stop one-mana
counters, and Force of Will or Misdirection to stop a Force. The +0.22 is an overestimate, so it was not adopted.
Modelling it properly is listed under "Not modelled".

**Verdict.** None of the creative cards beat the list. Proteus Staff stays in B1 (+0.44 over a blank there), but it is no
longer worth adding to the Necropotence list.

### Q7. No depletion lands (Peat Bog, Ebon Stronghold, Sandstone Needle, Dwarven Ruins)

N3 has three of them (Peat Bog, Ebon Stronghold, Sandstone Needle). Rebuilt versions, with N2 (Underground River instead
of Sandstone Needle) as base:

| N2 with Peat Bog → / Ebon Stronghold → | d main | d 2farm | d 3farm |
|---|---|---|---|
| Glimmervoid / Arcane Signet (**N2_nodep_a, the deck file**; full) | −0.18 ± 0.02 vs N2, −0.24 ± 0.03 vs N3 | −0.24 | −0.21 |
| Watery Grave / Glimmervoid | −0.34 ± 0.06 | −0.49 | −0.45 |
| Watery Grave / Arcane Signet | −0.47 ± 0.06 | −0.65 | −0.57 |

Earlier versions on N0 all lost about −0.3:

- Glimmervoid / Spirebluff Canal;
- Steam Vents / Darkslick Shores;
- Glimmervoid / Arcane Signet;
- Training Center / Morphic Pool.

For B1 (four depletion lands; Glimmervoid, Spirebluff Canal and two of Darkslick Shores, Underground River, Arcane
Signet, Training Center), the cost is −0.33 to −0.35.

**Verdict.** The depletion lands are worth about a quarter of a point. A depletion land is a second mana on the turn that
matters, and the lost colour flexibility rarely matters by turn 2.

## Proteus Staff: the warned-turn model (coordinator correction)

**The model (in Rust).** The stop chance of a Proteus Staff that was already in play when activated is:

stop = P(countered when cast) + (1 − P(countered when cast)) × P(answered over the warned turn cycle)

- **P(countered when cast)** uses the cast-this-turn table (class cls_staff_cast) of the turn it was cast, the turn
  before the attempt, with the backup we hold at the attempt. This is an approximation: we do not know what we held
  then.
- **P(answered)** comes from new rows in the pod tables: `staff_warned`, `staff_warned_low`, `staff_warned_high`. They
  are written by `rogsim-after scenarios` (after/src/pod.rs), from each opponent's hand plus draws, as for the other
  tables. They count:
  - **bounce** (Chain of Vapor, Into the Flood Maw, Cyclonic Rift, and Otawara, see below). Counted in all pods,
    including counters-only, because the Staff and Rograkh are both answerable by bounce;
  - **creature removal** in the removal pods: Swords to Plowshares, Path to Exile, Firestorm, and Orcish Bowmasters from
    their second turn;
  - **free removal** in the removal pods: Snuff Out, Deadly Rollick; Snapback with two spare blue cards;
  - **tutors** that find an instant answer in time: Demonic, Vampiric, Mystical, Gamble, Diabolic Intent, Wishclaw,
    Intuition, Demonic Consultation, Tainted Pact, Grim Tutor. Each is spent on an answer with chance u.
  - Their free counterspells fight over the answer (ours can counter it). Mental Misstep counts as usual.
- **Sorcery-speed removal is not counted.** Rograkh can be recast, so only instant answers on activation, or answers to
  the Staff itself, matter.

Sensitivity (u = chance a tutor is spent on an answer; qw = chance a paid answer has its mana open):

| variant | u | qw |
|---|---|---|
| low | 0.25 | 0.5 |
| central | 0.5 | 0.75 |
| high | 0.75 | 1.0 |

**Calibration** (research/10_opponents lists; research/19_web agrees within one card per group). Counts in the 48 Blue
Farm lists:

- answers: Chain of Vapor 47, Snapback 44, Into the Flood Maw 44, Orcish Bowmasters 40, Swords 7, Firestorm 4, Snuff
  Out 2, Deadly Rollick 2, Path 1, Cyclonic Rift 1;
- tutors: Vampiric 48, Demonic 48, Gamble 48, Consultation 47, Mystical 45, Intent 45, Wishclaw 44, Intuition 24;
- Otawara: 45 of 48 (research/19_web).

**Numbers** (200,000 simulated pods). One Blue Farm opponent holds a Staff answer card on our turn 2 / 3:

- before Otawara: 0.217 / 0.306;
- with Otawara: **0.290 / 0.371**;
- with Otawara, an answer card or a tutor that can find one: 0.701 / 0.786.

The research/19 rough hypergeometric estimate was 37–41% after 14–16 cards seen. Our turn-3 figure (0.371) matches it.

Chance that at least one of the three opponents stops an in-play Staff over the warned cycle, before our protection, by
our turn 1 / 2 / 3:

| pods_ota (final) | low | central | high |
|---|---|---|---|
| 3 Blue Farm + removal | 0.461 / 0.583 / 0.685 | 0.710 / 0.819 / 0.889 | 0.883 / 0.946 / 0.977 |
| 2 Blue Farm + passive | 0.339 / 0.442 / 0.537 | 0.564 / 0.680 / 0.769 | 0.762 / 0.856 / 0.918 |
| 3 Blue Farm, counters only | 0.444 / 0.544 / 0.623 | 0.699 / 0.792 / 0.855 | 0.876 / 0.934 / 0.966 |

Before, under research/17, an in-play Staff faced only creature removal on the attempt turn.

**Staff-dependent decisions re-ranked.** Quick runs, d main. "old" is research/17's Staff rule without Otawara, with the
same games.

| decision | old | warned, no Otawara | **final (central)** | low | high |
|---|---|---|---|---|---|
| P0: Staff vs blank | +1.25 | +0.51 | **+0.44** | +0.62 | +0.33 |
| P2: Staff vs Glimmervoid | +0.94 | +0.26 | **+0.20** | +0.36 | +0.09 |
| N0 + Staff (best slot: Watery Grave) | +0.71 | +0.11 | **+0.05 ± 0.05** | +0.20 | −0.05 |
| N0 + Staff for Swan Song / Flusterstorm | +0.62 / +0.60 | +0.02 / 0.00 | **0.00 / −0.02** | +0.11 / +0.09 | −0.14 / −0.16 |
| N0 + Staff for Rain of Filth / Diabolic Intent | +0.39 / +0.40 | −0.21 / −0.22 | **−0.16 / −0.17** | −0.09 / −0.15 | −0.35 / −0.41 |
| N3 − P0 (full) | +1.26 | +1.99 | **+2.44** | +2.28 | +2.56 |
| N3 − P2 (full) | +0.64 | +1.31 | **+1.59** | +1.43 | +1.70 |

**Verdict.** The Staff stays in B1, where it is still clearly positive. Adding it to the Necropotence list, which was the
research/17 suggestion (+0.6 to +0.7), is no longer worth it.

**Same-turn check.** In 6,000 traced P0 games there were 143 Staff attempts with the Staff already in play (2.4% of
games). Only 2 of them had the 6 mana for casting and activating in one turn: {3} to cast plus {2}{U} to activate, per
data/cards.json (not 5). The engine still casts the Staff early in those 2 games. That is noted, not fixed: it changes
about 0.03% of games.

## Engine changes, and why

All modelling is in Rust. The Python and shell files in this folder are glue: they run the binaries, copy files and
format tables.

1. **Pact of Negation timing in the Necropotence model** (after/src/necro.rs, `fortune_turn(..., debt)`,
   `necro_core_x`). A Pact that protected Necropotence is paid at the beginning of our *next* upkeep, which is the big
   turn, not Final Fortune's extra turn.
   - Its {3}{U}{U} now comes out of the big turn's mana in both lines (Borne Upon a Wind and Final Fortune).
   - With less than five mana in that upkeep, the game is lost.
   - The tests in after/tests/audit17_api.rs were rewritten for the corrected timing.
   - N0's Necropotence value (Nmod) went from 57.4% to 56.5%.
2. **Final Fortune's extra turn keeps the cleanup hand size** (after/src/necro.rs, `Config.necro_cap`, default on). This
   is the biggest model change.
   - The big turn's Necropotence cards arrive at the beginning of its end step. Final Fortune is cast then, and the
     cleanup step (rule 514.1) discards down to seven before the extra turn.
   - The model used to give the extra turn every card drawn.
   - The hand kept, as a player would keep it: Underworld Breach, Brain Freeze, one finisher, Lion's Eye Diamond, then
     rituals or tutors, whichever order wins more.
   - Necropotence wins 49.6% of samples instead of 56.2% (N0 trace); about −0.7 points of win rate for the Necropotence
     lists.
   - The Borne Upon a Wind line is unchanged: everything is cast in the end step.
   - Every Necropotence run was re-traced with the same seeds (the same games) and converted again. The earlier
     conversions are kept in runs_staff/nocap.
   - Tests in after/tests/overnight18.rs.
3. **Necrodominance reading** (`Config.dominance`, `convert --dominance`): hand size five, and no Breach loop. Used only
   for Q6. Test in after/tests/overnight18.rs.
4. **Warned Proteus Staff** (after/src/pod.rs; src/bin/optimize.rs `--staffWarned central|low|high|false`, default
   central; test `staff_warned_table`). Described above. `--staffWarned false` reproduces research/17's dumps byte for
   byte.
5. **Otawara, Soaring City as removal** (after/src/pod.rs, `scenarios --otawara`; flagged by the coordinator from
   research/19_web).
   - Otawara is in 45 of 48 lists, and its channel costs {1}{U} with Tymna and Kraum. It is now a paid answer that
     bounces a creature or an artifact.
   - It is counted while still in hand: the opponent has had another land for every land drop so far.
   - It is in the removal classes (removal pods), and it is a Staff answer in every pod.
   - The tables are research/18_overnight/pods_ota. Without `--otawara` they are identical to research/18_overnight/pods.
   - Effect (quick, main pod): N0 29.91 → 28.40 (−1.51), P0 28.14 → 26.26 (−1.88). Every polymorph attempt in the
     removal pods is affected.
   - The answer shares above are written into the tables as `staff_answer_share`.
6. **`optimize rescore`** (src/bin/optimize.rs). Scores the games of a `stats --dump` file against another pod table,
   without playing them again.
   - It is byte-identical to a stats run.
   - It is used to score one set of games in all three pods and under every opponent model (restaff.py).
7. **Two items carried over from the start of the session:**
   - Final Fortune does not reuse spent rituals, Grim Monolith or Mana Vault. Tests:
     `final_fortune_does_not_reuse_grim_monolith` and `final_fortune_does_not_reuse_dark_ritual`.
   - The research/17 fixes were verified in code:
     - life paid for lands;
     - discards under Necropotence exiled (Lion's Eye Diamond);
     - Lotus Petal and Rain of Filth one-shot in the Final Fortune line;
     - Rain of Filth counts lands only;
     - one Griselbrand body.

**Serum Powder.** Every measurement in this study uses `--powderLondon true`, the coordinator's ruling: Powder exiles
the hand, draws seven, and bottoms only on keeping. Runs made before the ruling were archived in `old_noLondon/` and
redone. The score screens in `old_noLondon/search` (cuts_A2, cuts_B1, adds_*_rain) used the default Powder. They were
used only to pick candidates, and every adopted change was then measured by win rate with London Powder.

**The model this README's numbers use:**
- pods_ota pod tables (research/17 tables + warned Staff + Otawara);
- `--staffWarned central`;
- after/ with the Pact timing and the hand cap;
- London Powder.

Under this model research/17's lists score lower than in research/17's model. In the main pod, with London Powder, A2 / N0
drops from 29.19 to 27.68 and B1 / P0 from 28.87 to 26.27. The research/17 opponent model numbers in the Q1 table
already include the hand cap.

**Sensitivity to the counterspell model.** The pod tables' chance that an opponent's one-mana counterspell is live was
scaled by ×0.6 and ×1.4 (the `_qlow` / `_qhigh` tables; removal pods only). Full runs, main pod:

| list | q ×0.6 | q ×1 | q ×1.4 |
|---|---|---|---|
| N3 | 33.84 | 28.72 | 24.70 |
| N2_nodep_a | 33.54 | 28.48 | 24.51 |
| N0 | 32.79 | 27.68 | 23.69 |
| P2 | 32.45 | 27.13 | 23.00 |
| P0 | 31.75 | 26.27 | 22.09 |

The level moves by about ±5 points. The order and the gaps (within 0.4) do not change.

## How it was run (for re-running)

Everything is run from the repository root.

| file | what it does |
|---|---|
| `pipe.py <quick\|full> <label> <list>` | traces (run.exe) → conversion (rogsim-after convert --with-necro, 30 samples) → optimize stats on 3farm_removal with --dump → optimize rescore for 2farm_removal and 3farm → run.exe summary. Traces are deleted after conversion. |
| `queue2.sh <mode> <queue file>` | runs pipe.py for every line, one log per run in search/logs (queue.sh is the older version without logs) |
| `report.py <mode> [--nf 0.65] [--runs DIR] --base L L1 L2 ...` | the tables |
| `restaff.py <mode> LABELS` | scores runs under the other opponent models into runs_staff/<model> |
| `reconv.py` | re-traces and converts runs after a change in after/ |
| `mk.py` | writes in-place swaps (paired lists), and checks lists against the deck rules |
| `mkdeck.py` | writes the deck files with the stand-ins replaced |

- Lists: `lists/`. Queues: `queues/`. Results: `runs/<mode>/<label>/`; the other models are in `runs_staff/`.
- Seeds: stats 101 (quick) or 101, 202, 303, 404 (full); traces 20261217 + 1000·i. They are the same for every list.

## Not modelled, or modelled roughly

- **Necropotence's real win rate.** Nmod (52.7% for N3) is the after/ model. Hence the x0.65 column. The ranking N3 > P2
  holds above about x0.65.
- **Proteus Staff.**
  - The cast-turn backup is taken as the backup at the attempt.
  - The engine casts the Staff early even in the 2-in-143 games where it could cast and activate in one turn.
  - u and qw are guesses, bracketed by low and high.
- **Otawara.** It is either "in hand" (another land for every land drop) or not. Opponents never hold it back as a land
  on purpose.
- **Disrupting Shoal** is played like Force of Will (no mana-value match). Not adopted.
- **Necrodominance** is only approximated, by mixing the two readings. The engine itself plays it as Necropotence.
- **Reanimation spells other than Reanimate** (Animate Dead, Necromancy, Goryo's Vengeance) are read by after/ as
  polymorph-style positions. Goryo's Vengeance's poor result is not explained.
- **The Final Fortune hand** is chosen by a fixed priority (two orders tried), not by a search over every seven-card hand.
  It may be slightly pessimistic.
- **The score screens** (optimize cuts / adds) misjudge cards whose value comes after the attempt. Example: Burnt
  Offering scores +0.01 but is worth +0.32 by win rate. Only win rate was used for decisions.
- **What the opponents do on their own turns** (they win, or disrupt us beyond the modelled answers) is outside the
  model, as in research/17. Win rates are "this deck wins the game", given the pod model's late-game values (LATE 0.08,
  STUCK 0.55, SHORT 0.35).
- **Standard errors are sampling errors only.** Paired differences between lists that differ by one card are tight
  (±0.01–0.05). The modelling choices above move all lists more than that.

## Appendix: what each card of N3 is worth, by win rate

Each of the 62 cards outside the never-cut core was replaced by a blank, one at a time. The core is tools/poly_core.txt,
plus Necropotence and the two held cards. Quick runs, paired. The table gives the loss in the main pod (± SE); the other
two pods agree in sign for every card.

**Every card is positive.**

| worth | cards |
|---|---|
| over 0.75 | Jeska's Will 1.28, Entomb 1.17, Demonic Tutor 1.05, Reanimate 1.00, Seething Song 0.95, Fierce Guardianship 0.93, Scheming Symmetry 0.91, Pact of Negation 0.89, Beseech the Mirror 0.88, Imperial Seal 0.82, Vampiric Tutor 0.82, Deflecting Swat 0.81, Underground Sea 0.80, Mystical Tutor 0.76, Rite of Flame 0.76 |
| 0.4 – 0.75 | Mox Opal 0.61, Defense Grid 0.59, Desperate Ritual 0.58, Springleaf Drum 0.58, Grim Monolith 0.57, Wishclaw Talisman 0.54, Pyretic Ritual 0.48, Personal Tutor 0.47, Phyrexian Tower 0.46, Force of Will 0.45, Volcanic Island 0.43, Misdirection 0.41 |
| 0.25 – 0.4 | Daze 0.39, Crystal Vein 0.38, Peat Bog 0.38, Mental Misstep 0.37, Badlands 0.36, Paradise Mantle 0.35, the fetch lands 0.28–0.34, Gamble 0.34, Serum Powder 0.34, Red Elemental Blast 0.33, An Offer You Can't Refuse 0.32, Burnt Offering 0.32, Ebon Stronghold 0.32, Diabolic Intent 0.31, Sandstone Needle 0.31, Sulfurous Springs 0.30, Redirect Lightning 0.29, Thran Quarry 0.29, Pyroblast 0.28, Rain of Filth 0.27, Ricochet Trap 0.27, Blackcleave Cliffs 0.25 |
| under 0.25 | Blood Crypt 0.24, Luxury Suite 0.24, Dispel 0.18, Flusterstorm 0.18, Tarnished Citadel 0.16 |

The weakest slots were tried with the best replacements from the other screens. All are within noise:

| swap | d main |
|---|---|
| Tarnished Citadel → Steam Vents | +0.01 ± 0.03 |
| Tarnished Citadel → Arcane Signet | −0.03 ± 0.06 |
| Dispel → Glimmervoid | −0.05 ± 0.05 |
| Flusterstorm → Arcane Signet | −0.10 ± 0.02 |

Every other single swap tried on N3 or N2 also lost or was within noise. That covers about 40 swaps in the Q2, Q6 and
Q7 tables and the N2_*, N3_* labels. **N3 is a local optimum for single swaps** among the cards the engine models.

## Files and disk use

- `runs/` holds every run: per-game dumps, stats and conversions (about 0.4 GB).
- `runs_staff/` holds the same games scored under the other opponent models (about 1.2 GB).
- Both are rebuilt by `restaff.py` / `pipe.py` from the lists and seeds. They can be deleted if space matters.
- No trace is kept: every trace was deleted after conversion.

# A win rate for the final list

The other folders count attempts that are cast, or that resolve. This one goes one step further and asks how many
games the list wins against a given pod. It is a chain of three numbers, the first two measured and the third partly
judgment:

1. **An attempt is cast** on turn 1, 2 or 3: the simulator (`optimize stats`).
2. **It resolves**: the pod tables of `../10_opponents`. `scenarios.py` there writes the tables used here: three, two or
   one Blue Farm deck among the three opponents (the others never interact), with or without creature removal on
   Rograkh in response to a polymorph (Chain of Vapor, Into the Flood Maw, Swords to Plowshares, Path to Exile, Orcish
   Bowmasters, Snuff Out). `stats_<pod>.json` is the final list against each table.
3. **It wins**: `convert.py` rebuilds the position of 4,300 simulated attempts card by card, lets Griselbrand draw as
   often as life allows and applies written-out rules for "these cards win this turn" (Underworld Breach and Brain
   Freeze, or Praetor's Grasp for an opposing Thassa's Oracle with Demonic Consultation or Tainted Pact; tutors, mana,
   Lion's Eye Diamond: see the top of the file). `winrate.py` adds the judgment values: what a Griselbrand that cannot
   start is still worth, what a resolved Necropotence is worth, and how often a game is won after the first attempt failed.

`winrate.txt` is the result. `positions.txt` (7 MB, not in the repository) is made by the command at the top of
`convert.py`.

## Result

| Pod | Attempt resolves by turn 3 | Win rate | Range |
|---|---|---|---|
| Three Blue Farm | 34.5% | 33.0% | 23.3% to 43.6% |
| Two Blue Farm and a deck that never interacts | 48.1% | 42.9% | 32.8% to 53.2% |
| One Blue Farm and two decks that never interact | 66.8% | 56.7% | |

A resolved Griselbrand wins on the spot about seven times in ten (turn 2: 73%); one time in five the pieces are there
but there is no free mana to start, and he passes the turn with the best seven cards. With the judgment values that
makes him worth about 83% of a win.

## Other lists and the variants

`lists.py` -> `lists.txt`: the same sum for each list, with its own trace and its own Griselbrand outcomes
(`lists/`). Three Blue Farm decks, removal counted; differences under about 0.3 points are noise.

| List | Attempt by turn 3 | Resolves | Griselbrand wins on the spot | Win rate | Two Blue Farm and a passive deck |
|---|---|---|---|---|---|
| Final (`11_resolve_search`) | 91.5% | 34.5% | 71.4% | 33.0% | 42.9% |
| Previous best (`04_recheck`) | 93.4% | 34.2% | 70.6% | 32.8% | 42.8% |
| Speed-first (`09_fast_list_search`) | 93.2% | 34.2% | 70.5% | 32.8% | 42.8% |
| No Necropotence line | 87.9% | 29.0% | 70.3% | 29.5% | 39.2% |
| No reanimation | 91.2% | 34.7% | 74.6% | 33.4% | 43.3% |
| No risky tutors | 92.3% | 34.2% | 66.8% | 32.2% | 41.9% |
| All-in, no protection | 96.0% | 24.3% | 66.6% | 25.4% | 35.0% |

- The three searched lists tie. The final list is ahead on turn 1 and behind by turn 3, and the two cancel.
- Necropotence is worth 3.5 points of win rate and protection 7.6.
- Demonic Consultation and Tainted Pact cost consistency before the attempt but find the pieces after it: without
  them Griselbrand wins on the spot 67% of the time instead of 71%, and the list is 0.8 points worse.
- Entomb and Reanimate come out level (+0.4 without them, inside the noise): a reanimated Griselbrand has 8 life less
  to draw with and wins on the spot 54% of the time against 75% for a polymorphed one.

## Review

An independent review (2026-12-17) found the list legal and the resolve code right, and these gaps, now fixed here:
Commandeer and Misdirection were not counted as free stops, Silence and Orim's Chant were counted when the polymorph
was our only spell, the red blasts were left out against blue polymorphs, "won later" was also applied to resolved
attempts, and small errors in `convert.py` (fetch-land life, the cost of Chaos Mutation, a Lion's Eye Diamond already
in play, the Oracle's cost after Beseech the Mirror). Together they moved the three-Farm number from 34.8% to 33.0%.
Not fixed: Flusterstorm's extra copies, and a Reanimate attempt being hit by Mental Misstep and not by removal (about
half a point down together); a Demonic Consultation or Tainted Pact used as a tutor may exile the other piece.

## What the number leaves out

It is closer to a ceiling than to a forecast. Not in the model: anything an opponent does before our attempt
(countering a mana rock, Orcish Bowmasters killing Rograkh on their own turn or sitting in play while Griselbrand
draws, Cursed Totem, Drannith Magistrate), an opponent winning first, a "passive" third deck that is itself racing,
and colours of mana after Griselbrand. In the other direction, a second attempt after a countered first one is only
counted through the "won later" value. The range moves every judgment value the same way at once and also moves how
often opponents have mana open for a one-mana stop (`scn_*_qlow.json`, `scn_*_qhigh.json`).

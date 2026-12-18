# Did the searches miss a card?

The earlier searches only tried cards somebody had put on a candidate list. This stage goes through every card the
deck may legally play and asks of each one whether it could do something the list does not already do.

Result: no card makes the attempt faster or better protected. Two cards make a resolved Griselbrand win more often:
**Burnt Offering** and **Mox Opal**. With both in (for Miscast and Underground River) the estimated win rate against
three Blue Farm decks goes from 31.5% to 32.0%, and a resolved Griselbrand wins on the spot in 79% of games instead of
72%. The list is `decks/custom/poly_rog_win_rate.txt`.

## What was scanned

| Step | Cards |
|---|---|
| Every Magic card (`tools/fetch_all_cards.js`), blue / black / red / colourless, not a creature | 9,116 |
| Not already known to the simulator by name; mana value 4 or less, a land, or an alternative cost | 7,633 |
| Rules text mentions mana, a counterspell, a search, a creature from the library or graveyard, a draw, an untap, or a cost that is not mana | 4,853 |
| Flagged by twelve reading passes (Claude Sonnet agents, about 400 cards each, with a written description of the deck) | 250 (`picks.json`) |

The passes missed cards (Burnt Offering among them), so four groups were read again in full: everything that makes a
spell uncounterable or stops opponents casting spells; everything that puts a creature from the library onto the
battlefield; every tutor for two mana or less; everything that makes mana for one mana or less. The 17 tournament
Rograkh / Silas Renn lists in `decks/tournament/` were checked for cards the simulator does not know.

## Cards added to the simulator and measured

Four kinds were added to the engine: Boseiju, Who Shelters All and Mistrise Village (an attempt paid for with their
mana cannot be countered; `scenarios.py` now also writes `pods_unc`, the chance that nothing but removal on Rograkh is
left to stop such an attempt), Holdout Settlement / Survivors' Encampment (a land that taps Rograkh for any colour),
and Overmaster (a red one-mana spell that makes the next instant or sorcery uncounterable).

100,000 paired games against the best list, three Blue Farm decks with removal counted, score points (turn 1 counts
1.5, turn 2 1, turn 3 0.1, each attempt for its chance to resolve). One standard error is 0.01 to 0.02.

| Swap | Score |
|---|---|
| Any-colour land with no drawback for Underground River / Luxury Suite / Blackcleave Cliffs (the most a new land can add) | +0.04 / +0.04 / +0.03 |
| Holdout Settlement for Underground River / Luxury Suite | +0.01 / +0.01 |
| A second red blast for Miscast (the most a new one-mana counter can add) | +0.07 |
| Overmaster for Miscast / Swan Song / Underground River | -0.02 / 0.00 / +0.02 |
| Vexing Bauble for Miscast | -0.05 |
| Mox Opal for Miscast | -0.03 |
| Boseiju, Who Shelters All for Underground River / Luxury Suite / Miscast | -0.06 / -0.09 / -0.11 |
| Mistrise Village for Underground River / Luxury Suite / Miscast | -0.17 / -0.18 / -0.21 |

Boseiju and Mistrise Village sound right for this deck and are not. Boseiju enters tapped, so it is only useful when
it is the first land and the attempt comes a turn later: in 3,000 traced games its mana paid for the attempt 19 times
(Mistrise Village: never). And removal on Rograkh still stops half of the polymorphs that cannot be countered.

## After Griselbrand: Burnt Offering and Mox Opal

The score above ends when the attempt resolves. `../13_win_rate` estimates what happens next, and there about a
quarter of resolved Griselbrands are "stuck": the pieces are in hand and there is no mana to start.

- **Burnt Offering** (black instant, one mana): sacrifice a creature, add black and red mana equal to its mana value.
  Griselbrand draws first and is then sacrificed for eight.
- **Mox Opal**: free mana once two other artifacts are out, which is usual after drawing 20 cards.

`convert_test.py` is `../13_win_rate/convert.py` with these two rules. Burnt Offering is counted strictly: its mana is
black and red and Brain Freeze needs blue, so it only counts when another blue source is there, and Diabolic Intent
is not used in the same hand. 20,000 traced games per list, five draws each; win rate from `../13_win_rate/winrate.py`
with the central judgment values.

| List | Score | Griselbrand wins on the spot | Stuck | Win rate: 3 Blue Farm, removal | 2 Blue Farm + one passive deck | 3 Blue Farm, counterspells only |
|---|---|---|---|---|---|---|
| Best list as it is | 33.94 | 71.9% | 23.5% | 31.49 | 41.49 | 36.92 |
| Miscast -> Burnt Offering | 33.68 | 76.5% | 18.7% | 31.71 (+0.22) | 41.87 (+0.39) | 37.25 (+0.33) |
| Underground River -> Burnt Offering | 33.71 | 76.5% | 18.5% | 31.75 (+0.26) | 41.88 (+0.40) | 37.26 (+0.34) |
| Miscast -> Mox Opal | 33.91 | 75.6% | 20.1% | 31.78 (+0.29) | 41.94 (+0.45) | 37.32 (+0.40) |
| Underground River -> Burnt Offering, Miscast -> Sacrifice | 33.46 | 78.9% | 15.9% | 31.77 (+0.28) | 41.97 (+0.49) | 37.33 (+0.41) |
| Underground River -> Burnt Offering, Miscast -> Overmaster | 33.71 | 76.7% | 18.4% | 31.77 (+0.28) | 41.92 (+0.43) | 37.29 (+0.37) |
| Miscast -> Burnt Offering, Underground River -> Holdout Settlement | 33.69 | 76.6% | 18.7% | 31.75 (+0.26) | 41.93 (+0.44) | 37.30 (+0.38) |
| **Miscast -> Burnt Offering, Underground River -> Mox Opal** | 33.68 | 79.2% | 16.2% | **31.95 (+0.46)** | **42.21 (+0.72)** | **37.55 (+0.63)** |

With the low and the high judgment values the last list is ahead by 0.53 and 0.30 points (22.7% against 22.2%, 41.9%
against 41.6%). Without the Mox Opal rule Mox Opal for Miscast is level with the list as it is (+0.00 / +0.02 / +0.02).

What to hold against this:

- The gain is half a point on a number whose own range is 22% to 42%. The direction is the same under every
  assumption tried; the size is small.
- The after-Griselbrand model is a set of rules, not a search, and does not check colours beyond the rule above.
- Sacrificing Griselbrand leaves nothing behind when the win is stopped afterwards. The estimate treats a win on the
  spot the same way with and without him.
- Mox Opal was rejected twice before (`../03_card_groups`, `../09_fast_list_search`) on speed alone. On the
  resolve-weighted score it costs 0.03; what it adds is after the attempt.

## Looked at and not measured

| Cards | Why not |
|---|---|
| Dive Down and the other one-mana hexproof spells | Dispel already answers the removal and the counterspells |
| Foil | Needs an Island card; the list has three |
| Void Mirror, Nix | Narrower than Defense Grid and Dispel |
| Spoils of the Vault | Costs about 45 life on average for a named card in this list |
| Merchant Scroll, Intuition, Solve the Equation, Cruel Tutor, Rhystic Tutor | Three-mana tutors; Grim Tutor was already rejected |
| Soul Exchange, Footsteps of the Goryo, Victimize | More reanimation; Animate Dead and Exhume were already rejected |
| Show and Tell, Sneak Attack, Stronghold Gambit | Need Griselbrand in hand, and the list mulligans those hands |
| Crosis's Catacombs, Undiscovered Paradise, Tendo Ice Bridge, Rainbow Vale | At best an any-colour land: +0.04 at most |
| Lotus Vale, Scorched Ruins, Lake of the Dead | Sacrifice lands the list does not have |
| Wishes | No sideboard |
| Energy Tap | Level with Burnt Offering in the model, but its mana is colourless and colours are not checked |
| Duress and other discard | Looks at one opponent of three |
| Yawgmoth's Will, Last Chance, Warrior's Oath, Tendrils of Agony | Not modelled: they belong to the turn after the attempt |

Every card that turns a creature into one from the library was read. Besides the ones the list plays there is
nothing usable: Indomitable Creativity also hits our artifacts, Identity Echo costs seven, Blessed Reincarnation only
targets opposing creatures. Overmaster, Boseiju and Mistrise Village are the only cards in these colours that make
a spell uncounterable.

## Files

- `picks.json`: the 250 flagged cards, each with a category and a reason.
- `convert_test.py`: the after-Griselbrand model with the test rules (see its first lines).
- `lists/<name>.txt`: the lists in the table; `<name>_convert.json` the three outcomes, `<name>_<pod>.json` the
  simulator's numbers for that pod (`optimize stats`, 100,000 games, seed 880011). `base_*` is the list as it is.

To repeat one row:

    target/release/run.exe --deck research/14_card_scan/lists/offering_and_opal.txt --keepProt 1000 --kinds 1 --trace 20000 --seed 20261217 > trace.txt
    EXTRA="Burnt Offering;Sacrifice" STRICT=1 NO_INTENT=1 OPAL=1 python research/14_card_scan/convert_test.py 5 trace.txt out.json

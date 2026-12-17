# Card groups: what is a whole package worth?

Some cards only make sense together (the reanimation pair, the Necropotence win, untap effects with Mana Vault). A
single-card test undervalues them, so `optimize packs` takes whole groups out of the list (or puts them in) at once
and replays the same games. A group is tested against blanks ("is it worth anything?") and against the best other
cards for its slots ("is it worth its slots?"). 200,000 paired games per row.

- `first/` - the groups already in the best list (`packs.txt` is the input, `result.txt` the output; `packs_offer.txt`
  and `result_offer_off.txt` repeat the An Offer You Can't Refuse rows with its Treasure trick switched off).
- `second/` - groups that were *not* in the list: untap effects, Mox Opal with more artifacts, mana rocks instead of
  the two-mana lands, and mixes. `opal_*` and `remora_*` are game traces read to check that the new cards are played
  correctly.

## First run (score points; old measure 1.25 / 1 / 0.25, an attempt without protection counts half)

| Group | vs blanks | vs the best other cards |
|---|---|---|
| Six polymorph effects | +12.86 | |
| Lukka + Chaos Mutation | +1.07 | +0.18 |
| Necropotence line (Necropotence, Final Fortune, Borne Upon a Wind) | +7.29 | +5.77 |
| Reanimation pair | +1.01 | +0.13 |
| Underworld Breach pile (five cards) | +0.61 | -1.63 |
| All fourteen protection cards | +14.98 (backup +29.0 points) | |
| Seven free counterspells | +9.70 | |
| Three one-mana blue counterspells | +1.67 | |
| Three red blasts | +2.02 | |
| Defense Grid | +0.57 | |
| Ten tutors | +22.13 | |
| One-mana top-of-library tutors | +13.31 | |
| Dearer tutors | +4.48 | |
| Three weakest tutors | | +0.44 |
| Black rituals | +5.69 | |
| Red rituals | +4.11 | +1.51 |
| Zero-mana artifacts | +5.20 | |
| Big rocks (Mana Vault, Grim Monolith, ...) | +3.89 | |
| Springleaf Drum + Paradise Mantle | +1.89 | |
| Serum Powder | +0.77 | |
| Two-mana lands that stay (Ancient Tomb, ...) | +3.83 | |
| Two-mana lands that enter tapped | +2.29 | |
| Nine fetchlands | +6.94 | |
| Four weakest lands | +2.11 | +0.74 against four counterspells |

The Breach pile is the one group that costs speed for what it does here: the simulator stops at the attempt, and the
pile is how the deck wins afterwards. It stays in by decision, not by score. Everything else earns its slots.

## Second run (groups that are not in the list)

Nothing gains. Hidden Strings -0.13, Twiddle -0.32, Dramatic Reversal -0.35, Voltaic Key -0.40, Basalt Monolith
-0.42, whole untap packages -0.72 to -1.44 (and they barely depend on Mana Vault and Grim Monolith being there: -0.72
with them, -0.79 without). Mox Opal -0.19 (turn 1 +0.42, by turn 2 -0.30), with Jeweled Amulet -0.22, with two
zero-mana Baubles -0.85. Mana rocks instead of the tapped two-mana lands -0.79; mixes of both -0.11 to -0.16.

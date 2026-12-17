# Variants of the final list, packages, and Serum Powder

Everything here is measured against the final list of `../11_resolve_search` on the same games, with its score (turn 1
counts 1.5, turn 2 1, turn 3 0.1, each attempt for its chance to resolve against three Blue Farm decks).

`run.py` does two things:

- **Packages** (`groups.txt` -> `groups_result.txt`): each package of the final list against empty slots, 100,000 paired
  games. This says whether a package does anything.
- **Variants** (`<name>.txt`, `<name>_vs_final.txt`, `report.txt`): a package is taken out and banned, the slots are
  refilled by a climb over the usual candidates, and the result plays the final list on 200,000 paired games. This says
  whether the package earns its slots.

| Variant | Score | Turn 1 | By turn 2 | By turn 3 | Attempt resolves by turn 3 |
|---|---|---|---|---|---|
| `no_necro`: no Necropotence, Final Fortune, Borne Upon a Wind; the rituals no longer protected | -4.58 | -0.96 | -5.65 | -3.42 | 37.2% (final: 41.1%) |
| `no_reanimation`: no Entomb, Reanimate | -0.30 | -0.46 | -0.34 | -0.11 | 41.0% |
| `no_risky_tutors`: no Demonic Consultation, Tainted Pact (Gamble is not in the list) | -0.22 | -0.20 | +0.27 | +1.00 | 41.1% |
| `all_in`: none of the 17 protection cards | -9.75 | +0.88 | +5.29 | +4.58 | 31.1% |

Margins are 0.03 to 0.08. `../13_win_rate/lists.txt` has the same variants as a win rate, which also counts what happens
after Griselbrand arrives. There the risky tutors look better than here (they also find the pieces once he is in play)
and the reanimation spells come out level.

## Serum Powder

`powder*.txt`: Serum Powder in its slot against an empty slot and against other cards, 100,000 paired games.

- Against an empty slot: +0.58 +/- 0.04 score, +0.98 by turn 2. Against the best other cards for the slot (Morphic
  Pool, Jeweled Amulet, Dispel, Mox Opal): +0.26 to +0.32.
- `powder_keeps.txt`: the same when a hand holding Underworld Breach or Brain Freeze is never exiled
  (`--powderKeeps 1`): +0.53 against an empty slot, +0.21 to +0.27 against the other cards. The rule costs 0.05
  (`powder_rule_cost.txt`).
- `powder_mulligan_only.txt`: with Powder never used in mulligans the list loses 0.53: all of its value is the mulligan.

It stays.

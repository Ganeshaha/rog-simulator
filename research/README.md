# Research: finding the best polymorph list

The deck: Rograkh, Son of Rohgahh and Silas Renn, Seeker Adept, with Griselbrand as the only creature card. Any
polymorph effect on Rograkh finds Griselbrand; Necropotence is the second way to win. The question through all of
these folders is which 98 cards cast that win soonest, and how often with a counterspell to back it up.

Every number here comes from `optimize` (`src/bin/optimize.rs`). All comparisons are **paired**: game number g gets
the same shuffle in both lists, and a swapped card sits in the slot of the card it replaces, so two lists only differ
in the games where the changed cards mattered. That is why differences of a tenth of a point can be measured.

| Folder | Question | Answer in one line |
|---|---|---|
| `01_overnight_climb` | First automatic search | Superseded by 02. |
| `02_best_list_search` | Best list from three starting points, checked on held-out games | A list about 1.1 points better than the hand-built one; three starting points end within 0.2 of each other. |
| `03_card_groups` | What is a whole package worth (reanimation, Necropotence win, untap effects, Mox Opal with artifacts)? | Every group in the list earns its slots except the Breach pile, which is there to win after the attempt. No outside package gains. |
| `04_recheck` | Does the list survive unbiased, fixed-size measurements? | One swap: Strike It Rich -> Vexing Bauble. |
| `05_land_count` | How many lands? | 35 to 37. Each land less costs 0.6 points of "by turn 2" and buys a little backup (0.8 points for the first land, less after). |
| `06_rocks_and_draw` | Mana rocks, Mystic Remora, Rhystic Study? | None earns a slot on speed. |
| `07_tapped_lands` | What do the two-mana lands that enter tapped cost? | They slow 1.7% of games, speed up 2.3%; worth keeping. |
| `08_review` | Adversarial review of the list and the method | Two rules bugs fixed, one missed card (Ricochet Trap), and the list depends on what an unprotected attempt is worth. |
| `09_fast_list_search` | Search again with turn 1 and 2 weighted up and turn 3 almost ignored | Two swaps; Mox Opal does not make it. |
| `10_opponents` | How often do three Blue Farm decks have a free counterspell? | 47% of the time on turn 1, 46% on turn 2. A score built on that replaces "an unprotected attempt counts half". |
| `11_resolve_search` | Best list by attempts that *resolve* against those three decks | Four swaps from the 32-land start; ahead of the earlier lists by 0.2 to 0.3 points on this score, behind them when backup counts for less. |
| `12_variants` | What if a whole package goes (the Necropotence line, reanimation, the risky tutors, all protection)? And is Serum Powder worth its slot? | Necropotence -4.6 points, protection -9.8, reanimation -0.3, risky tutors -0.2. Serum Powder stays: +0.2 to +0.3 over the best other card. |
| `13_win_rate` | How many games does the list win against a pod? | About 31% against three Blue Farm decks in this model (22% to 42%), about 41% with one of them replaced by a deck that never interacts. The three searched lists tie. |
| `14_card_scan` | Did the searches miss a card? Every legal card read, the promising ones measured. | Nothing makes the attempt faster or safer (Boseiju, Mistrise Village, Overmaster and the tap-a-creature lands were added to the engine and do not make it). Burnt Offering and Mox Opal make a resolved Griselbrand win on the spot in 79% of games instead of 72%: about +0.5 points of win rate. |
| `summary` | Every stage's list on the same games, for the deck lab's first page | `lists/*.json`, read by `tools/build_findings.js`. |

## Reading the result files

- `T1`, `by T2`, `by T3`: share of games with a win attempt cast on turn 1, by turn 2, by turn 3.
- `score`: the weighted sum the search maximises (the weights are in each folder's notes).
- `free backup`, `any backup`: share of games where the attempt was cast with a free counterspell (or any protection)
  still usable. Protection means counterspells, Deflecting Swat, Misdirection, the red blasts, and Defense Grid,
  Vexing Bauble or an equipped Conqueror's Flail on the battlefield. Bounce such as Chain of Vapor is not protection.
- `+/-`: one standard error of a paired difference.
- A `.json` next to a `.txt` holds the same result for scripts.

## Rules the searches follow

- No creature card other than Griselbrand. A hand with Griselbrand in it is a mulligan unless it can cast Necropotence.
- `tools/poly_core.txt` is never cut: Griselbrand, the polymorph effects, the cards that win after the attempt, the
  core fast mana and the five-colour lands.
- No plain single-colour lands; a single-colour land has to do something more (two mana, an ability).
- London mulligan with one free mulligan.

## Running a study again

Build the optimiser (`cargo build --release`) and run the script from the repository root, for example
`bash research/11_resolve_search/run.sh`. Each study ran against a frozen copy of the program, `optimize.exe` in its
own folder; these are not in the repository, so copy `target/release/optimize.exe` there first. The scripts skip
steps whose result file exists. The engine changed between studies (new cards, the two fixes of `08_review`), so an
old study run again today gives slightly different numbers. The studies were run in the folders `overnight/`,
`search/` and `search2/` and moved here afterwards; paths inside the result files were rewritten to match.

## Limits

The simulator counts a win attempt that is **cast**. Nobody interacts, life is not tracked, and what happens after
Griselbrand arrives is not played. `10_opponents` and `--resist` put a number on opposing counterspells, with
judgment values that are listed there; `13_win_rate` estimates what happens after Griselbrand arrives, outside the engine. A list that is best here is the fastest and best-protected list, not
necessarily the one that wins the most games.

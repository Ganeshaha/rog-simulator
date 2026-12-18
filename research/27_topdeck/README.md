# research/27_topdeck: who we actually sit with (TopDeck, last two months)

**Question.** How many blue decks, and how many Blue Farm decks, does a blue deck like ours meet at a four-player table?
How much interaction do those opponents play, compared with the "3 Blue Farm" pod we rank lists against?

**Data.** The TopDeck API, read with the owner's Tournament Scouter key (Windows Credential Manager; never printed or saved).
- **Events:** every cEDH ("EDH") event with 32 or more players that started from 2026-10-18 to 2026-12-17: 222 events.
- **Lists:** 184 events had at least half their decklists posted. Those give 8,585 lists, 9,747 Swiss pods of four (88% with all four lists known) and 652 top-cut pods.
- **By size:** 112 events of 32-49 players, 62 of 50-99, and 10 of 100 or more.
- **Colour:** a deck is "blue" when its commanders' colour identity has U (Scryfall).

Full tables: [results.md](results.md). Numbers for the model: [field_summary.json](field_summary.json).

## Headline numbers

**The field.** 74.2% of lists are blue. Blue Farm (Kraum / Tymna) is 10.6% of the field, the single most played deck. Kinnan is 8.3%, Rograkh / Thrasios 5.7%, Sisay 5.6% and our own Rograkh / Silas 5.1%. The shares barely change with event size: Blue Farm is 9.1% at 32-49 players, 11.7% at 50-99 and 12.2% at 100+.

**Blue decks per pod** (Swiss, all four lists known):

| Blue decks at the table | 0 | 1 | 2 | 3 | 4 | Mean |
|---|---|---|---|---|---|---|
| Observed | 0.5% | 5.1% | 21.1% | 41.9% | 31.3% | 2.98 |
| Seats filled at random from the field | 0.4% | 5.1% | 22.0% | 42.2% | 30.3% | 2.97 |

Pairings do not cluster blue decks: the pods look like random draws from the field.

**What a blue deck sits with** (its three opponents, 25,461 seats):

| Opponents | 0 | 1 | 2 | 3 | Mean |
|---|---|---|---|---|---|
| Blue | 1.7% | 14.1% | 42.2% | 42.0% | 2.24 |
| Blue Farm | 70.8% | 25.4% | 3.7% | 0.2% | 0.33 |

Two Blue Farm opponents happen in 4% of games and three in 0.2%. Our reference pod, three Blue Farm opponents, is a stress test, not the typical table.

**Interaction at the table.** These are cards in the three opponents' 99s, summed, against three Blue Farm lists (research/19):

| Group | Real table (mean, 10th-90th pct) | Three Blue Farm | Real as farm equivalents |
|---|---|---|---|
| A free counters | 14.1 (7-21) | 20.7 | 2.0 |
| B one-mana counters | 10.9 (6-16) | 17.3 | 1.9 |
| C Silence-type stoppers | 2.6 (0-5) | 5.2 | 1.5 |
| D instant removal / bounce for Rograkh | 10.7 (7-15) | 14.8 | 2.2 |
| E answers to an artifact in play | 7.4 (5-10) | 8.5 | 2.6 |
| F tutors that find an instant | 11.2 (4-18) | 24.5 | 1.4 |
| H stax that hurts our lines | 3.8 (1-8) | 1.6 | |
| R graveyard hate (reanimation, Breach) | 1.5 (0-3) | 0.1 | |

Measured by free counterspells, the table equals about two Blue Farm decks. The 3-farm counts above use this study's Blue Farm averages (6.90 A, 5.75 B per list), which match research/19's. Bucketing each table's free counters to the nearest whole number of farm equivalents gives: 0: 3.4%, 1: 20.8%, 2: 48.1%, 3: 27.7%.

The other blue decks are lighter than Blue Farm: 5.9 free and 4.2 one-mana counters per list, against 6.9 and 5.75. Non-blue decks bring things Blue Farm doesn't, and both hurt particular lines:
- **Stax** (Drannith Magistrate 8.5%, Deafening Silence 8.9%, Opposition Agent 15.4%, Vexing Bauble 25.1%, Grafdigger's Cage 8.4%).
- **Graveyard hate** (Endurance 14.1%, Deathrite Shaman 14.7%, Dauthi Voidwalker 3.5%).

## What it means for the model

1. **Rank against the field, not only against 3farm_removal.** A real table carries about two farms' worth of counterspells, with more removal and stax than Blue Farm. A crude field weighting of the existing pods: 1farm 21%, 2farm 48%, 3farm 28%.
2. **The proper model: real tables.** `field/field.json` (gitignored, rebuilt by `scripts/field.py`) holds every opponent list (8,424 lists) and the 25,461 observed tables. The pod model in `after/` can draw a whole observed table per trial and run its cards through the same rules it uses for Blue Farm. A non-blue deck's flags are mostly empty, so it counts as passive; Swords, Snuff Out, Lightning Bolt and Silence still count. The work is in `after/src/pod.rs` (scenarios / cycle `--field`), and it needs the card data in `field/cards_field.json`.
3. **Not modelled yet:** stax pieces and graveyard hate in play (Endurance, Deathrite), and races from non-Blue-Farm combo decks (Kinnan, Sisay and others win by other routes than Oracle + Consultation). The cycle model's race counts only Oracle / Consultation / Ad Nauseam lines.

## Files
- `scripts/fetch.py` (TopDeck pull), `parse.py` (lists and pods), `scry.py` (Scryfall card data), `candidates.py` (oracle-text scan for interaction, reviewed by hand into the groups), `analyze.py` (tables), `field.py` (the pod model's input).
- `raw/` (gitignored: TopDeck player ids), `field/` (gitignored: 12 MB, rebuilt by `field.py`).

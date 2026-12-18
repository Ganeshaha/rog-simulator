# Rograkh / Silas win-attempt simulator

Goldfish simulator: how often can a list **cast** a win attempt on turn 1, by turn 2 and by turn 3, and how often
does it still hold protection for that attempt?

Two outcomes are tracked separately:

- **Real win**: Ad Nauseam, any polymorph effect with a creature of ours in play (Polymorph, Transmogrify, Reality
  Scramble, Chaos Mutation, Divergent Transformations, Lukka with an immediate −2), Thassa's Oracle with Demonic
  Consultation / Tainted Pact cast in response to its trigger, or the natural Underworld Breach win (see below).
- **Cast Necro**: Necropotence hits the stack. Good enough to keep a hand and stop mulliganing, but reported in its
  own column.

Alongside both, the report says how often the attempt was cast **with backup still in hand** (see "Backup").

Decks: `decks/rogsi_classic.txt` (deck A, Ad Nauseam / Necro) and `decks/poly_rog.txt` (deck B, "THE BIG G",
polymorph into Griselbrand).

`research/` holds the studies that used these tools to find the fastest polymorph list with backup: automatic
searches, card-group tests, a land count, an adversarial review, and a model of what three opposing Blue Farm decks
hold when we go for the win. Start at [research/README.md](research/README.md). The lists they produced are in
`decks/custom/` ([decks/README.md](decks/README.md)).

## Folders

```
src/        the Rust simulators: sim/ (Rograkh/Silas engine), dack/ (Dack engine), pool.rs (all cores), util.rs
src/bin/    run, run_dack, optimize, chart_csv: the command-line tools; lab: the games behind the deck lab page
tests/      the scenario tests (cargo test): hand-checked hands, card rules, the rulings audit, the deck lab
examples/   prof.rs, a profiling harness for the planner
gui/        server.js, index.html: the deck lab page (a Node server that hands the games to src/bin/lab.rs)
cli/        run_all.sh (policy variants)
tools/      import_edhtop16.js, scryfall.js (Node); kinds.js (the card kinds) and gen_tables.js (writes
            src/sim/tables.rs from it); card lists for the optimiser (tools/README.md)
decks/      rogsi_classic.txt, poly_rog.txt, dack.txt; tournament/ (imported); custom/ (built here)
data/       cards.json, cards_dack.json (card data from Scryfall); cache/ (saved results, safe to delete)
results/    headline.txt and .json, dack.txt, variants.txt, chart.csv; archive/ (older runs)
research/   the list studies, numbered in the order they were done (research/README.md)
```

There is one engine, in Rust. The deck lab's Node server serves the page, keeps the lists and the card data, and
passes every game to `lab`, a process it starts (and builds, when the sources are newer than the program). The
engine was first written in JavaScript; the Rust port was checked to play exactly the same games (reports, game
logs, the deck lab's results) before the JavaScript one was removed, and it still shuffles, sorts and prints the way
that one did. To add a card kind: define it in `tools/kinds.js`, run `npm run tables`, and write its rule in
`src/sim/expand.rs`.

## Running

The simulators need Rust (https://rustup.rs; on Windows with the Visual Studio C++ build tools). The deck lab page and
the importer need Node 18 or newer. `cargo build --release` once, then the tools are in `target\release\`
(or use `cargo run --release --bin <tool> -- <options>`, which builds first).

```
cargo test --release         # every scenario: 130+ hands for A and B, the newer cards, the rules, Dack
npm run gui                  # the deck lab page (or double-click "Deck lab.cmd")
run                          # both decks, 20,000 games each
run --deck B --trace 5       # print five whole games line by line
run --deck decks/custom/poly_rog_best.txt --trace 5 --kinds 1   # any list file; --kinds lists what each card is simulated as
run --games 50000 --floor 4  # any setting of the engine is a flag (`Cfg::KEYS` in src/sim/mod.rs)
sh cli/run_all.sh > results/variants.txt  # mulligan-policy variants (aim for turn 1, accept turn 3, floors, no mulligans)
npm run headline > results/headline.txt   # the headline run: 10,005 games, seed 777, raw counts in results/headline.json
npm run dack > results/dack.txt
npm run chart                # results/chart.csv: the three-deck comparison table behind the chart
optimize cuts --deck decks/poly_rog.txt     # what each card of a list is worth for speed
optimize adds --deck decks/poly_rog.txt --cands tools/speed_candidates.txt --slot "Mindbreak Trap"
optimize cmp  --deck decks/poly_rog.txt --with decks/custom/poly_rog_fast.txt --games 20000
optimize climb --deck decks/poly_rog.txt --cands tools/poly_candidates.txt --keep tools/poly_keep.txt --out decks/custom/new.txt
optimize packs --deck decks/custom/poly_rog_best.txt --packs research/03_card_groups/first/packs.txt   # whole groups of cards, in or out together
optimize whatif --deck decks/custom/poly_rog_best.txt --alt tappedLands=0     # the same list and games under another setting
optimize stats --deck decks/custom/poly_rog_best.txt --weights 1.5,1,0.1 --resist research/10_opponents/resist.json
```

`optimize` plays paired games: game number g always gets the same shuffle, and a swap replaces a card in
place, so two lists that differ by one card only differ in the games where that card mattered. Its score for a game
is 1 for an attempt on turn 1, 2/3 on turn 2, 1/3 on turn 3 (the average of "on turn 1", "by turn 2" and "by turn
3"); a polymorph that cannot find Griselbrand scores nothing. `--weights 1.25,1,0.25` sets another score for an
attempt on turn 1, 2, 3, and `--necroWeight 0.5` counts a Necropotence attempt as half a win. `--noBackup 0.5`
counts an attempt with no protection in hand as half of a protected one, which makes `cuts`, `adds` and `climb` value
counterspells; the summary line then also gives the share of games with any backup (free or paid) at the attempt.

`--resist research/10_opponents/resist.json` replaces `--noBackup` with a measured value: each attempt counts for the
chance that it resolves against three opponents, given the turn, the kind of win and the backup in hand. The table
comes from 48 tournament Blue Farm lists (`research/10_opponents`). A table made by `rogsim-after scenarios` since
research/17 has one per kind of attempt (Necropotence, a blue or red polymorph, Divergent Transformations, Reality
Scramble, Lukka, Reanimate, Beseech the Mirror casting a polymorph or Necropotence, Proteus Staff cast this turn or
already in play: what can counter or answer each, see `after/README.md`); `--attemptClasses false` or an older file
uses the two tables of before (polymorph, Necropotence); how a fight over the attempt is decided is
written at `resist_table` in `src/bin/optimize.rs`. The summary line then also gives "resolves": the share of games
with an attempt that gets through on turn 1, by turn 2 and by turn 3.

`cmp` and `whatif` also print where the games moved (a table of "attempt on turn x before, turn y after"), and
`--show N` prints N of the games that changed, play by play, in both versions (`--showDir later` for the ones that got
slower, `--showFrom` / `--showTurn` to pick a turn).

`cuts` and `adds` can finish sooner. `--keep tools/poly_core.txt` leaves out the cards that are never cut (`cuts` does
not measure them, `climb` never swaps them). `--stop` plays the games in rounds of `--round` (2000) and stops a card once
the +/- of its score is no more than `--tol` (0.04 points) or `--rel` (0.1) of the value itself; `--games` is then the
most any card gets, and the table shows how many each one got. No game is played differently: a card that stops early
is measured on the first games of the run. On the 98-card polymorph list both together halve the time of `cuts`.

`optimize climb` builds a faster list by itself. Each round it measures what every card is worth (against a blank)
and what every candidate of `--cands` would be worth in the weakest slot, then tries the swaps "best candidate for
weakest card" in order. A swap is kept only when the new list beats the old one on `--verify` paired games (default
20,000) by `--z` standard errors (default 1.5). Cards named in `--keep` are never cut, and Griselbrand never is;
`tools/poly_keep.txt` holds the cards the polymorph list needs to win after the attempt, which the simulator does
not play. The games used to choose are also the games used to measure, so check the result on another `--seed`.

`run` and `run_dack` cut a run into chunks of `--chunk` games (default 25), each with its own seed (`seed + i * 7919`),
and every thread takes the next chunk when it finishes one. A run is repeated exactly with the same `--seed`, `--games`
and `--chunk`, on any number of threads (`--threads N`, default every logical processor). The old JavaScript runners
gave each of their T threads one chunk of ceil(games / T) games, so `--chunk 667` reproduces the 15-thread headline
runs exactly.

## Deck lab: edit a list and see what changes

```
npm run gui                  # opens http://localhost:4517   (node gui/server.js --port N --threads N --no-open)
node tools/import_edhtop16.js "<saved EDHTop16 commander page>.html"    # download the lists it links to (last 3 months by default)
```

`tools/import_edhtop16.js` reads a commander page saved from edhtop16.com, fetches each decklist it lists (`--since
YYYY-MM-DD` or `--months N` to change the window) into `decks/tournament/`, and pulls any card it has not seen from
Scryfall into `data/cards.json`. Only card names and the public tournament links are sent.

The page is served to this machine only. It has four tabs:

- **Test a list.** Pick a list (yours, a tournament list, or one saved here), remove cards with the × next to them,
  add cards by name (the box searches Scryfall), and run. With edits, the original and the edited list play the same
  numbered games: same shuffles, with each added card sitting in the slot of a removed one. So the change is measured
  on the games where the swapped cards mattered, and its ± margin is far tighter than comparing two separate runs.
  The results show the headline figures, what was cast by turn (win and Necropotence apart), the change with its 95%
  margin, how much of it had backup, the hand sizes kept, and what the wheels did. Every chart has a table under "All
  figures as a table". Hover a card name for its picture. Edited lists can be saved, copied as text, or deleted, and
  a list can be pasted in as text ("New list from text").
- **Card impact.** Swaps each card in turn for a blank of the same colour and replays the same games, then ranks the
  cards by how many points each one adds. Poly Rog takes about 5 seconds a card at 1,000 games, Rogsi Classic about
  twice that; each card is only ever measured once.
- **Sample games.** Whole games line by line with real card names, filtered by what happened (attempt on turn 1, no
  attempt, a wheel cast, kept on five or fewer, and so on).
- **Compare lists.** Every list under the current settings, as a chart and a table.

Results are saved in `data/cache/` per list, settings and engine version, so nothing is simulated twice; results from
an older engine are removed when the page starts.

The card list is grouped by what the simulator does with each card. **Cards under "Not simulated" only fill a slot**:
they keep their colour (Chrome Mox, Force of Will) and do nothing else, so swapping one for another changes nothing.
A land or a simple mana rock the simulator has never been told about is read from its rules text (shown on the card's
row); anything else unknown is treated as not simulated.

Settings on the page:

- **Wheels** (Wheel of Fortune, Windfall, Timetwister): never cast; cast as soon as it can be paid for when the hand
  has no guaranteed line; or always cast when affordable unless an attempt can be cast that turn. Before a wheel the
  hand is emptied for mana (rituals, rocks, Lion's Eye Diamond cracked in response), and the new seven is played with
  what is floating. For every game with a wheel, the same game is also played out with the wheel left in hand, which
  is where the "wheel held" bars come from.
- **Keep a hand because it can wheel**: by default only a guaranteed attempt is a keep, so wheel hands are mostly
  mulliganed away and wheels are rarely cast. Turn this on to keep hands sure to wheel on turn 1 or by turn 2.
- **Jeska's Will**: how much red it makes (the fullest opposing hand). Default 6.
- **Serum Powder**: used in mulligans whenever the hand is not a keep, unless Griselbrand is also in it.
- **Lion's Eye Diamond in response to Diabolic Intent**: on by default, as for the other tutors to hand.
- **Compare with**: the original list under the same settings, or with wheels never cast, or with Serum Powder unused.

Cards added for the imported lists: Necrodominance (counted as Necropotence), Talismans and Signets, Mishra's Workshop
(three mana a turn, artifact spells only, Silas included), Talon Gates of Madara, Darkwater Catacombs, lands that
enter tapped, Relic of Legends (taps Rograkh too), Relic of Sauron, Gilded Lotus, Moonsnare Prototype, Manifold and
Voltaic Key (untap Mana Vault, Grim Monolith or Sol Ring, also a turn later), Chromatic Star. Not counted as attempts:
Underworld Breach lines, Bolas's Citadel, Peer into the Abyss. Not simulated at all: card draw (Gitaxian Probe, Borne
Upon a Wind, Mystic Remora, Rhystic Study, Sensei's Divining Top), Urza's Saga's third chapter, Demonic Counsel,
Transmute Artifact, Dramatic Reversal, Tezzeret.

## Speed

Nearly all the time goes to the planner's search. Several things keep it fast, and none changes a result: the set of
positions a search has already visited is an exact hash set, so the inner loop allocates nothing; move lists are reused
rather than allocated; searches whose outcome follows from one already made are skipped (see the comments in
`find_best`); and the ways to pay a cost from a given mana pool are remembered, with a small cache of
the most recent ones in front. After changing the planner, rerun with the same `--seed`, `--games` and `--chunk` and
compare the output (the JSON includes the number of positions searched): it should be identical.

Game cost is very uneven: most games take a few milliseconds, a few take seconds, and the slowest 5% of games are
about half the total time. Small chunks (the default 25) let the other threads carry on while one works through a slow
game. On a 24-core Core Ultra 7 270K Plus, the headline run (10,005 games of each deck) takes about 5 s, against 70 s
for the JavaScript runner on 15 threads (Node stopped getting faster beyond about 8 threads). One thread is about 2.7
times as fast as one Node thread. Dack: 0.7 s against 11 s.

`cargo run --release --example prof -- decks/poly_rog.txt 600` profiles the engine on Windows without admin rights
(a thread samples where the game thread is, and prints the hottest functions and lines).

## What is modelled

**Mana.** Every unit of mana remembers which colours it can be. Costs are paid exactly: BBB for Necropotence,
3BB for Ad Nauseam, 3U for Polymorph, 2RR for Reality Scramble. The payment code is checked against brute force
in `tests/test_sim.rs`.

**Turn structure.** Untap, upkeep, draw (everyone draws on turn 1 in multiplayer), main phase, combat triggers.
One land a turn. Mana empties between turns. Mana Vault and Grim Monolith do not untap. Summoning sickness applies
to Paradise Mantle but not to Springleaf Drum.

**Tutors.** Vampiric / Mystical / Imperial Seal / Scheming Symmetry put the card on top, so it arrives with the
next draw (and replaces that draw). Vampiric and Mystical can be cast in the upkeep. Mystical only finds instants and
sorceries (so not Necropotence or Lukka). Vampiric Tutor in the upkeep can also be paid with Peat Bog (a depletion
counter), Ebon Stronghold (sacrificed) or Phyrexian Tower (sacrificing a creature); the second black mana is lost when the
upkeep ends, and the land is spent for the turn (`--upkeepLands false`: as before, they cannot). Demonic Tutor, Diabolic Intent (sacrifices a creature), Tainted Pact,
Wishclaw Talisman (cast 1B, activate {1} on your own turn) and Beseech the Mirror put the card in hand. Beseech
bargained (sacrificing an artifact, enchantment or token) casts a card of mana value 4 or less for free. Fetchlands
and tutors shuffle, so they are never used while a tutored card is waiting on top.

Tainted Pact and Demonic Consultation follow their text: they dig from the top, exile every card they pass and do
not shuffle (cards bottomed in the mulligan stay at the bottom). Tainted Pact stops at the first card that still
completes the line, not only at the one card the plan had in mind. Because nobody knows what is left afterwards, a
line never counts on another search of the library after one of them: other tutors and Beseech the Mirror come first.

Grim Tutor is a second Demonic Tutor at 1BB. Infernal Tutor only finds any card with an empty hand, so it is cast with
Lion's Eye Diamond cracked in response. Personal Tutor puts a sorcery on top (a polymorph, not Necropotence) at
sorcery speed. Lim-Dûl's Vault is treated as any card to the top, in your own main phase.

**Reanimation.** Entomb and Buried Alive put Griselbrand from the library into the graveyard (the library is
shuffled, so not with a tutored card waiting on top, and not after Tainted Pact or Demonic Consultation). Reanimate,
Animate Dead, Dance of the Dead, Goryo's Vengeance, Exhume, Shallow Grave and Necromancy then put him onto the
battlefield, which counts as a real win like a polymorph (Shallow Grave and Goryo's Vengeance exile him at end of
turn; the simulator does not look past the attempt). Tutors find either half. While he is in the graveyard the
polymorphs find nothing. A Griselbrand in hand gets there by a discard: Faithless Looting or Careful Study (the two
cards are really drawn, he and the least useful card are discarded), Lion's Eye Diamond, a wheel, or Gamble's random
discard. With the Diamond on the battlefield the spells that take no target on the stack (Exhume, Shallow Grave,
Necromancy) can be cast with him still in hand: the Diamond is cracked in response. So in a list with these cards a
hand that holds Griselbrand is a keep when it can cast Necropotence or discard and reanimate him. Not modelled: the
life Reanimate costs, the creatures Exhume gives the opponents, discarding to hand size.

**The natural Underworld Breach win** (`--breachWin`, on by default). In a list with Underworld Breach, Lion's Eye
Diamond, Brain Freeze and Mnemonic Betrayal or Praetor's Grasp, the attempt can be Underworld Breach itself, with no
Griselbrand: in the main phase, cast Breach ({1}{R}, or for free from a bargained Beseech the Mirror), cast the Diamond
if it is not on the battlefield yet, crack it once Breach has resolved (the hand is discarded, three mana float), cast
Brain Freeze from the graveyard and loop the Diamond and Brain Freeze by escape until the library is milled, then
Mnemonic Betrayal or Praetor's Grasp casts an opposing Thassa's Oracle. The line needs, once the Diamond is cracked,
3 graveyard cards besides the Diamond and Brain Freeze (`--breachFuel`; Breach is cast first, so the first Brain Freeze has
storm 1 or more and mills six, more than the Diamond's escape exiles; it was 6 before research/17), and a finisher in the library or in hand (it is
discarded with the rest and cast from the graveyard; a finisher exiled by Consultation, Tainted Pact or Chrome Mox is
gone). Tutors find the pieces, also the ones that put a card on top (turn-1 Mystical Tutor for Brain Freeze). The
graveyard is counted conservatively: spent instants and sorceries, fetch lands, Lotus Petal, sacrificed lands (City of
Traitors, Crystal Vein, Rain of Filth, the "sacrifice for two" lands, an empty depletion land), Mox Diamond's discard,
Gamble's discard, the cards Faithless Looting and Careful Study discard, a cracked Diamond with the hand it took,
Mishra's / Urza's Bauble, Chromatic Star, a wheel and the hand it replaced (Timetwister: only itself), and An Offer
You Can't Refuse with the spell it counters. Not counted: creatures sacrificed (Rograkh goes to the command zone
anyway), bargained or sacrificed artifacts (Vexing Bauble, Petal under Beseech), Glimmervoid and Thran Quarry, Brain
Freeze or the Diamond already in the graveyard. It is a real win, taken first when it is there, and a hand holding
Griselbrand is a keep with it (no polymorph needs him). With Vexing Bauble in play one mana more is kept to sacrifice
it before the free Diamond is cast. Force of Will, Misdirection and Disrupting Shoal (exile a blue card) only count as
backup when the line has a card of fuel to spare, Commandeer when it has two. With `--breachWin false` the four cards
are blanks of their colour again and every game plays exactly as before (checked: the same numbers and traces).

**Demonic Consultation held for lines without Griselbrand** (`--consultSafe`, on by default). Before the attempt,
Consultation is cast as a tutor only for a card whose line does not need Griselbrand afterwards: Necropotence, or a
piece of the natural Breach win. It is never cast for a polymorph (it could exile him) and otherwise stays in hand for
after Griselbrand. Tainted Pact is unchanged. `--consultSafe false` is the old behaviour.

**Untap effects.** Dramatic Reversal untaps every nonland permanent; Hidden Strings two permanents, Twiddle and
Dream's Grip one, Snap two lands (it returns Rograkh, who is recast for free). The planner tries the targets that give
the most mana back. Cipher is ignored.

**More lands.** Peat Bog and Saprazzan Skerry work like Sandstone Needle in their colour. Svyelunite Temple, Ebon
Stronghold and Dwarven Ruins enter tapped, tap for one, or are sacrificed for two.

**Slow polymorphs.** Shifting Shadow is cast on a creature of ours and counts as a win in the next upkeep, when its
trigger turns that creature into Griselbrand (it goes away if the creature is sacrificed first). Proteus Staff ({3})
counts when it is activated ({2}{U}, sorcery speed), on the turn it is cast or later. The trace says which: cast this
turn, its spell could be countered (the ability cannot); already on the battlefield, nothing but removal on Rograkh stops
it. `optimize --resist` scores the two cases with their own tables.

**Card draw.** Brainstorm, Ponder, Preordain, Gitaxian Probe, Faithless Looting and Night's Whisper are no use to the
planner, which only counts on cards it knows, and a hand is never kept because of them. In play they are cast with
mana that would go unused anyway: just before a turn is passed, and on the last turn when the hand has no line. The
cards are really drawn, and the game plans again with them. Brainstorm puts back the two least useful cards that
leave the best line standing, a Griselbrand in hand first (so the polymorphs find him again); the two stay on top of
the library until something shuffles it. Ponder keeps the card that makes a line (and one more for next turn if that
helps) or shuffles; Preordain sends what it does not want to the bottom. A cantrip is held back when it is the blue
card a Force of Will needs, Chrome Mox fodder, or a card Gamble needs in hand. `--cantrips false` turns all of it off.

**Risk.** Demonic Consultation exiles the top six first; when the named card is among them (6/library-size of the
time) the whole library goes and the game is scored as a miss.
Gamble discards a random card from the real hand, so it hits (n-1)/n of the time with n cards in hand when it
resolves: 6/7 from a full seven, 3/4 from four cards, 2/3 from three. It therefore gets worse with every mulligan.
A Gamble line counts as a keep down to three cards (67%, `--gambleMin`), because that still beats the chance of
finding a guaranteed hand one mulligan lower. Gamble is cast as soon as it can be paid for, before the rest of the
hand is played out. Consultation named for a card that is not in the deck (the Oracle
combo) carries no risk.

**Preference when a hand can do several things by turn 2.** Least risky line first, then a real win before
Necropotence, then the earliest turn. So a guaranteed turn-2 Ad Nauseam is chosen over a turn-1 Necropotence, and a
guaranteed turn 2 over an 80% turn 1.

**Backup.** When the attempt is cast, the cards still in hand are checked for protection. Hands are never
mulliganed for it; it is only recorded. Between two lines that are otherwise equal (same risk, same kind of attempt,
same turn) the planner takes the one that keeps the protection, for example by imprinting a different card on Chrome
Mox. *Free* backup: Force of Will, Misdirection or Disrupting Shoal with another blue card, Commandeer with two, Pact of Negation,
Fierce Guardianship or Deflecting Swat with a commander in play, Daze with an Island in play, Mental Misstep
(Phyrexian mana; it only answers one-mana spells). *Paid* backup adds, when the mana is left over after the attempt,
Flusterstorm / Swan Song / An Offer You Can't Refuse, Pyroblast / Red Elemental Blast and a hard-cast Force of
Negation. Three cards protect from the battlefield and count like free backup, but only in a line the planner is
asked to protect (they are never cast when the hand has no protected line on its fastest turn): Defense Grid in
play; Vexing Bauble in play with one mana left after the attempt to sacrifice it (while it is in play nothing of
ours can be cast for free either: no Rograkh, no Moxen, no free counterspells); Conqueror's Flail cast (2) and
equipped (2) to a creature of ours. Disrupting Shoal only counters a spell with the mana value of the card exiled to it; like Mental Misstep it is
counted in full all the same. Not counted: Mindbreak Trap, Hexing Squelcher.

An attempt paid for with mana from Boseiju, Who Shelters All (instants and sorceries, one mana less from it) or
Mistrise Village (one blue more) cannot be countered. It is scored with its own table (`pods_unc` in the pod files):
only removal on Rograkh, Mindbreak Trap and the like still stop it. Overmaster counts as a one-mana red answer when
the attempt is an instant or sorcery.

An Offer You Can't Refuse can also be cast on one of our own spells for two Treasures (`--offerTreasure false`
turns this off): on a zero-mana artifact or a Deadly Rollick that then never resolves, or on a free counterspell we
pointed at a spell we are casting anyway (Pact of Negation at any spell, Fierce Guardianship at a noncreature spell
with a commander in play, Mental Misstep at a one-mana spell). Force of Will, Misdirection and Daze are not used
this way.

Two settings, both off by default, play for protection instead of only recording it. `--waitBackup 2` holds an
attempt that has no protection when the cards in hand give a protected attempt of the same kind on a later turn, no
later than the turn given: a turn-1 Necropotence waits for turn 2 if that leaves the blue mana for Flusterstorm.
With 2 it costs turn-1 attempts only; with 3 it also gives up turn-2 attempts. `--keepProt 1000` makes a mulligan
that has to put cards on the bottom hold on to usable protection when the line is the same either way (the default
decides by card priority, where a spare land or ritual often outranks a counterspell). Neither changes which
hands are kept.

**Mana pieces.** Dark Ritual, Cabal Ritual (no threshold), Culling the Weak / Infernal Plunge (sacrifice Rograkh;
recasting him costs 2), Rite of Flame, Desperate / Pyretic Ritual, Jeska's Will, Rain of Filth, Simian Spirit Guide,
Strike It Rich, Flare of Duplication (for free by sacrificing a nontoken red creature, Rograkh in these lists, to copy
a ritual; a creature can only be sacrificed once, so with Culling the Weak it needs a second red creature, and a
polymorph afterwards needs Rograkh recast, {2} more each time; Necropotence and the Breach win do not), Lotus Petal, LED (including
"crack it in response to a tutor"), Chrome Mox (imprint colour matters), Mox Diamond (needs a land), Mox Opal
(metalcraft), Mox Amber (red only with Rograkh; blue/black with Silas), Sol Ring, Mana Vault, Grim Monolith, Arcane
Signet, Fellwar Stone, Springleaf Drum, Paradise Mantle, Jeweled Amulet, Ancient Tomb, City of Traitors, Gemstone
Caverns (pre-game only when not the starting player), Phyrexian Tower, Crystal Vein, Sandstone Needle, Birgi, Geist
of Saint Thalia, Curse of Opulence and Guild Artisan (Rograkh attacks from turn 2), Ragavan.

**Mulligans.** First one free, then London mulligan (draw seven, bottom one more each time). For 6 cards and fewer
every subset of the seven is tried. Serum Powder is used when the hand is not a keep (never if it would exile
Griselbrand). As the Comprehensive Rules have it (103.5: the cards for a mulligan go to the bottom as the seven are drawn;
103.5b: Powder is used when you could mulligan, that is after that), Powder exiles the cards left in hand and draws as many.
`--powderLondon true` is the what-if of research/16's audit: Powder exiles all seven and seven new cards are drawn, then
the bottoming is chosen. Bottomed cards stay tutorable but cannot be drawn until the library is shuffled. In a list whose only
creature card is Griselbrand, a hand that holds him is a mulligan unless it can cast Necropotence: while he is in hand
the polymorph lines do not count, and a polymorph is not cast. When cards go to the bottom he goes first, as soon as
the other six make a hand.

**Decisions.** A depth-first planner searches every legal line using only known cards. A hand "has it" when the
planner finds a line that needs no further draws. When no such line exists, candidate plays are proposed (plain
development, plus the opening moves of lines that would work under sampled draws) and each is scored exactly over
every card the next draw could be. The real library order is never used to make a decision.

## Deck C: Dack Fayden, Helping Hand

`src/dack/`, `src/bin/run_dack.rs`, `tests/test_dack.rs`, `decks/dack.txt`. The "win" is the turn {4}{W}{W} is available
(five mana with Pearl Medallion), so two of the six must be white.

```
cargo test --release --test test_dack
run_dack                   # keep a guaranteed turn 2; at 4 cards or fewer a guaranteed turn 3 is also a keep
run_dack --t3at 7          # a guaranteed turn-3 hand is a keep at any size
run_dack --t3at 0          # the strict rule of A and B: keep only a guaranteed turn 2
run_dack --noMull
run_dack --trace 5
```

Modelled: Mana Vault / Grim Monolith / Basalt Monolith stay tapped until something untaps them (Manifold Key,
Voltaic Key, Tezzeret's 0), so they can be cast early and used on that turn, on a later turn, or both; LED for
WWW; Mishra's Workshop mana only pays for artifact spells; Great Hall of the Citadel ({1} for two mana for a
legendary spell); Cavern of Souls (one white for Dack, uncounterable); filter lands and Prismatic Lens ({1},T: any
colour); Remote Farm, Ruins of Trokair, Crystal Vein, City of Traitors, Ancient Tomb, Gemstone Caverns; Urza's Saga
(chapter III on turn 3 fetches Mana Vault or similar); The Mycosynth Gardens becoming a second LED (X=0); Chrome Mox
(white card), Mox Diamond (land), Mox Opal (three artifacts); Coalition Relic's charge counter; Jeweled Amulet; Tooth
of Ramos; Enlightened Tutor, Moonsilver Key, Expedition Map, Tezzeret -3; Kozilek's Command and Warping Wail as mana
kept for a later turn; Bucknard's Everfull Purse (the planner counts on one Treasure, the game rolls the d4).

Not modelled: Brainstone, Inventors' Fair, Urza's Cave, Talon Gates' {4} ability, Mycosynth Gardens copying anything
but LED, Smothering Tithe. Sphere of Resistance, Trinisphere, Void Mirror and Vexing Bauble are never cast.

## Assumptions worth knowing

- Nobody interacts. A cast spell counts, whether or not it would resolve.
- Exotic Orchard and Fellwar Stone make any of U/B/R, except on turn 1 as the starting player, when no opponent has
  a land yet and they make nothing.
- Jeska's Will adds 6 red (`--oppHand`). Its "exile three cards" half is ignored.
- Divergent Transformations always costs 3R (four mana). Its second target is an opponent's creature when one exists:
  drawn once a game, there is one on our turn 1 / 2 / 3 with chance 30% / 70% / 90% (the guess of
  `research/10_opponents/scenarios.py`), never on turn 1 as the starting player; otherwise it needs two creatures of our own
  (`--divergentOdds false`: an opponent's creature always, except on turn 1 as the starting player, as before;
  `--divergentStrict true` requires two of our own always).
- Deflecting Swat, Misdirection, Redirect Lightning and Ricochet Trap answer a counterspell aimed at the attempt by changing
  its target to themselves (`--redirectStops false` makes them blanks, a what-if).
- Ragavan connects when he attacks (`--ragavanHits false`).
- Not modelled, so slightly pessimistic: Mystic Remora / Rhystic Study draws, Borne Upon a Wind, Yawgmoth's Will,
  Underworld Breach and Mnemonic Betrayal other than in the natural Breach win, Storm-Kiln Artist, Cabal Ritual
  threshold, Grim Monolith untap.
- Tendo Ice Bridge, Crosis's Catacombs and Undiscovered Paradise are taken as lands that tap for one colourless mana
  (their coloured mana has a limit or a cost that is not modelled).
- Sandstone Needle, Peat Bog, Saprazzan Skerry and the "sacrifice for two" lands (Dwarven Ruins, Ebon Stronghold,
  Svyelunite Temple) enter tapped, as printed. `--tappedLands 0` lets them enter untapped, to measure what that costs
  (1: only the depletion lands tapped, 2: only the sacrifice lands).
- Mishra's Bauble and Urza's Bauble are zero-mana artifacts that are sacrificed for a card at the next draw step,
  unless Mox Opal or Beseech the Mirror wants them.
- `--powderKeeps 1`: Serum Powder does not exile a hand that holds Underworld Breach or Brain Freeze (Griselbrand is
  always kept out of exile). 0 by default.
- A traced game ends with a `state:` line: the mana available, hand, battlefield and library at the moment of the
  attempt, in kind keys. `research/13_win_rate` reads it. After the library comes `,| pool=<mask>:<n> ... gy=<n>`: the
  floating mana by colour mask (1 U, 2 B, 4 R, sums for "either", 0 colourless, 7 any) and the graveyard count of the
  natural Breach win (0 when that is off). A reader that splits the library on commas sees one extra token.
- A natural Breach attempt is logged as `NATURAL BREACH: ...` (with where each piece came from and the graveyard
  count), never as `WIN: `, so readers that look for a Griselbrand position skip it. `optimize stats` counts it in
  `win` and also in `breach`, and with `--resist` gives `resolvesBreach`; it is scored against the opponents with the
  Necropotence table (an enchantment cast with protection the same way). The per-game result word of `optimize` is
  32 bits now (bit 16: natural Breach); `optimize stats --dump file` writes it for every game with its chance to
  resolve. The deck lab's third byte has bit 2 for it, and its trace filter `breach` keeps those games.
- `--remoraDraws N` / `--rhysticDraws N` are what-if settings: a Mystic Remora or Rhystic Study cast on turn 1 draws
  N cards before turn 2. They are 0 by default (the cards do nothing).
- `--necro false` stops counting Necropotence at all; `--oracle false` drops the Oracle combo.
- Deck B: a polymorph counts as a win when it is cast, and finds Griselbrand whenever he is in the library (he is
  the only creature card). A polymorph is not cast while he is in hand (see Mulligans), and once he is exiled or
  drawn with no way back only Necropotence counts. The report gives the share of games where a polymorph was cast and
  he was not there.
- Deck B and Tainted Pact: the dig stops at the first polymorph or Necropotence that can be cast by next turn, even
  when the plan was something faster. If Griselbrand is exiled on the way down the polymorphs are dead; the game
  goes on only if the dig then reaches a Necropotence that can be cast by next turn, otherwise it is lost (no attempt
  is counted, and the share of games is reported). A line that does not need Tainted Pact at all is preferred over
  one that does (it ranks with Demonic Consultation as a risk). This applies to any list that only wins through
  Griselbrand.
- Glimmervoid is sacrificed at end of turn when there is no artifact on the battlefield.
- Simplifications found when the engine was checked against the Comprehensive Rules and left as they are: Rain of
  Filth sacrifices every land at once; Urborg does not turn other lands into Swamps; Urza's Saga only taps for
  colourless in the Rograkh engine (chapter III is played out in the Dack engine); no discard to seven at end of
  turn; life payments are not tracked; Ragavan's dash and Strike It Rich's flashback are not used; Timetwister does
  not shuffle the graveyard back in. In the Dack engine, The Mycosynth Gardens only copies Lion's Eye Diamond.

## Sources and credits

- Card data: [Scryfall](https://scryfall.com) (`data/`, fetched by `tools/scryfall.js`).
- Tournament lists and standings: [EDHTop16](https://edhtop16.com) (`decks/tournament/`, `research/10_opponents/lists/`).
- This is unofficial fan content, not approved or endorsed by Wizards of the Coast. Magic: The Gathering, its card
  names and its card text are property of Wizards of the Coast LLC.

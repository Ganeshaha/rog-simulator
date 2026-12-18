# rogsim-after

A Rust port of the Python analysis scripts that sit after the simulator: what a resolved Griselbrand does, what a
resolved Necropotence is worth, the win-rate combination, and the opponent-pod tables. Separate cargo package, no
dependency on the `rogsim` crate (deps: `serde_json`, `rayon`; the random generator is hand-written).

    cargo build --release --manifest-path after/Cargo.toml --target-dir after/target
    after/target/release/rogsim-after --help

## What was ported

| Python | Rust | Command |
|---|---|---|
| `research/15_review/convert_review.py` (with `conv.py`'s tallies) | `src/rules.rs` (pure rules), `src/convert.rs`, `src/trace.rs` | `convert` |
| `research/14_card_scan/necro_model.py` (as `conv.py` runs it) | `src/necro.rs` | `necro` |
| `research/13_win_rate/winrate.py` | `src/winrate.rs` | `winrate` |
| `research/15_review/rate.py`, `final.py`, `sens.py` | `src/winrate.rs` | `pipeline [--final] [--sens]` |
| `research/10_opponents/pod.py` + `scenarios.py` | `src/pod.rs` | `scenarios` |

Run from the repository root.

    # Griselbrand outcomes of a trace (the file conv.py writes, without "necro"); --with-necro adds the Necropotence tally
    rogsim-after convert trace.txt --samples 5 --out conv.json [--with-necro]
    rogsim-after convert trace.txt --legacy [--all-variants] --out convert.json   # the file convert_review.py itself writes
    rogsim-after necro trace.txt --samples 5 [--keep enabler,mana,counter,piece,tutor,land] --out necro.json
    # win rate of one stats file with one convert file (winrate.py: judgment values; convert.json of 13_win_rate or a conv file)
    rogsim-after winrate stats.json convert.json --judge low|central|high [--necro 0.75 | --necro-model 0.8] --out w.json
    # rate.py's table for one list, from traces (computed here) and/or conv files, and stats files named stats_<pod>_<seed>.json
    rogsim-after pipeline --label A2 --trace t1.txt --trace t2.txt --stats runs/A2/stats_3farm_removal_101.json ... [--final] [--sens]
    rogsim-after pipeline --label A2 --conv runs/A2/convg_*.json --stats runs/A2/stats_*.json --final --sens
    # the pod tables (scn_*.json)
    rogsim-after scenarios --trials 200000 --seed 20261219 --out-dir somewhere/

Rule switches, default = what `run_all.sh` / `conv.py` / `pipe.py` use: `--extra "Burnt Offering;Sacrifice" --strict 1
--no-intent 1 --opal 1 --grasp 1 --loop 0 --standin "Peer into the Abyss=Demonic Consultation;Yawgmoth's Will=Tainted Pact"`.
(`necro` and the necro part of `convert --with-necro` run with `EXTRA` empty and `OPAL` on, as `necro_model.py` does.)
`--samples` (default 5), `--seed`, `--threads` (default 8; 0 = all cores; the output does not depend on it).

Output shapes: `convert` is `conv.py`'s JSON (`trace_games`, `samples`, `attempt_turns`, `positions`, `gris`,
`reanimate`, `necro`), plus extra keys that `rate.py` ignores: `se` (standard error of each share, over positions),
`necro_games`, `necro_samples`, `necro_win_mean`, `necro_win_se`. `convert --legacy` is `convert_review.py`'s file.
`scenarios` writes the same `scn_*.json` structure (the `note` text says Rust port).

## Rules as pure functions (for the simulator later)

`src/rules.rs` has no I/O and no randomness: `Rules::mana`, `Rules::ways`, `Rules::wins`, `Rules::sample_core` (the
body of `sample()` after the draw: given library order, hand and battlefield), `Rules::necro_core`. Cards are `u16`
ids, sets are 256-bit bitsets. Calling them from the simulator instead of through a trace needs:
- one `Rules::new(Config, all_card_names, land_names, fetch_names)` per run (ids follow name order);
- per attempt a `PositionCore` (mana left after the spell, land drop unused, turn, first turn a land was played,
  Vampiric / Imperial Seal / fetch counts and Reanimate for the life total, which battlefield cards are lands / Ancient
  Tomb, Wishclaw out) plus the real hand, the real library order and the battlefield card names. The random
  library rebuild from "kinds" then disappears: the simulator knows the real order, so one call gives the real result;
- `Config` with the switches above (these are test rules; decide which stay);
- `trace.rs` / `convert.rs` / `necro.rs` are only the reading of the trace and the sampling loops.

## Equivalence

Everything is under `after/verify/` and is reproducible. Inputs are drawn from the real positions of a 20,000-game
trace of `research/15_review/recommended.txt` (`run.exe --keepProt 1000 --kinds 1 --trace 20000 --seed 20261217`,
68 s; 13,488 Griselbrand positions, 4,828 Necropotence games), then deleted after the run.

    python after/verify/dump.py after/verify/trace.txt after/verify/dumps 6000      # Python side, 45 s
    after/target/release/rogsim-after verify after/verify/trace.txt after/verify/dumps/*.json
    python after/verify/dump_pod.py after/verify/dumps_pod.json 20000 && rogsim-after verify-pod after/verify/dumps_pod.json

`dump.py` executes the text of the scripts (as `conv.py` does), wraps `mana`, `ways`, `wins` to record their calls, and
runs `sample()` / the necro game body with the random draw replaced by given lists (text surgery on the source, listed
in the file). Ten configurations: the review switches, GRASP 0 / 1 / 2, LOOP, no switches, a looser EXTRA, and four
necro runs (default and three other `KEEP` orders, GRASP 0 without OPAL). Floats are compared exactly (bit for bit).

| Function | Inputs compared | Mismatches |
|---|---|---|
| `mana(pool, land_drop, lands_out, led, start)` (+ `ART_BF`) | 52,000 | 0 |
| `ways(...)` (whole result list, order included) | 50,481 | 0 |
| `wins(...)` | 52,000 | 0 |
| per-sample outcome, `sample()` with fixed library / hand / battlefield | 36,000 | 0 |
| per-sample Necropotence outcome (every counter increment) | 53,108 | 0 |
| trace reading: `position()` fields, whole kind lists | 13,488 | 0 |
| trace reading: Necropotence games (hand, bf, library, loss, Rog) | 4,828 | 0 |
| `pod.py` card flags and priorities | 176 cards | 0 |
| `pod.py` London mulligan with the shuffles given | 20,000 (12,430 with a mulligan) | 0 |

Total 0 mismatches (`verify/verify_result.txt`, `verify/verify_pod_result.txt`). Two bugs found on the way were in the
port, not in Python: serde_json needs `float_roundtrip` to parse the dumped floats exactly (fixed), and the trace
defines no kind for the commander (`ROG`), which Python's `take` silently skips (the port does the same).

### End to end (different random streams)

Same trace, `conv.py` (Python, GRASP=1, pipe.py's STANDIN) against `rogsim-after convert --with-necro`. The standard
error is the cluster standard error of the Rust run over positions (per-position means), used for both sides and
inflated by sqrt 2 for the difference; it is conservative because both runs use the same positions.

| Outcome share | Python, 5 samples | Rust, 5 samples | SE of difference | z |
|---|---|---|---|---|
| Griselbrand wins on the spot, all | 0.81423 | 0.81406 | 0.0027 | 0.06 |
| stuck, all | 0.15059 | 0.15051 | 0.0023 | 0.03 |
| wins on turn 1 / 2 / 3 | 0.7824 / 0.8179 / 0.7964 | 0.7687 / 0.8190 / 0.7919 | 0.0102 / 0.0028 / 0.0142 | 1.34 / -0.42 / 0.31 |
| Necropotence wins | 0.58889 | 0.58724 | 0.0061 | 0.27 |

With 30 samples per position (Python) against 300 (Rust): wins 0.81580 vs 0.81504 (z 0.41), stuck 0.14990 vs 0.15043
(-0.39), Necropotence 0.59291 vs 0.59244 (0.10); the eight Griselbrand shares and the Necropotence share all have |z| < 1.0 (`verify/compare.py`).
Pod tables: all 9 `scn_*.json` files, 6,942 table cells, 200,000 pods each, Rust against the existing files (which
`scenarios.py` reproduces byte for byte): mean z^2 0.965, 20 cells beyond 3 SE (about 19 expected), largest |z| 3.66
(`verify/compare_scn.py`).

The win-rate part is deterministic and was compared on the stored files: `rate.py A2_gamble` and `pipeline` print the
same table (31.28 / 41.41 / 36.85, SE 0.03), `final.py`'s range 20.6 to 40.0 and Necropotence x 0.8 / x 0.6
(29.91 / 28.55), all 16 rows of `sens.py`, and `winrate.py` low / central / high (26.04 / 31.44 / 36.35 %) to all printed digits.

### Where the Python depends on set order or is ambiguous

Python sets of strings iterate in an order that changes with `PYTHONHASHSEED`. Found:
1. `necro_model.py`: `firstland = next((c for c in early if c in LAND_NAMES), None)` picks an arbitrary land to keep
   first when discarding to seven. Rule here: the first land in name order. (It matters only through Ancient Tomb /
   City of Traitors / Crystal Vein in the final land drop.)
2. `necro_model.py`: `min([... tutors in early ...], key=cost)` with ties (cost 1: five top-of-library tutors; cost 2:
   Demonic Tutor, Diabolic Intent) takes the first iterated. Rule here: the first by name.
   Effect of both: three runs of `conv.py` with `PYTHONHASHSEED` 1, 2, 3 on the same trace give Necropotence 0.58889,
   0.58889, 0.58884 (the Griselbrand side is identical). The harness patches Python the same way, which is how the port
   is shown to equal it.
3. Order-independent but set-iterated, checked: `mana()` builds `todo` from a set and takes `next(...)` of the castable
   cards; the result is the closure of a monotone process, so it does not depend on the order (the 52,000 `mana` comparisons ran
   against one hash order and the Rust id order). `min(NET costs)` in `wins` is a value, not a card.

Other places where the Python is wrong or loose (ported as they are unless stated):
- `necro_model.py` sample count: it asks for N samples but the executed head resets N to 1. Fixed here (N is N), as `conv.py` already did.
- A `state:` line that does not match the regex, or a winning spell in no kind list, raises in Python (`position()`); here that game is skipped.
- Sets collapse duplicates: two copies of a card in hand count once, and Demonic Consultation's top-six risk uses the number of distinct names left in the library, not cards.
- `turns` for Ancient Tomb's life loss counts from the first land played of any kind, not from Tomb.
- After a Demonic Tutor / Mystical Tutor in the Necropotence model, Final Fortune is assumed found even when it is not in the remaining library (only possible with an unusual `--keep` that discards the enabler).
- In the Lion's Eye Diamond early-crack branch of `sample()`, `pieces` is not updated (the `pc` of that call is dropped).
- `LANDS` leaves out Sandstone Needle, Dwarven Ruins and Glimmervoid (already noted in the review README).
- The `scenarios.py` mulligan keep rule used is the one whose key starts with `engine:`; `loose` and `engine hunt` are ported and verified but not used by any command.

## Changes after research/16_engine_additions (the port now deliberately differs from the Python)

The equivalence section above holds for the rules as they were; `verify` against the old Python dumps now shows differences on
exactly these points. Tests: `cargo test --release --manifest-path after/Cargo.toml --target-dir after/target` (`tests/fixes.rs`).

| Fix | Where |
|---|---|
| Imperial Seal costs 2 life (Python: 1) | `rules.rs` `sample_core`, `necro.rs` `life_loss` |
| Personal Tutor cannot find Borne Upon a Wind / Final Fortune (instants, `data/cards.json`) | `necro.rs` |
| Rain of Filth adds one black per land, not per permanent | `necro.rs` (`lands_out`) |
| Final Fortune is paid for ({R}{R} plus the tutor), on the first turn, from lands/permanents plus the fewest rituals that do; rituals spent are gone in the extra turn, rituals in hand are not (every payable set is tried, the best extra turn counts). Sol Ring untaps; Mana Vault and Grim Monolith do not, so like a ritual their mana is had in one of the two turns | `necro.rs` `fortune_turn` |
| Winning-spell costs from the cards (Reanimate 1, Animate Dead / Dance / Exhume / Goryo's / Shallow Grave 2, Necromancy / Buried Alive 3, Polymorph 4, Divergent Transformations 7, ...); default 4 only for unknown spells | `trace.rs` `SPELL_COST` (a test checks it against `cards.json`) |
| A resolved natural Breach is worth `after` (a win on the spot), not a Griselbrand position (`resolvesBreach` of the stats file) | `winrate.rs` `parts` |
| Mox Opal metalcraft counts a Wishclaw Talisman cast this turn (in play it already counted through `ARTS`) | `rules.rs` `mana` |
| Wishclaw Talisman: **unchanged**. {1}{B} to cast plus {1} to activate is 3; 1 when in play (a test pins this) | |

Not changed, known: Beseech the Mirror's bargain fodder is not checked after Griselbrand.

## Changes after research/17_audit_fixes (the card audit of research/16_engine_additions)

Tests: `tests/audit17.rs` (each test uses only functions the model had before and was run against the code of before, where
it failed) and `tests/audit17_api.rs` (tests of new functions). Four tests of `tests/fixes.rs` were rebuilt so that the
exiled Diamond discard below does not decide them.

| Fix | Where |
|---|---|
| The Necropotence model counts the life paid to lands, as the Griselbrand model does: Ancient Tomb 2 a turn since the first land, a shock land 2, a pain land (Mana Confluence, City of Brass, Tarnished Citadel, Starting Town, the painlands) its damage on half the turns | `necro.rs` `necro` (per sample: which card of a kind is in play), `rules.rs` `land_life` |
| Necropotence exiles discarded cards: Lion's Eye Diamond's discard exiles the hand, so Breach, Brain Freeze and a finisher still in hand (3) are paid before the Diamond's mana | `rules.rs` `wins_x` (`exile`) |
| Final Fortune: Lotus Petal and Rain of Filth spent on the first turn are gone in the extra turn (Rain sacrifices the fewest lands that pay; they are gone too); Culling the Weak spent sacrificed the creature | `necro.rs` `fortune_turn` |
| Final Fortune: a Pact of Negation held as backup (trace line `backup in hand:`) was cast with chance `PACT_CAST` = 0.5 (an assumption, the opponents' model's own guess) and then asks {3}{U}{U} in the extra turn's upkeep; in the Final Fortune line Pact of Negation is no free counterspell for `KEY_CTR` | `necro.rs` `fortune_turn`, `necro_core_x` |
| One creature to sacrifice: Culling the Weak, Burnt Offering / Sacrifice and Diabolic Intent each need one. Griselbrand after a polymorph is one, Rograkh too after a Reanimate; in the Necropotence model Rograkh if he is in play (without him Diabolic Intent is no tutor for the enabler, Culling and Burnt Offering make nothing) | `rules.rs` `mana_b`, `wins_x` (`bodies`), `sample_core`, `necro.rs` |
| Lotus Petal alone is no Breach loop (one mana a cycle against Brain Freeze's two): without Lion's Eye Diamond or a ritual the finisher's 5 mana (Mnemonic Betrayal or Praetor's Grasp, then Thassa's Oracle) are charged; before, Petal made the loop free and no loop at all cost 2 | `rules.rs` `wins_x` (`FINISHER`) |
| Imperial Seal costs 2 life, Scheming Symmetry none. The engine logs both as Imperial Seal (kind SEAL); the cards cast are taken at random among the kind's cards not drawn into the sample | `trace.rs` `imperial_seals`, `convert.rs`, `necro.rs` |
| Steam Vents is a shock land, Shivan Reef a pain land | `rules.rs` `SHOCK`, `PAIN` |
| Sandstone Needle, Dwarven Ruins (and the other land kinds the Python list missed: Saprazzan Skerry, Svyelunite Temple, Glimmervoid, Spire of Industry, Talon Gates of Madara, Boseiju, Mistrise Village, Holdout Settlement, Mishra's Workshop and the `LAND_` / `LANDT_` / `ISLT_` / `FLAND_` kinds) are lands; Peat Bog, Ebon Stronghold, Sandstone Needle and Dwarven Ruins enter tapped (no mana the turn they are played) | `trace.rs` `is_land_kind`, `rules.rs` `ENTERS_TAPPED` |
| Next-turn mana in the Necropotence model: Peat Bog, Ebon Stronghold, Crystal Vein, Sandstone Needle, Dwarven Ruins 2; Phyrexian Tower 2 with Rograkh to sacrifice | `rules.rs` `PERM`, `necro.rs` |

`scenarios` now also writes a table per kind of attempt (`cls_*` keys, in `pods` and `pods_unc`), read by `optimize --resist`
when present (`--attemptClasses false` uses the two tables of before). What stops each kind (`pod.rs` `class_rule`, a test
checks the counterspell column against the card types in `data/cards.json`):

| Class | Counterspells | One-mana counters that can target it | Red Blast | Removal on Rograkh | Notes |
|---|---|---|---|---|---|
| `necro` (Necropotence) | yes | Swan Song, Offer, Spell Pierce | no | no | as before |
| `cls_poly_blue` (Polymorph, Chaos Mutation) | yes | all five | yes | yes | |
| `cls_poly_red` (Transmogrify) | yes | all five | no | yes | |
| `cls_divergent` | yes | all five | no | yes | no Misdirection (two targets) |
| `cls_scramble` (Reality Scramble) | yes | all five | no | yes | Commandeer / Misdirection always |
| `cls_lukka` | yes | Offer, Spell Pierce | no | yes | a planeswalker spell: not Swan Song, Flusterstorm, Miscast |
| `cls_reanimate` | yes | all five | no | no | Mental Misstep counters it (mana value 1) |
| `cls_beseech` (casting a polymorph) | yes | all five | no | yes | |
| `cls_beseech_necro` | yes | all five | no | no | a sorcery: Flusterstorm and Miscast hit it |
| `cls_staff_cast` (Proteus Staff cast this turn) | yes | Offer, Spell Pierce | no | yes | an artifact spell, then the ability |
| `cls_staff_bf` (Proteus Staff already in play) | no | none | no | yes | the ability cannot be countered (`pods_unc`) |

Loud parsing: a `--- game` line that is not an attempt line, an attempt (a `WIN:` or `CAST NECRO` game) without a readable `state:` line,
or a winning spell in no kind list is counted; the counts and the first five examples go to stderr, and above 0.5 % of the attempts
the command exits with an error (`convert`, `necro`, `pipeline --trace`). Unknown options, a missing value or the wrong number of
arguments are errors (`--sample` no longer runs with the default). `pipeline` needs the stats files of all three pods (no other pod
stands in) and rejects the same pod and seed twice.

`rate` (research/16_engine_additions/rate.py in Rust, per-game dump files, natural Breach term, paired standard errors):

    rogsim-after rate quick_fixed rec_sb B1 [--necro-factor 0.65] [--runs-dir research/16_engine_additions/runs]
    rogsim-after rate quick_fixed --diff A B [C D ...]      rogsim-after rate quick_fixed --dd A B C D

On the 13 lists of `runs/quick/` it prints the same text as rate.py (checked for the table, `--diff`, `--dd`, at Necropotence x 1
and x 0.65; only the line ends differ, Python on Windows writes CRLF). `pipe.py` now calls it.

## Timings (same input, same machine)

| | Python | Rust, 1 thread | Rust, 8 threads |
|---|---|---|---|
| trace of 20,000 games, `conv.py` / `convert --with-necro`, 5 samples (67,440 + 24,140 samples) | 11.3 s | 0.90 s | 0.44 s |
| the same, 30 samples | 59.9 s | 2.86 s | 0.84 s |
| `scenarios.py` / `scenarios`, 200,000 pods x 5 pod types | 161.8 s | 2.98 s | 0.52 s |

Rust times are wall clock including reading the 25 MB trace twice (once per rule set). The Python was run beside a
Rust run, so it is if anything a little slow. Results of the Rust side do not depend on the thread count (byte-identical files).

## Not ported / known differences

- `research/10_opponents/resist.py`, `analyze.py` and the unused helpers of `pod.py` (`counters`); `research/15_review/pipe.py`
  (it runs `optimize.exe` and `run.exe`; `pipeline` takes their output files), `bounds.py`, `calib.py`, `mklist.py`.
- Random streams differ from Python's (as required), so single runs differ by sampling noise; every rule is exact.
- The scenarios tables are generated in chunks of 1,000 pods with their own streams: independent of the thread count, but a different stream from Python.
- `winrate` reads `convert.json` of `13_win_rate` (the `outcomes` shape) or a `conv.py` file; the 13-style
  `winrate.json` / `winrate.txt` batch over five pods is not reproduced (one stats file per call).
- Verified only for traces of the format in `research/13_win_rate/positions.txt` (`--kinds 1` output); the trace
  reader is hand-written and replaces the Python regexes.

# research/26_verify_mull: progress

Times are the machine clock (`date`).

- 08:49 start; read CONTEXT (all), research/25 README / results / progress, the new code (src/sim/ww.rs, game.rs mulligan,
  optimize weights / mull, after/src/rate.rs, pod.rs necro_cycle race).
- 08:53 code read. Finding: the mulligan's planner reads `Ctx::opp_cre_turn` (the game's own drawn turn of the first
  opposing creature, Divergent Transformations' second target), a fact about the opponents' future. Switch
  `--mullDivBlind true` values a Divergent hand by the expectation over that turn's odds instead (default off: unchanged).
- 08:53 race discount: `rogsim-after rate --race-before DIR` (after/src/rate.rs `before_from_race`, `worth_b`), and a
  "before" row in the engine's V table (src/sim/ww.rs; `optimize weights` copies it from `rate --values`). Both build.
- 08:54 race discount scored on research/25's runs (policy unchanged): NF_ww - NF +3.33 -> +2.96, P7a_ww - P7a +4.03 -> +3.60,
  P7a_ww - NF_ww +0.41 -> +0.34. Tables generated: `ww_rb_3farm_removal.json`, `ww_rb_P7a_3farm_removal.json` (the
  research/25 generator reproduces its own table exactly, apart from the new "before" field).
- 08:55 all.sh started (10 full runs, ~2.3 min each): N4a_ww, ND_held_ww, P8d_ww, NF_wwd, P7a_wwd (Divergent blind), and the
  five lists with the race-discounted V table (`*_wwr`).
- ~09:00 tests: root `tests/test_verify26.rs` (2), after/ `tests/verify26.rs` (2) pass.
- ~09:02 `optimize guide` (what the rule keeps, by kind of hand, with examples): `guide_NF.txt`.
- 09:05 `optimize calib` (first seven always kept and played; V against the game's worth by the same table): `calib_NF.txt`.
  V is not double counting: it is below the realized worth overall (0.188 vs 0.259), most of all for hands with no sure line
  (V = late 0.08, realized 0.196) and bare hands (+0.03 turn 2, +0.07 turn 3); protected hands are within -0.08..+0.05.
- 09:10 calib for kept 6 / 5 / 4 / 3 (`--keepN`): a four-card hand with no sure line is worth 0.127, a three-card keep 0.124;
  the deep mulligans of the rule lose almost nothing. What-if switch `--mullNoLine` added (built, not yet run).
- 09:21 all.sh done. Divergent blind: NF -0.00 +/- 0.02, P7a +0.03 +/- 0.01 (the leak is real but worth nothing).
  New rule, main pod central: P7a 33.00, P8d 32.75, NF 32.59, N4a 32.39, ND_held 32.23. Re-tuned with the race (`_wwr`): no
  gain (-0.02 to -0.07 against `_ww` scored with the race). `rerank.txt`.
- 09:22 screen.sh started (quick: bases V26_P7a, V26_NF and 20 swaps). `guide_P7a.txt` written.
- 09:30 first five P7a swaps (Spell Pierce for Steam Vents / Ebon Stronghold / Luxury Suite / Staff / Diabolic Intent): -0.01
  to -0.19.
- 09:38 screen done (`screen.txt`): every protection-for-speed swap is -0.01 to -0.30 in both lists (Spell Pierce / Swan Song /
  Flusterstorm for a land, Staff or Diabolic Intent; Commandeer; Force of Negation; Vexing Bauble; Staff in NF), except
  Disrupting Shoal for Steam Vents +0.39 +/- 0.04, the known artefact (the engine plays Shoal as a Force of Will; research/18,
  research/21).
- 09:41 rebuilt target/release with every switch; the default run is unchanged (NF stats dump, seed 101, byte for byte equal
  to research/25's NF_ww). P7a calib by size: no-line 0.198 / 0.166 / 0.140 / 0.123 / 0.104 (7 to 3 cards).
- 09:42 more.sh: full Shoal confirmation, then the --mullNoLine what-if (NF_wwn, P7a_wwn).
- 09:44 `decks/custom/poly_rog_final_v2.txt` written (P7a, real names: Demonic Consultation for the stand-in Peer into the Abyss).
- 09:50 cargo test --release: root 53 pass (`cargo_test_root.txt`), after/ 43 pass (`cargo_test_after.txt`).
- 09:47 Shoal full: +0.37 +/- 0.02 (main), the known artefact; not adopted.
- 09:52 --mullNoLine what-if: NF -0.00 +/- 0.02, P7a +0.02 +/- 0.01; no hand goes to three any more. Guide: keep any four.
- ~09:58 CONTEXT.md section 14 added; README complete; tests pass (root 53, after/ 43). Done.

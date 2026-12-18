# research/25_win_weights: progress

Times are the machine clock (`date`) where it was read, else approximate (~).

- ~08:10 start; read CONTEXT, research/21, research/23, the engine (game.rs mulligan, plan.rs find_best / plan_value, optimize.rs
  resist tables, after/src/rate.rs).
- 08:21 `rogsim-after rate ... --values FILE`: after-attempt values per pod (NF: G_t 0.852 / 0.882 / 0.888, Necropotence cycle
  central 0.405 / 0.437 / 0.377). The same call reproduces NF 29.27.
- ~08:23 owner's change of scope (via the coordinator): in-game line choice stays "fastest line"; V is used only for keeps and
  mulligans. Nothing in plan.rs was changed.
- ~08:25 engine: `src/sim/ww.rs` (V table), `optimize weights` (generator), `optimize mull` (thresholds), mulligans by V behind
  `--winWeights`. `--winWeights false` reproduces NF's stats dump byte for byte (seed 101, 100k games).
- ~08:27 V table `ww_3farm_removal.json` (and `ww_P7a_3farm_removal.json`) generated; NF thresholds M = 0.327 / 0.303 / 0.273 /
  0.224 / 0.161 / 0.102 (8,000 hands a level, 2 s).
- ~08:28 four full runs (`all.sh`: NF_ww, P7a_ww, NF_ww1, P7a_ww1), paired with research/21's NF and P7a.
- ~08:31 NF_ww: 32.59 against 29.27 (+3.33 +/- 0.04). P7a_ww 33.00 against 28.98 (+4.03). Bottoming by V alone (ww1) +0.13.
- 08:36 tests: one assertion of mine was wrong (an uncounterable attempt is not always better than Force of Will in the removal
  pod: Force also counters the removal); fixed.
- ~08:40 the new mulligans made the default of run / optimize / lab (`--winWeights false` for the old ones). test_lab updated to
  compare against the same default; the V note moved into the "keep" log line (the lab expects it first).
- 08:46 root 51 tests pass, after/ 41 pass. Default run reproduces NF_ww's dump byte for byte.

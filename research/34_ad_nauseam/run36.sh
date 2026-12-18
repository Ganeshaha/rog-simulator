#!/bin/bash
# research/34 follow-up: --led-loop (shared win check) on vs off, rough size, same games. Off = rough.sh as is (the old
# after binary, byte-identical with the switch off); on = reconv.sh with --led-loop on the same traces.
cd "$(dirname "$0")/../.."
export OPT=target_t0/release/optimize.exe RUN=target_t0/release/run.exe THREADS=6 TTHREADS=3
E="--tutorProt true --caverns0 true"
W=research/25_win_weights/ww_P7a_3farm_removal.json
one() { research/rough/rough.sh $1 $2 $E && CHECK=1 research/34_ad_nauseam/reconv.sh $1 ${1}_led --led-loop; }
( one L36_TPa research/28_field/lists/TPa.txt; one L36_P7a research/21_exploration/runs/full/P7a_ww/list.txt ) > research/34_ad_nauseam/run36_a.log 2>&1 &
( one L36_CPb research/28_field/lists/CPb.txt
  RUNS=research/rough/runs STATS_GAMES=20000 TRACE_N=2 research/28_field/quick.sh L36_NF research/21_exploration/lists/NF.txt research/25_win_weights/ww_3farm_removal.json $E \
    && CHECK=1 research/34_ad_nauseam/reconv.sh L36_NF L36_NF_led --led-loop ) > research/34_ad_nauseam/run36_b.log 2>&1 &
wait; echo done

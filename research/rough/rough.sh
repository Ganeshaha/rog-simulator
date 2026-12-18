#!/bin/bash
# Rough screen of one list (2026-12-18, owner's request: fast first looks, full runs only for what looks promising).
# Same as research/28_field/quick.sh but 20,000 stats games (instead of 100,000) and 2 trace seeds (instead of 5); results in
# research/rough/runs/quick/<label>, never mixed with quick or full runs. Same seeds as quick (paired with each other).
# usage: rough.sh <label> <list> [extra engine options]   (win weights: research/25_win_weights/ww_P7a_3farm_removal.json)
#        rough.sh --rate <labels...>                       (table)      rough.sh --diff <base> <x> [<base> <y> ...]
cd "$(dirname "$0")/../.."
A=${AFTER:-after/target/release/rogsim-after.exe}
C=research/21_exploration/cycle,research/28_field/cycle
if [ "$1" = "--rate" ]; then shift; $A rate quick "$@" --runs-dir research/rough/runs --necro-cycle $C 2>&1 | grep -v "^convert"; exit; fi
if [ "$1" = "--diff" ]; then shift; $A rate quick --diff "$@" --runs-dir research/rough/runs --necro-cycle $C 2>&1 | grep -v "^convert"; exit; fi
label=$1; list=$2; shift 2
RUNS=research/rough/runs STATS_GAMES=${STATS_GAMES:-20000} TRACE_N=${TRACE_N:-2} THREADS=${THREADS:-8} \
  research/28_field/quick.sh $label $list research/25_win_weights/ww_P7a_3farm_removal.json "$@"

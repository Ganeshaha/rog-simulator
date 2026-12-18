#!/bin/bash
# Glue: research/30 rough screens, second stream (see rough30.sh): Ad Nauseam in the two v3 lists.
cd "$(dirname "$0")/../.."
D=research/30_engine_fixes; W=research/25_win_weights
WP=$W/ww_P7a_3farm_removal.json; WN=$W/ww_3farm_removal.json
export RUNS=$D/runs_rough STATS_GAMES=20000 TRACE_N=2 THREADS=8 TTHREADS=4
OPTB=${OPT:-target/release/optimize.exe}
E30="--tutorProt true --splitKinds true --wordExtra true"
r(){ local label=$1 list=$2 ww=$3; shift 3
  local e=$E30; [ "$ENGINE30" = "0" ] && e=""
  echo "=== $label $(date)"
  M=$($OPTB mull --deck $list --keepProt 1000 --powderLondon true --winWeights $ww --mullHands 8000 --threads 8 $e "$@" 2>/dev/null)
  python $D/pipe30.py quick $label $list --winWeights $ww --mullValues $M "$@" > $D/logs/r_$label.out 2>&1
  grep "^$label " $D/logs/r_$label.out; }
# rough30b: the Ad Nauseam versions of the two v3 lists (the re-rank moved Poly-Reanimator + Ad Nauseam up), second stream
for x in i j; do r R_TPa_$x $D/lists/TPa_$x.txt $WP; done
r R_CPb_f $D/lists/CPb_f.txt $WP
r R_P8d research/21_exploration/runs/full/P8d_ww/list.txt $WP
r R_P7a research/21_exploration/runs/full/P7a_ww/list.txt $WP
echo "rough30b done $(date)"

#!/bin/bash
# Glue: research/30 rough, third stream: where the Ad Nauseam list's gain comes from (steps A0-A2 for Poly-Reanimator and + Ad Nauseam). Waits for rough30b.sh.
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
until grep -q "rough30b done" $D/rough30b.log 2>/dev/null; do sleep 30; done
for L in "P7a research/21_exploration/runs/full/P7a_ww/list.txt" "P8d research/21_exploration/runs/full/P8d_ww/list.txt"; do
  set -- $L
  ENGINE30=0 TYPED=0 CONV30=0 PODS=research/20_adversarial/pods_otacost FIELD_PODS=research/28_field/pods r R_A0_$1 $2 $WP
  TYPED=0 CONV30=0 PODS=research/20_adversarial/pods_otacost FIELD_PODS=research/28_field/pods r R_A1_$1 $2 $WP
  CONV30=0 r R_A2_$1 $2 $WP
done
echo "rough30c done $(date)"

#!/bin/bash
# Glue: research/30 swap screens and the step-by-step effect of the fixes at rough size (20,000 stats games, 2 trace seeds),
# paired with bases re-run at the same size; results in research/30_engine_fixes/runs_rough. Runs next to full30.sh with 8
# threads (two other jobs share the CPU). Replaces screen30.sh / ablate30.sh (stopped before they started).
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
r R_TPa research/28_field/lists/TPa.txt $WP
r R_CPb research/28_field/lists/CPb.txt $WP
r R_NF research/21_exploration/lists/NF.txt $WN
for x in a b c d e f g h; do r R_TPa_$x $D/lists/TPa_$x.txt $WP; done
for x in a b c d e; do r R_CPb_$x $D/lists/CPb_$x.txt $WP; done
for x in a b c d e f; do r R_NF_$x $D/lists/NF_$x.txt $WN; done
r R_TPa_notp research/28_field/lists/TPa.txt $WP --tutorProt false
SYMGIFT=1 r R_TPa_g1 research/28_field/lists/TPa.txt $WP
OLD="PODS=research/20_adversarial/pods_otacost FIELD_PODS=research/28_field/pods"
for L in "TPa research/28_field/lists/TPa.txt $WP" "NF research/21_exploration/lists/NF.txt $WN"; do
  set -- $L
  ENGINE30=0 TYPED=0 CONV30=0 PODS=research/20_adversarial/pods_otacost FIELD_PODS=research/28_field/pods r R_A0_$1 $2 $3
  TYPED=0 CONV30=0 PODS=research/20_adversarial/pods_otacost FIELD_PODS=research/28_field/pods r R_A1_$1 $2 $3
  CONV30=0 r R_A2_$1 $2 $3
done
echo "rough30 done $(date)"

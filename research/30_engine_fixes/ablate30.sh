#!/bin/bash
# Glue: research/30 step-by-step effect of the fixes (quick, paired with Q_TPa / Q_NF of screen30.sh): A0 nothing (research/28's
# pipeline), A1 + engine (tutors for protection, split kinds), A2 + typed opponents' model, (A3 = Q_*: + Griselbrand capped by
# Bowmasters, Ad Nauseam's own class, Necropotence routes to Griselbrand). Waits for screen30.sh.
cd "$(dirname "$0")/../.."
D=research/30_engine_fixes; W=research/25_win_weights
WP=$W/ww_P7a_3farm_removal.json; WN=$W/ww_3farm_removal.json
until grep -q "screen30 done" $D/screen30.log 2>/dev/null; do sleep 60; done
OLD="PODS=research/20_adversarial/pods_otacost FIELD_PODS=research/28_field/pods"
q(){ echo "=== $1 $(date)"; $D/run30.sh quick "$@" > $D/logs/q_$1.out 2>&1; tail -2 $D/logs/q_$1.out | head -1; }
for L in "TPa research/28_field/lists/TPa.txt $WP" "NF research/21_exploration/lists/NF.txt $WN"; do
  set -- $L
  env ENGINE30=0 TYPED=0 CONV30=0 $OLD bash -c "$(declare -f q); D=$D; q A0_$1 $2 $3"
  env TYPED=0 CONV30=0 $OLD bash -c "$(declare -f q); D=$D; q A1_$1 $2 $3"
  env CONV30=0 bash -c "$(declare -f q); D=$D; q A2_$1 $2 $3"
done
echo "ablate30 done $(date)"

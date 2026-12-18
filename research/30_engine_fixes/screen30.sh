#!/bin/bash
# Glue: research/30 swap screens (quick, paired: same seeds as the quick base) on Poly-Reanimator + Tainted Pact, + Flare,
# and the Hybrid; plus two sensitivities on the Tainted Pact list. Waits for full30.sh to finish first.
cd "$(dirname "$0")/../.."
D=research/30_engine_fixes; W=research/25_win_weights
WP=$W/ww_P7a_3farm_removal.json; WN=$W/ww_3farm_removal.json
until grep -q "full30 done" $D/full30.log 2>/dev/null; do sleep 60; done
q(){ echo "=== $1 $(date)"; $D/run30.sh quick "$@" > $D/logs/q_$1.out 2>&1; tail -2 $D/logs/q_$1.out | head -1; }
q Q_TPa research/28_field/lists/TPa.txt $WP
q Q_CPb research/28_field/lists/CPb.txt $WP
q Q_NF research/21_exploration/lists/NF.txt $WN
for x in a b c d e f g h; do q Q_TPa_$x $D/lists/TPa_$x.txt $WP; done
for x in a b c d e; do q Q_CPb_$x $D/lists/CPb_$x.txt $WP; done
for x in a b c d e f; do q Q_NF_$x $D/lists/NF_$x.txt $WN; done
q Q_TPa_notp research/28_field/lists/TPa.txt $WP --tutorProt false
SYMGIFT=1 q Q_TPa_g1 research/28_field/lists/TPa.txt $WP
echo "screen30 done $(date)"

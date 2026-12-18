#!/bin/bash
# Glue: research/30 full re-rank runs (every CONTEXT section 6 list plus the two v3 lists), new engine + typed model.
# Lists come from the research/21 and research/28 run folders (sim lists, held cards already replaced by stand-ins).
cd "$(dirname "$0")/../.."
D=research/30_engine_fixes; R=research/21_exploration/runs/full; W=research/25_win_weights
WP=$W/ww_P7a_3farm_removal.json; WN=$W/ww_3farm_removal.json
run(){ echo "=== $1 $(date)"; $D/run30.sh full $1 $2 $3 > $D/logs/$1.out 2>&1; tail -3 $D/logs/$1.out; }
run TPa   research/28_field/lists/TPa.txt $WP
run P7a   $R/P7a_ww/list.txt $WP
run CPb   research/28_field/lists/CPb.txt $WP
run NF    $R/NF_ww/list.txt $WN
run P8d   $R/P8d_ww/list.txt $WP
run NDh   $R/ND_held_ww/list.txt $WN
run N4a   $R/N4a_ww/list.txt $WN
run N3    $R/N3/list.txt $WN
run N0    $R/N0_ww/list.txt $WN
run P0    $R/P0_ww/list.txt $WP
run P4a   $R/P4a/list.txt $WP
run P2    $R/P2/list.txt $WP
echo "full30 done $(date)"

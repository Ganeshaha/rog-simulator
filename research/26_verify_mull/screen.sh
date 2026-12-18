#!/bin/bash
# Glue: the quick swap screen (bases and swaps), research/25's V tables (NF's for the Necropotence side, P7a's for the other)
cd "$(dirname "$0")/../.."
D=research/26_verify_mull; W=research/25_win_weights
$D/quick.sh V26_P7a research/21_exploration/lists/P7a.txt $W/ww_P7a_3farm_removal.json
$D/quick.sh V26_NF research/21_exploration/lists/NF.txt $W/ww_3farm_removal.json
for f in $D/lists/QP*.txt; do l=$(basename $f .txt); $D/quick.sh V26_$l $f $W/ww_P7a_3farm_removal.json; done
for f in $D/lists/QN*.txt; do l=$(basename $f .txt); $D/quick.sh V26_$l $f $W/ww_3farm_removal.json; done
date; echo screen done

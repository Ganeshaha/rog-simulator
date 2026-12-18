#!/bin/bash
# Glue: the quick Flare of Duplication screen (Flare for the weakest slots of research/26's screen), research/25's V tables
# (P7a's for the Poly-Reanimator, NF's for the Hybrid). Bases: research/26's quick V26_P7a / V26_NF (paired, same seeds; the
# Flare model leaves lists without Flare byte for byte the same).
cd "$(dirname "$0")/../.."
D=research/28_field; W=research/25_win_weights
for f in $D/lists/FP*.txt; do l=$(basename $f .txt); $D/quick.sh V28_$l $f $W/ww_P7a_3farm_removal.json; done
for f in $D/lists/FN*.txt; do l=$(basename $f .txt); $D/quick.sh V28_$l $f $W/ww_3farm_removal.json; done
date; echo flare screen done

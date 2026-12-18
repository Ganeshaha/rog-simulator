#!/bin/bash
# Glue: field pods for the quick bases (research/26's V26_P7a, V26_NF) and the Flare runs made before the field pods were
# wired in (pipe.py keeps what exists and adds the field rescores), then the Tainted Pact screen.
cd "$(dirname "$0")/../.."
D=research/28_field; L=research/21_exploration/lists; W=research/25_win_weights
$D/quick.sh V26_P7a $L/P7a.txt $W/ww_P7a_3farm_removal.json
$D/quick.sh V26_NF $L/NF.txt $W/ww_3farm_removal.json
for x in a b c d e; do $D/quick.sh V28_FP$x $D/lists/FP$x.txt $W/ww_P7a_3farm_removal.json; done
date; echo field quick done
bash $D/pact_screen.sh

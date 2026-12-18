#!/bin/bash
# Glue: Tainted Pact as the real card (cast before Griselbrand when the engine's line wants it) in the Poly-Reanimator, for the
# weakest slots of research/26's screen; P7a's V table. Base: research/26's quick V26_P7a (paired).
cd "$(dirname "$0")/../.."
D=research/28_field; W=research/25_win_weights
for f in $D/lists/TP*.txt; do l=$(basename $f .txt); $D/quick.sh V28_$l $f $W/ww_P7a_3farm_removal.json; done
date; echo pact screen done

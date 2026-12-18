#!/bin/bash
# Glue: add the field pods (rescored from the same games) to research/25's full runs of the Poly-Reanimator (P7a_ww)
# and the Hybrid (NF_ww). Existing results are kept (pipe.py skips them); mullValues are simulated again (deterministic).
cd "$(dirname "$0")/../.."
D=research/28_field; L=research/21_exploration/lists; W=research/25_win_weights
$D/run.sh P7a_ww $L/P7a.txt $W/ww_P7a_3farm_removal.json > $D/P7a_ww.out 2>&1; date
$D/run.sh NF_ww $L/NF.txt $W/ww_3farm_removal.json > $D/NF_ww.out 2>&1; date
echo field main done

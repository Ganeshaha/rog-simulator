#!/bin/bash
# Glue: full confirmation of the one quick swap over +0.15 (Disrupting Shoal, known to be overvalued) and the --mullNoLine what-if
cd "$(dirname "$0")/../.."
D=research/26_verify_mull; W=research/25_win_weights; L=research/21_exploration/lists
date
$D/run.sh P7a_shoal_ww $D/lists/QPj.txt $W/ww_P7a_3farm_removal.json > $D/P7a_shoal_ww.out 2>&1; date
$D/run.sh NF_wwn $L/NF.txt $W/ww_3farm_removal.json --mullNoLine 0.196,0.166,0.143,0.127,0.109 > $D/NF_wwn.out 2>&1; date
$D/run.sh P7a_wwn $L/P7a.txt $W/ww_P7a_3farm_removal.json --mullNoLine 0.198,0.166,0.140,0.123,0.104 > $D/P7a_wwn.out 2>&1; date
echo more done

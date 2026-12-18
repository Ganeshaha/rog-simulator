#!/bin/bash
cd "$(dirname "$0")/../.."
D=research/25_win_weights
L=research/21_exploration/lists
$D/run.sh NF_ww $L/NF.txt $D/ww_3farm_removal.json > $D/NF_ww.out 2>&1
$D/run.sh P7a_ww $L/P7a.txt $D/ww_P7a_3farm_removal.json > $D/P7a_ww.out 2>&1
$D/run.sh NF_ww1 $L/NF.txt $D/ww_3farm_removal.json --wwMull 1 > $D/NF_ww1.out 2>&1
$D/run.sh P7a_ww1 $L/P7a.txt $D/ww_P7a_3farm_removal.json --wwMull 1 > $D/P7a_ww1.out 2>&1
echo all done

#!/bin/bash
# Glue: the re-rank runs (research/25's mulligans for the lists it did not run; the race-discounted V table; Divergent blind)
cd "$(dirname "$0")/../.."
D=research/26_verify_mull
L=research/21_exploration/lists
W=research/25_win_weights
date
$D/run.sh N4a_ww $L/N4a.txt $W/ww_3farm_removal.json > $D/N4a_ww.out 2>&1; date
$D/run.sh ND_held_ww research/23_consult_pact/ND_held.txt $W/ww_3farm_removal.json > $D/ND_held_ww.out 2>&1; date
$D/run.sh P8d_ww $L/P8d.txt $W/ww_P7a_3farm_removal.json > $D/P8d_ww.out 2>&1; date
$D/run.sh NF_wwd $L/NF.txt $W/ww_3farm_removal.json --mullDivBlind true > $D/NF_wwd.out 2>&1; date
$D/run.sh P7a_wwd $L/P7a.txt $W/ww_P7a_3farm_removal.json --mullDivBlind true > $D/P7a_wwd.out 2>&1; date
$D/run.sh NF_wwr $L/NF.txt $D/ww_rb_3farm_removal.json > $D/NF_wwr.out 2>&1; date
$D/run.sh P7a_wwr $L/P7a.txt $D/ww_rb_P7a_3farm_removal.json > $D/P7a_wwr.out 2>&1; date
$D/run.sh N4a_wwr $L/N4a.txt $D/ww_rb_3farm_removal.json > $D/N4a_wwr.out 2>&1; date
$D/run.sh ND_held_wwr research/23_consult_pact/ND_held.txt $D/ww_rb_3farm_removal.json > $D/ND_held_wwr.out 2>&1; date
$D/run.sh P8d_wwr $L/P8d.txt $D/ww_rb_P7a_3farm_removal.json > $D/P8d_wwr.out 2>&1; date
echo all done

#!/bin/bash
# Glue: full runs for research/28. Field pods added to research/26's P8d_ww and ND_held_ww; Pure Poly (P0) and Poly + Necro
# (N0) under the mulligans by V (P7a's / NF's V table); the best Flare and Tainted Pact swaps of the quick screens.
cd "$(dirname "$0")/../.."
D=research/28_field; L=research/21_exploration/lists; W=research/25_win_weights
WP=$W/ww_P7a_3farm_removal.json; WN=$W/ww_3farm_removal.json
$D/run.sh P8d_ww $L/P8d.txt $WP > $D/P8d_ww.out 2>&1; date
$D/run.sh ND_held_ww research/23_consult_pact/ND_held.txt $WN > $D/ND_held_ww.out 2>&1; date
$D/run.sh P0_ww $D/lists/P0.txt $WP > $D/P0_ww.out 2>&1; date
$D/run.sh N0_ww $D/lists/N0.txt $WN > $D/N0_ww.out 2>&1; date
for l in FPa FPd TPa TPc; do $D/run.sh F28_$l $D/lists/$l.txt $WP > $D/F28_$l.out 2>&1; date; done
$D/run.sh F28_FNe $D/lists/FNe.txt $WN > $D/F28_FNe.out 2>&1; date
echo full done

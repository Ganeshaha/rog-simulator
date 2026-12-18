#!/bin/bash
# research/35: Gemstone Caverns put in play before the game (not the starting player) pays for Vampiric / Mystical Tutor on an
# opponent's turn before ours, and has untapped by our turn 1 (engine --caverns0 true). Rough screens, paired, engine in target_t0.
cd "$(dirname "$0")/../.."
export OPT=target_t0/release/optimize.exe RUN=target_t0/release/run.exe
R=research/rough/rough.sh; L=research/28_field/lists
$R R35_base $L/TPa.txt --tutorProt true > research/35_caverns_turn0/base.log 2>&1 &
$R R35_c0 $L/TPa.txt --tutorProt true --caverns0 true > research/35_caverns_turn0/c0.log 2>&1 &
wait
{ $R --rate R_TPa R35_base R35_c0 | tail -4; $R --diff R35_c0 R35_base | tail -2; } > research/35_caverns_turn0/rate.txt
echo done

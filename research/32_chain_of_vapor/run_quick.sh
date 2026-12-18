#!/bin/bash
# research/32: quick test (research/31 protocol) of the closest rough variant (Chain of Vapor for Luxury Suite) and the base again,
# with this study's binaries; Q32_base should equal Q30_TPa_tutorprot exactly.
cd "$(dirname "$0")/../.."
export OPT=target_chain/release/optimize.exe RUN=target_chain/release/run.exe AFTER=target_chain_after/release/rogsim-after.exe THREADS=8
WW=research/25_win_weights/ww_P7a_3farm_removal.json
research/28_field/quick.sh Q32_base research/28_field/lists/TPa.txt $WW --tutorProt true > research/32_chain_of_vapor/Q32_base.log 2>&1 &
research/28_field/quick.sh Q32_land research/32_chain_of_vapor/lists/land.txt $WW --tutorProt true > research/32_chain_of_vapor/Q32_land.log 2>&1 &
wait
C=research/21_exploration/cycle,research/28_field/cycle
$AFTER rate quick Q30_TPa_tutorprot Q32_base Q32_land --runs-dir research/21_exploration/runs --necro-cycle $C 2>&1 | grep -v "^convert" > research/32_chain_of_vapor/quick_rate.txt
$AFTER rate quick --diff Q32_base Q32_land --runs-dir research/21_exploration/runs --necro-cycle $C 2>&1 | grep -v "^convert" > research/32_chain_of_vapor/quick_diff.txt
for f in $(ls research/21_exploration/runs/quick/Q30_TPa_tutorprot); do
  cmp -s research/21_exploration/runs/quick/Q30_TPa_tutorprot/$f research/21_exploration/runs/quick/Q32_base/$f && echo "same $f" || echo "DIFF $f"
done > research/32_chain_of_vapor/quick_identity.txt
echo done

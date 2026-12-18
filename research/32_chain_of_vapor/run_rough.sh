#!/bin/bash
# research/32: rough screens (research/rough/rough.sh: 20k stats games, 2 trace seeds) of Chain of Vapor in four slots of the
# Poly-Reanimator + Tainted Pact list, and the base again, all with this study's binaries (target_chain, target_chain_after).
cd "$(dirname "$0")/../.."
export OPT=target_chain/release/optimize.exe RUN=target_chain/release/run.exe AFTER=target_chain_after/release/rogsim-after.exe THREADS=8
L=research/32_chain_of_vapor/lists
research/rough/rough.sh R32_base research/28_field/lists/TPa.txt --tutorProt true > research/32_chain_of_vapor/R32_base.log 2>&1 &
for l in rain staff; do research/rough/rough.sh R32_$l $L/$l.txt --tutorProt true > research/32_chain_of_vapor/R32_$l.log 2>&1 & done
wait
for l in trap land; do research/rough/rough.sh R32_$l $L/$l.txt --tutorProt true > research/32_chain_of_vapor/R32_$l.log 2>&1 & done
wait
research/rough/rough.sh --rate R32_base R32_rain R32_staff R32_trap R32_land > research/32_chain_of_vapor/rough_rate.txt
research/rough/rough.sh --diff R32_base R32_rain R32_base R32_staff R32_base R32_trap R32_base R32_land > research/32_chain_of_vapor/rough_diff.txt
echo done

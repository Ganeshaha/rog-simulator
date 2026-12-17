#!/bin/bash
# The lists of every stage on the same 100,000 games, scored the current way (turn 1 counts 1.5, turn 2 1, turn 3 0.1, each
# attempt for its chance to resolve against three Blue Farm decks). The deck lab's "Guide and findings" tab reads these.
#   bash research/summary/lists.sh [threads]        then: node tools/build_findings.js
cd "$(dirname "$0")/../.."
T=${1:-20}
O=target/release/optimize.exe
W="--weights 1.5,1,0.1 --keepProt 1000 --resist research/10_opponents/resist.json --threads $T --seed 777001 --games 100000"
mkdir -p research/summary/lists
run() { [ -f "$2" ] && $O stats --deck "$2" $W --json research/summary/lists/$1.json > /dev/null 2>&1; }
run 1_hand_built        decks/poly_rog.txt
run 2_protected_light   decks/custom/poly_rog_protected_light_no_necrodominance.txt
run 3_first_search      research/02_best_list_search/final/list.txt
run 4_recheck           research/04_recheck/final.txt
run 5_fast_search       research/09_fast_list_search/final/climbed.txt
run 6_resolve_search    research/11_resolve_search/final/list.txt

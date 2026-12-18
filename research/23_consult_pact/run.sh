#!/bin/bash
# Glue: full runs paired with research/21_exploration's NF (same seeds, same runs folder)
cd "$(dirname "$0")/../.."
export RUNS=research/21_exploration/runs
for x in ND_held NF_pact NF_both NF_noc_swan NF_noc_river; do
  python research/21_exploration/pipe.py full $x research/23_consult_pact/$x.txt > research/23_consult_pact/$x.out 2>&1 || echo "$x failed"
done
echo all done

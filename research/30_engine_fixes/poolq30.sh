#!/bin/bash
# Glue: research/30 quick-size confirmations of the rough screens' promising swaps (jobsq30.txt), two at a time
cd "$(dirname "$0")/../.."
xargs -P 2 -L 1 research/30_engine_fixes/jobq30.sh < research/30_engine_fixes/jobsq30.txt
echo "poolq30 done $(date)"

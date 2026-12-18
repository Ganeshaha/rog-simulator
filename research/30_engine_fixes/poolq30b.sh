#!/bin/bash
# Glue: research/30 quick-size confirmations of the rough screens' promising swaps (jobsq30b.txt), two at a time
cd "$(dirname "$0")/../.."
until grep -q "pool30 done" research/30_engine_fixes/pool30.log; do sleep 20; done
xargs -P 2 -L 1 research/30_engine_fixes/jobq30.sh < research/30_engine_fixes/jobsq30b.txt
echo "poolq30b done $(date)"

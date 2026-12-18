#!/bin/bash
# Glue: research/30 rough runs (jobs30.txt), four at a time, 6 threads each (coordinator: finish within the hour)
cd "$(dirname "$0")/../.."
xargs -P 4 -L 1 research/30_engine_fixes/job30.sh < research/30_engine_fixes/jobs30.txt
echo "pool30 done $(date)"

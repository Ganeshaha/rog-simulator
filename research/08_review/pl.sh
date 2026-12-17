#!/bin/bash
# probe logs only: pl.sh games seed show "grep-regex" [extra args]
cd "$(dirname "$0")/../.."
g=$1; s=$2; n=$3; re=$4; shift 4
./research/08_review/probe/target/release/probe.exe --deck research/04_recheck/final.txt --games $g --seed $s --threads 3 --show $n --grep "$re" "$@" | grep -v "% of all"

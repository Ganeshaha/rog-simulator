#!/bin/bash
# usage: cmp.sh name "Old=>New" [extra optimize args...]  -> writes research/08_review/logs/name.txt ; list variant research/08_review/v_name.txt
cd "$(dirname "$0")/../.."
name=$1; sw=$2; shift; shift
mkdir -p research/08_review/logs
python research/08_review/mk.py v_$name.txt "$sw" || exit 1
./research/02_best_list_search/optimize_review.exe cmp --deck research/04_recheck/final.txt --with research/08_review/v_$name.txt --threads 20 --weights 1.25,1,0.25 --noBackup 0.5 "$@" > research/08_review/logs/$name.txt 2>&1
head -12 research/08_review/logs/$name.txt

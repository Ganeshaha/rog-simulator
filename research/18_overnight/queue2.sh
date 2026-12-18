#!/bin/bash
# Glue: as queue.sh, with each run's whole output kept in research/18_overnight/search/logs/<label>.log
#   bash research/18_overnight/queue2.sh <quick|full> <queue file>      (from the repository root)
export PYTHONIOENCODING=utf-8
mode=$1
while read -r label list rest; do
  [ -z "$label" ] && continue
  case "$label" in \#*) continue;; esac
  python research/18_overnight/pipe.py $mode $label $list $rest < /dev/null > research/18_overnight/search/logs/$label.log 2>&1
  echo "$(date '+%Y-%m-%d %H:%M') $mode $label done (exit $?)" >> research/18_overnight/progress.md
done < "$2"

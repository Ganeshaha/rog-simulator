#!/bin/bash
# Glue: run pipe.py for every line "label list [engine options]" of a queue file, one after the other.
#   bash research/18_overnight/queue.sh <quick|full> <queue file>      (from the repository root)
export PYTHONIOENCODING=utf-8
mode=$1
while read -r label list rest; do
  [ -z "$label" ] && continue
  case "$label" in \#*) continue;; esac
  python research/18_overnight/pipe.py $mode $label $list $rest 2>&1 | tail -2 | head -1
  echo "$(date '+%Y-%m-%d %H:%M') $mode $label done" >> research/18_overnight/progress.md
done < "$2"

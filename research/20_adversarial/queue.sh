#!/bin/bash
# Glue: run pipe.py for every "label list" line of a queue file, one after another; one log per run.
mode=$1; q=$2
mkdir -p research/20_adversarial/logs
while read -r label list rest; do
  [ -z "$label" ] && continue
  python research/20_adversarial/pipe.py $mode $label $list $rest > research/20_adversarial/logs/${mode}_$label.log 2>&1
  echo "$(date '+%Y-%m-%d %H:%M') $mode $label done (exit $?)" >> research/20_adversarial/progress.md
done < $q

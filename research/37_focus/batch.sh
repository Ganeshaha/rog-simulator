#!/bin/bash
# research/37_focus: run a jobs file (one "label list [extra]" per line) 4 at a time, then print the table and the paired
# differences against each base (BASES: "base1 base2", a label is compared with the base whose name it starts with).
# usage: batch.sh <jobs file> <out prefix>
cd "$(dirname "$0")/../.."
D=research/37_focus; jobs=$1; out=$2
grep -v '^#' $jobs | grep . | xargs -P ${PAR:-4} -L 1 $D/job.sh > $out.log
A=after/target/release/rogsim-after.exe; C=research/21_exploration/cycle,research/28_field/cycle
R=$D/runs; [ "$SIZE" = quick ] && R=$D/runs_quick
labels=$(grep -v '^#' $jobs | grep . | awk '{print $1}')
$A rate quick $labels --runs-dir $R --necro-cycle $C 2>&1 | grep -v "^convert" > $out.table.txt
pairs=""; for l in $labels; do for b in $BASES; do [ "$l" != "$b" ] && [[ "$l" == ${b}_* ]] && pairs="$pairs $l $b"; done; done
[ -n "$pairs" ] && $A rate quick --diff $pairs --runs-dir $R --necro-cycle $C 2>&1 | grep -v "^convert" > $out.diff.txt
echo done

#!/bin/bash
# Glue: the final comparison table. usage: sens.sh NLIST PLIST > file   (full runs in research/21_exploration/runs)
N=$1; P=$2; A=after/target/release/rogsim-after.exe; R="--runs-dir research/21_exploration/runs"; C="--necro-cycle research/21_exploration/cycle"
echo "== cycle central"; $A rate full N4a $N P4a $P $R $C
echo "== flat x1"; $A rate full N4a $N P4a $P $R
echo "== flat x0.65"; $A rate full N4a $N $R --necro-factor 0.65 | tail -n 2
for v in low central high harsh; do for s in 0.5 1 2; do
  a=$($A rate full --diff $P $N $R $C --cycle-variant $v --race-scale $s | tail -n 1 | cut -c45-)
  b=$($A rate full --diff $N N4a $R $C --cycle-variant $v --race-scale $s | tail -n 1 | cut -c45-)
  c=$($A rate full --diff $P P4a $R $C --cycle-variant $v --race-scale $s | tail -n 1 | cut -c45-)
  echo "$v race x$s: $P-$N $a | $N-N4a $b | $P-P4a $c"
done; done

#!/bin/bash
# research/38_probe: Gitaxian Probe for Proteus Staff in both focus lists, rough size. "old" = the engine before Probe could
# draw a top-deck-tutored card the same turn (Probe only as a spare-mana cantrip), for comparison.
cd "$(dirname "$0")/../.."
D=research/37_focus; OLD=${OLDBIN:?set OLDBIN to the folder with the old optimize.exe and run.exe}
export THREADS=5 TTHREADS=3
$D/job.sh A_probe $D/lists/A_probe.txt &
$D/job.sh B_probe $D/lists/B_probe.txt &
OPT=$OLD/optimize.exe RUN=$OLD/run.exe $D/job.sh A_probeold $D/lists/A_probe.txt &
OPT=$OLD/optimize.exe RUN=$OLD/run.exe $D/job.sh B_probeold $D/lists/B_probe.txt &
wait
A=after/target/release/rogsim-after.exe; C=research/21_exploration/cycle,research/28_field/cycle; R=$D/runs
$A rate quick A B A_ldv B_ldv A_probe B_probe A_probeold B_probeold --runs-dir $R --necro-cycle $C 2>&1 | grep -v "^convert" > research/38_probe/table.txt
$A rate quick --diff A_probe A B_probe B A_probeold A B_probeold B A_probe A_ldv B_probe B_ldv A_probe A_probeold B_probe B_probeold --runs-dir $R --necro-cycle $C 2>&1 | grep -v "^convert" > research/38_probe/diff.txt
echo done

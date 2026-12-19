#!/bin/bash
# research/43_consult: what Demonic Consultation does after Griselbrand, in parts (main list, rough, paired):
#   K_noor  Consultation cannot finish the Grasp + Oracle line (convert --consult-no-oracle); its stats are M2_depl4's
#   K_2tut  ... and it costs 2 as a tutor: a plain two-mana instant tutor held for after Griselbrand
#   K_cut   no Consultation at all (a blank)
cd "$(dirname "$0")/../.."
L=research/37_focus/lists; export THREADS=6 TTHREADS=2
CONV_EXTRA="--led-loop --consult-no-oracle" research/37_focus/job.sh K_noor $L/M2_depl4.txt &
CONV_EXTRA="--led-loop --consult-no-oracle --consult-cost 2" research/37_focus/job.sh K_2tut $L/M2_depl4.txt &
research/37_focus/job.sh K_cut $L/K_cut.txt &
wait
A=after/target/release/rogsim-after.exe; C=research/21_exploration/cycle,research/28_field/cycle
$A rate quick --diff M2_depl4 K_noor K_noor K_2tut K_2tut K_cut M2_depl4 K_cut --runs-dir research/37_focus/runs --necro-cycle $C 2>&1 | grep -v "^convert"

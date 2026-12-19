#!/bin/bash
# research/43_consult, second pass: the same split with Gamble and Lim-Dul's Vault counted as tutors after Griselbrand
# (convert --more-tutors). Stats copied from M2_depl4 / K_cut (same lists, same games); only the conversions are new.
cd "$(dirname "$0")/../.."
L=research/37_focus/lists; export THREADS=6 TTHREADS=3
B="--led-loop --more-tutors"
CONV_EXTRA="$B" research/37_focus/job.sh G_base $L/M2_depl4.txt &
CONV_EXTRA="$B --consult-no-oracle" research/37_focus/job.sh G_noor $L/M2_depl4.txt &
CONV_EXTRA="$B --consult-no-oracle --consult-cost 2" research/37_focus/job.sh G_2tut $L/M2_depl4.txt &
CONV_EXTRA="$B" research/37_focus/job.sh G_cut $L/K_cut.txt &
wait
A=after/target/release/rogsim-after.exe; C=research/21_exploration/cycle,research/28_field/cycle
$A rate quick G_base G_noor G_2tut G_cut M2_depl4 --runs-dir research/37_focus/runs --necro-cycle $C 2>&1 | grep -v "^convert"
$A rate quick --diff G_base G_noor G_noor G_2tut G_2tut G_cut G_base G_cut G_base M2_depl4 --runs-dir research/37_focus/runs --necro-cycle $C 2>&1 | grep -v "^convert"

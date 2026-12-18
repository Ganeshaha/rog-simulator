#!/bin/bash
# Calibration of rough screens against the research/31 quick results (same lists, same flags).
cd "$(dirname "$0")/../.."
start=$(date +%s)
research/rough/rough.sh R_TPa research/28_field/lists/TPa.txt --tutorProt true > research/rough/R_TPa.log 2>&1 &
for l in noC_land noC_flust noPact; do
  research/rough/rough.sh R31_$l research/31_consult_cut/lists/$l.txt --tutorProt true > research/rough/R31_$l.log 2>&1 &
done
wait
echo "elapsed $(( $(date +%s) - start ))s"
research/rough/rough.sh --rate R_TPa R31_noC_land R31_noC_flust R31_noPact | tail -5
research/rough/rough.sh --diff R_TPa R31_noC_land R_TPa R31_noC_flust R_TPa R31_noPact | tail -4

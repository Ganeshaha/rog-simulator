#!/bin/bash
# research/31: quick paired test of cutting Demonic Consultation or Tainted Pact from the Poly-Reanimator + Pact list (TPa),
# same seeds and flags as research/21_exploration/runs/quick/Q30_TPa_tutorprot (old pod model + --tutorProt true).
cd "$(dirname "$0")/../.."
export THREADS=8
WW=research/25_win_weights/ww_P7a_3farm_removal.json
for l in noC_land noC_flust noPact; do
  research/28_field/quick.sh Q31_$l research/31_consult_cut/lists/$l.txt $WW --tutorProt true > research/31_consult_cut/$l.log 2>&1 &
done
wait
A=after/target/release/rogsim-after.exe
for l in Q30_TPa_tutorprot Q31_noC_land Q31_noC_flust Q31_noPact; do
  $A rate quick $l --runs-dir research/21_exploration/runs --necro-cycle research/21_exploration/cycle 2>&1 | tail -1
done > research/31_consult_cut/rate.txt
echo done

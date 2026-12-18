#!/bin/bash
# research/33: rough screens of cutting Proteus Staff from Poly-Reanimator + Tainted Pact, with Blue Farm answering a waiting
# Staff at the central rate (as every run so far) and at the high rate (--staffWarned high: the owner thinks it is easy to answer).
cd "$(dirname "$0")/../.."
R=research/rough/rough.sh; L=research/33_staff_cut/lists
$R R33_vents $L/staff_vents.txt --tutorProt true > research/33_staff_cut/vents.log 2>&1 &
$R R33_flust $L/staff_flust.txt --tutorProt true > research/33_staff_cut/flust.log 2>&1 &
$R R33_base_hi research/28_field/lists/TPa.txt --tutorProt true --staffWarned high > research/33_staff_cut/base_hi.log 2>&1 &
$R R33_vents_hi $L/staff_vents.txt --tutorProt true --staffWarned high > research/33_staff_cut/vents_hi.log 2>&1 &
$R R33_flust_hi $L/staff_flust.txt --tutorProt true --staffWarned high > research/33_staff_cut/flust_hi.log 2>&1 &
wait
{ $R --rate R_TPa R33_vents R33_flust R33_base_hi R33_vents_hi R33_flust_hi | tail -7
  $R --diff R_TPa R33_vents R_TPa R33_flust R33_base_hi R33_vents_hi R33_base_hi R33_flust_hi | tail -5; } > research/33_staff_cut/rate.txt
echo done

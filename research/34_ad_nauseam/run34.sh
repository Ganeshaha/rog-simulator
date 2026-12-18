#!/bin/bash
# research/34_ad_nauseam: rough screens (old Ad Nauseam scoring: pipe.py's convert), two at a time, THREADS=6.
# --wordExtra true so Ad Nauseam attempts carry class 13 in the dumps (rate then uses the "adn" tally when a conversion has one).
cd "$(dirname "$0")/../.."
E="--tutorProt true --wordExtra true"
export THREADS=6 TTHREADS=3
( research/rough/rough.sh A34_P8d research/21_exploration/runs/full/P8d_ww/list.txt $E
  research/rough/rough.sh A34_P7a research/21_exploration/runs/full/P7a_ww/list.txt $E ) > research/34_ad_nauseam/run34_a.log 2>&1 &
( research/rough/rough.sh A34_TPa_adn research/34_ad_nauseam/lists/TPa_adn.txt $E
  research/rough/rough.sh A34_TPa research/28_field/lists/TPa.txt $E ) > research/34_ad_nauseam/run34_b.log 2>&1 &
wait
echo done

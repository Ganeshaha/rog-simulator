#!/bin/bash
# research/32: game logs of the four Chain of Vapor lists (5 seeds x 2000 games, the quick test's trace seeds and settings) for the
# usage tally (tally.py) and sample games. Kept in tmp/ (large).
cd "$(dirname "$0")/../.."
R=target_chain/release/run.exe; T=research/32_chain_of_vapor/tmp
for l in rain staff trap land; do
  M=$(grep -h mullValues research/32_chain_of_vapor/R32_$l.log | awk '{print $3}')
  for i in 0 1 2 3 4; do
    s=$((20261217 + 1000 * i))
    $R --deck research/32_chain_of_vapor/lists/$l.txt --keepProt 1000 --kinds 1 --trace 2000 --seed $s --threads 4 --powderLondon true \
      --winWeights research/25_win_weights/ww_P7a_3farm_removal.json --mullValues $M --tutorProt true > $T/tr_${l}_$s.txt 2>/dev/null
  done
  cat $T/tr_${l}_*.txt > $T/tr_$l.txt
done
python research/32_chain_of_vapor/tally.py $T/tr_rain.txt $T/tr_staff.txt $T/tr_trap.txt $T/tr_land.txt > research/32_chain_of_vapor/tally.txt
echo done

#!/bin/bash
# research/34_ad_nauseam glue: rescore a rough run with other convert switches, on the same games.
# usage: reconv.sh <src label> <dst label> [convert switches]   (runs in research/rough/runs/quick)
# Copies the stats / dump files (they do not depend on the conversion), regenerates the traces of the run (same seeds,
# same engine options as its list.txt records), converts them with $AFTER (default: this study's build) and the switches
# given on top of pipe.py's (--with-necro --goryo-exile --adn-fix). CHECK=1 also converts with pipe.py's switches alone
# and compares with the source run's files (the traces must reproduce).
# RUN: the run.exe that made the source run (default target/release/run.exe).
cd "$(dirname "$0")/../.."
R=research/rough/runs/quick; src=$R/$1; dst=$R/$2; dstlabel=$2; shift 2
AFTER=${AFTER:-target_adn_after/release/rogsim-after.exe}
T=research/34_ad_nauseam/tmp; mkdir -p $dst $T
cp $src/list.txt $src/stats_*.json $src/dump_*.bin $src/necro_cap.txt $src/staff_model.txt $dst/
opts=$(grep "^# engine options:" $src/list.txt | tail -1 | sed 's/^# engine options: //')
for seed in 20261217 20262217; do
  tr=$T/${dstlabel}_$seed.txt
  ${RUN:-target/release/run.exe} --deck $src/list.txt --keepProt 1000 --kinds 1 --trace 2000 --seed $seed --threads 3 $opts > $tr 2>/dev/null
  $AFTER convert $tr --samples 30 --with-necro --goryo-exile --adn-fix "$@" --threads 3 --out $dst/convg_$seed.json > /dev/null
  if [ "$CHECK" = "1" ]; then $AFTER convert $tr --samples 30 --with-necro --goryo-exile --adn-fix --threads 3 --out $T/chk.json > /dev/null
    cmp -s $T/chk.json $src/convg_$seed.json && echo "seed $seed: trace reproduces" || echo "seed $seed: TRACE DIFFERS"; fi
  rm -f $tr
done
echo "$dstlabel done"

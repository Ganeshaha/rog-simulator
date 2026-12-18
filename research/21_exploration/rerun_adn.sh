#!/bin/bash
# Glue: after q19, switch the conversion to --adn-fix, drop the conversions of the lists with Ad Nauseam, rerun them
cd "$(dirname "$0")/../.."
while kill -0 3238 2>/dev/null; do sleep 5; done
D=research/21_exploration
cp $D/runs/full/P8d/convg_20261217.json $D/tmp/P8d_full_convg_before_adnfix_20261217.json
python $D/../21_exploration/adnfix_pipe.py
for r in quick/P8d quick/A_Ad_Nauseam quick/N11d quick/N11i full/P8d; do rm -f $D/runs/$r/convg_*.json; done
python $D/screen.py quick $D/q20.txt $D/screen_adnfix.txt > $D/q20.log 2>&1
python $D/screen.py full $D/f5.txt $D/screen_adnfix.txt > $D/f5.log 2>&1

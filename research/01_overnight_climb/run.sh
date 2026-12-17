#!/bin/bash
# Overnight search for the best polymorph list (see README.txt in this folder). Run from the repo root: bash research/01_overnight_climb/run.sh
cd "$(dirname "$0")/../.."
O=research/01_overnight_climb/optimize.exe
W="--weights 1.25,1,0.25"
CL="--games 12000 --verify 60000 --z 2 --rounds 30 --cands research/01_overnight_climb/cands.txt --keep tools/poly_core.txt"
note() { echo "$(date '+%Y-%m-%d %H:%M:%S')  $*" >> research/01_overnight_climb/progress.txt; }
climb() { # name, start, noBackup, seed
  note "climb $1 started (start $2, unprotected attempt counts $3, seed $4)"
  $O climb --deck research/01_overnight_climb/$2.txt $W --noBackup $3 --seed $4 $CL --out research/01_overnight_climb/$1.txt --title "Poly Rog - overnight $1" --json research/01_overnight_climb/$1.json > research/01_overnight_climb/$1.log 2>&1
  note "climb $1 finished: $(grep -c '^  swap' research/01_overnight_climb/$1.log) swaps kept"
}
rm -f research/01_overnight_climb/DONE
note "run started"
climb c1_light_050      start_light     0.5  101
climb c2_protected_050  start_protected 0.5  202
climb c3_fast_050       start_fast      0.5  303
climb c4_light_050b     start_light     0.5  404
climb c5_light_075      start_light     0.75 505
climb c6_light_033      start_light     0.33 606
# final check of every list on games none of the searches used
note "final checks started"
mkdir -p research/01_overnight_climb/final
for f in research/01_overnight_climb/start_*.txt research/01_overnight_climb/c?_*.txt decks/custom/poly_rog_protected_light.txt; do
  n=$(basename $f .txt)
  for nb in 0.5 0.75 0.33; do
    $O stats --deck $f $W --noBackup $nb --seed 990001 --games 300000 --json research/01_overnight_climb/final/${n}__nb$nb.json > research/01_overnight_climb/final/${n}__nb$nb.txt 2>&1
  done
  $O stats --deck $f $W --noBackup 0.5 --seed 990001 --games 300000 --keepProt 1000 --json research/01_overnight_climb/final/${n}__hold.json > research/01_overnight_climb/final/${n}__hold.txt 2>&1
  note "checked $n"
done
python -I research/01_overnight_climb/summary.py research/01_overnight_climb > research/01_overnight_climb/summary.txt 2>&1
BEST=$(cat research/01_overnight_climb/best.txt 2>/dev/null)
if [ -n "$BEST" ]; then
  note "best list: $BEST"
  $O cmp --deck research/01_overnight_climb/start_light.txt --with research/01_overnight_climb/$BEST.txt $W --noBackup 0.5 --seed 990002 --games 300000 > research/01_overnight_climb/final/best_vs_start_light.txt 2>&1
  $O cuts --deck research/01_overnight_climb/$BEST.txt $W --noBackup 0.5 --seed 990003 --games 40000 --stop --keep tools/poly_core.txt --json research/01_overnight_climb/final/best_cuts.json > research/01_overnight_climb/final/best_cuts.txt 2>&1
  cp research/01_overnight_climb/$BEST.txt decks/custom/poly_rog_overnight_best.txt
fi
note "all done"
touch research/01_overnight_climb/DONE

#!/bin/bash
# Second search (2026-12-17): the fastest list with backup. Turn 1 counts 1.5, turn 2 1, turn 3 0.1; an attempt without
# protection counts half; protection is held when a mulligan bottoms cards (keepProt 1000).
# Can be stopped and started again: finished steps are skipped.   bash research/09_fast_list_search/run.sh
cd "$(dirname "$0")/../.."
OUT=research/09_fast_list_search
T=${THREADS:-20}
O=research/09_fast_list_search/optimize.exe
M="--weights 1.5,1,0.1 --noBackup 0.5 --keepProt 1000"
W="$M --threads $T"
POOL="--cands research/09_fast_list_search/cands.txt --keep tools/poly_core.txt"
mkdir -p $OUT/hold $OUT/final
note() { echo "$(date '+%Y-%m-%d %H:%M:%S')  $*" >> $OUT/progress.txt; }
climb() { # name, start file, seed, games, verify, z
  [ -f $OUT/$1.json ] && return
  note "climb $1 started (from $2, seed $3)"
  $O climb --deck $2 $W --seed $3 --games $4 --verify $5 --z $6 --rounds 30 $POOL --out $OUT/$1.txt --title "Poly Rog - second search $1" --json $OUT/$1.json > $OUT/$1.log 2>&1
  note "climb $1 finished: $(grep -c '^  swap' $OUT/$1.log) swaps kept"
}
rm -f $OUT/DONE
note "run started ($T threads)"
powershell -NoProfile -ExecutionPolicy Bypass -File research/02_best_list_search/awake.ps1 > /dev/null 2>&1 &
climb a1_best $OUT/start_best.txt 3101 8000 40000 2
climb a2_35   $OUT/start_35.txt   3202 8000 40000 2
climb a3_fast $OUT/start_fast.txt 3303 8000 40000 2
# every list on games no climb used
for f in $OUT/start_best.txt $OUT/start_35.txt $OUT/start_fast.txt $OUT/a1_best.txt $OUT/a2_35.txt $OUT/a3_fast.txt; do
  x=$(basename $f .txt)
  [ -f $OUT/hold/$x.json ] || $O cmp --deck $OUT/start_best.txt --with $f $W --seed 883001 --games 200000 --json $OUT/hold/$x.json > $OUT/hold/$x.txt 2>&1
  note "held-out check of $x done"
done
BEST=$(python -I -c "
import json,glob,os
best=max(glob.glob('$OUT/hold/*.json'), key=lambda f: json.load(open(f))['diff']['d'])
print('$OUT/' + os.path.basename(best)[:-5] + '.txt')")
echo $BEST > $OUT/best.txt
note "best after exploring: $BEST"
# polish on new games with a much stricter check for each swap
climb d1_polish $BEST 3707 30000 300000 2
[ -f $OUT/final/polish_vs_best.json ] || $O cmp --deck $BEST --with $OUT/d1_polish.txt $W --seed 993002 --games 300000 --json $OUT/final/polish_vs_best.json > $OUT/final/polish_vs_best.txt 2>&1
F=$(python -I -c "
import json
d=json.load(open('$OUT/final/polish_vs_best.json'))['diff']['d']
print('$OUT/d1_polish.txt' if d >= 0 else '$BEST')")
cp $F $OUT/final/climbed.txt
note "climbed list: $F"
# fixed-size check: swaps predicted from unbiased values, each verified twice
python research/09_fast_list_search/recheck2.py $OUT/final/climbed.txt $T > $OUT/recheck_run.log 2>&1
cp $OUT/recheck/final.txt $OUT/final/list.txt
note "fixed-size check done"
# the final list against the earlier best list, under the new measure and under others
F=$OUT/final/list.txt
alt() { # name, options
  [ -f $OUT/final/vs_old__$1.json ] || $O cmp --deck research/04_recheck/final.txt --with $F --threads $T ${@:2} --seed 993010 --games 300000 --json $OUT/final/vs_old__$1.json > $OUT/final/vs_old__$1.txt 2>&1
}
alt main            $M
alt no_hold         --weights 1.5,1,0.1 --noBackup 0.5
alt old_measure     --weights 1.25,1,0.25 --noBackup 0.5
alt t1_double       --weights 2,1,0 --noBackup 0.5 --keepProt 1000
alt t1_equal        --weights 1,1,0.1 --noBackup 0.5 --keepProt 1000
alt backup_less     --weights 1.5,1,0.1 --noBackup 0.75 --keepProt 1000
alt backup_more     --weights 1.5,1,0.1 --noBackup 0.33 --keepProt 1000
alt divergent_strict $M --divergentStrict true
alt opp_hand_5      $M --oppHand 5
note "all done"
touch $OUT/DONE

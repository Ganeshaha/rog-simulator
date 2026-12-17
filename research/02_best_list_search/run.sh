#!/bin/bash
# Search for the best polymorph list (see README.txt in this folder). Run from anywhere: bash research/02_best_list_search/run.sh
# It can be stopped and started again: finished steps are skipped.
# Sizes can be scaled down for a rehearsal: SCALE=0.01 OUT=research/02_test bash research/02_best_list_search/run.sh
cd "$(dirname "$0")/../.."
OUT=${OUT:-research/02_best_list_search}
T=${THREADS:-20}
SCALE=${SCALE:-1}
n() { python -c "print(max(400, int($1 * $SCALE) // 200 * 200))"; }
O=research/02_best_list_search/optimize.exe
W="--weights 1.25,1,0.25 --threads $T"
POOL="--cands research/02_best_list_search/cands.txt --keep tools/poly_core.txt"
mkdir -p $OUT/hold $OUT/final
note() { echo "$(date '+%Y-%m-%d %H:%M:%S')  $*" >> $OUT/progress.txt; }
climb() { # name, start file, noBackup, seed, games, verify, z
  [ -f $OUT/$1.json ] && return
  note "climb $1 started (from $2, unprotected attempt counts $3, seed $4)"
  $O climb --deck $2 $W --noBackup $3 --seed $4 --games $(n $5) --verify $(n $6) --z $7 --rounds 30 $POOL --out $OUT/$1.txt --title "Poly Rog - search $1" --json $OUT/$1.json > $OUT/$1.log 2>&1
  note "climb $1 finished: $(grep -c '^  swap' $OUT/$1.log) swaps kept"
}
rm -f $OUT/DONE
note "run started ($T threads, scale $SCALE)"
[ "$SCALE" = 1 ] && powershell -NoProfile -ExecutionPolicy Bypass -File research/02_best_list_search/awake.ps1 > /dev/null 2>&1 &

# ---- A: explore from three different starting lists (main measure: an unprotected attempt counts half)
climb a1_light      research/02_best_list_search/start_light.txt     0.5  1101  8000  40000 2
climb a2_protected  research/02_best_list_search/start_protected.txt 0.5  1202  8000  40000 2
climb a3_fast       research/02_best_list_search/start_fast.txt      0.5  1303  8000  40000 2
# ---- B: how the answer moves when protection is weighted less (0.75) or more (0.33)
climb b1_speed      research/02_best_list_search/start_light.txt     0.75 1505  8000  40000 2
climb b2_backup     research/02_best_list_search/start_light.txt     0.33 1606  8000  40000 2

# ---- C: every list on games no search used
H=$(n 200000)
for f in research/02_best_list_search/start_light.txt research/02_best_list_search/start_protected.txt research/02_best_list_search/start_fast.txt $OUT/a?_*.txt $OUT/b?_*.txt; do
  x=$(basename $f .txt)
  [ -f $OUT/hold/${x}__cmp.json ] || $O cmp --deck research/02_best_list_search/start_light.txt --with $f $W --noBackup 0.5 --seed 880001 --games $H --json $OUT/hold/${x}__cmp.json > $OUT/hold/${x}__cmp.txt 2>&1
  for nb in 0.75 0.33; do
    [ -f $OUT/hold/${x}__nb$nb.json ] || $O stats --deck $f $W --noBackup $nb --seed 880001 --games $H --json $OUT/hold/${x}__nb$nb.json > $OUT/hold/${x}__nb$nb.txt 2>&1
  done
  note "held-out check of $x done"
done
python -I research/02_best_list_search/pick.py $OUT > $OUT/holdout.txt 2>&1
BEST=$(cat $OUT/best.txt)
note "best after exploring: $BEST"

# ---- D: polish the best list on new games, with a much stricter check for each swap
climb d1_polish $BEST 0.5 2707 30000 300000 2
$O cmp --deck $BEST --with $OUT/d1_polish.txt $W --noBackup 0.5 --seed 990002 --games $(n 300000) --json $OUT/final/polish_vs_best.json > $OUT/final/polish_vs_best.txt 2>&1
F=$(python -I -c "
import json,sys
d=json.load(open('$OUT/final/polish_vs_best.json'))['diff']['d']
print('$OUT/d1_polish.txt' if d >= 0 else '$BEST')")
cp $F $OUT/final/list.txt
note "final list: $F"

# ---- E: the evidence for the final list (all on games nothing above used)
F=$OUT/final/list.txt
for nb in 0.5 0.75 0.33; do
  $O stats --deck $F $W --noBackup $nb --seed 990001 --games $(n 500000) --json $OUT/final/stats__nb$nb.json > $OUT/final/stats__nb$nb.txt 2>&1
done
$O cmp --deck research/02_best_list_search/start_light.txt --with $F $W --noBackup 0.5 --seed 990002 --games $(n 300000) --json $OUT/final/vs_start_light.json > $OUT/final/vs_start_light.txt 2>&1
note "final numbers done"
$O cuts --deck $F $W --noBackup 0.5 --seed 990003 --games $(n 60000) --stop --json $OUT/final/cuts.json > $OUT/final/cuts.txt 2>&1
note "card values done"
python -I research/02_best_list_search/certify.py $OUT $T $SCALE > $OUT/final/certify.txt 2>&1
note "swap and pair checks done"
# how the list reads under other assumptions
$O stats --deck $F $W --noBackup 0.5 --seed 990001 --games $(n 200000) --divergentStrict true > $OUT/final/alt_divergent_strict.txt 2>&1
$O stats --deck $F $W --noBackup 0.5 --seed 990001 --games $(n 200000) --keepProt 1000 > $OUT/final/alt_hold_protection.txt 2>&1
$O stats --deck $F $W --noBackup 0.5 --seed 990001 --games $(n 200000) --waitBackup 2 > $OUT/final/alt_wait_for_protection.txt 2>&1
$O stats --deck $F $W --noBackup 0.5 --seed 990001 --games $(n 200000) --oppHand 5 > $OUT/final/alt_opp_hand_5.txt 2>&1
note "all done"
touch $OUT/DONE

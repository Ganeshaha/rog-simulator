#!/bin/bash
# Third search (2026-12-17): the list that most often gets a win attempt to RESOLVE against three Blue Farm decks.
# Turn 1 counts 1.5, turn 2 1, turn 3 0.1, and every attempt counts for the chance that it resolves given the backup we
# hold (--resist, table from research/10_opponents/resist.py). Protection is held when a mulligan bottoms cards.
# Can be stopped and started again: finished steps are skipped.   bash research/11_resolve_search/run.sh
cd "$(dirname "$0")/../.."
OUT=research/11_resolve_search
T=${THREADS:-20}
O=$OUT/optimize.exe            # a frozen copy of target/release/optimize.exe (not in the repository)
R=research/10_opponents
S="--weights 1.5,1,0.1 --keepProt 1000"
M="$S --resist $R/resist.json"
W="$M --threads $T"
POOL="--cands $OUT/cands.txt --keep tools/poly_core.txt"
mkdir -p $OUT/hold $OUT/final
note() { echo "$(date '+%Y-%m-%d %H:%M:%S')  $*" >> $OUT/progress.txt; }
climb() { # name, start file, seed, games, verify, z
  [ -f $OUT/$1.json ] && return
  note "climb $1 started (from $2, seed $3)"
  $O climb --deck $2 $W --seed $3 --games $4 --verify $5 --z $6 --rounds 30 $POOL --out $OUT/$1.txt --title "Poly Rog - third search $1" --json $OUT/$1.json > $OUT/$1.log 2>&1
  note "climb $1 finished: $(grep -c '^  swap' $OUT/$1.log) swaps kept"
}
rm -f $OUT/DONE
note "run started ($T threads)"
powershell -NoProfile -ExecutionPolicy Bypass -File research/02_best_list_search/awake.ps1 > /dev/null 2>&1 &
climb a1_fast $OUT/start_fast.txt     4101 8000 40000 2
climb a2_32   $OUT/start_32_lands.txt 4202 8000 40000 2
# every list on games no climb used
for f in $OUT/start_fast.txt $OUT/start_32_lands.txt $OUT/start_previous_best.txt $OUT/a1_fast.txt $OUT/a2_32.txt; do
  x=$(basename $f .txt)
  [ -f $OUT/hold/$x.json ] || $O cmp --deck $OUT/start_fast.txt --with $f $W --seed 884001 --games 200000 --json $OUT/hold/$x.json > $OUT/hold/$x.txt 2>&1
  note "held-out check of $x done"
done
BEST=$(python -I -c "
import json,glob,os
best=max(glob.glob('$OUT/hold/*.json'), key=lambda f: json.load(open(f))['diff']['d'])
print('$OUT/' + os.path.basename(best)[:-5] + '.txt')")
echo $BEST > $OUT/best.txt
note "best after exploring: $BEST"
# polish on new games with a much stricter check for each swap
climb d1_polish $BEST 4707 30000 300000 2
[ -f $OUT/final/polish_vs_best.json ] || $O cmp --deck $BEST --with $OUT/d1_polish.txt $W --seed 994002 --games 300000 --json $OUT/final/polish_vs_best.json > $OUT/final/polish_vs_best.txt 2>&1
F=$(python -I -c "
import json
d=json.load(open('$OUT/final/polish_vs_best.json'))['diff']['d']
print('$OUT/d1_polish.txt' if d >= 0 else '$BEST')")
cp $F $OUT/final/climbed.txt
note "climbed list: $F"
# fixed-size check: swaps predicted from unbiased values, each verified twice
python $OUT/recheck.py $OUT/final/climbed.txt $T > $OUT/recheck_run.log 2>&1
cp $OUT/recheck/final.txt $OUT/final/list.txt
note "fixed-size check done"
# the final list against the earlier lists, under this measure and under others
F=$OUT/final/list.txt
alt() { # name, options
  [ -f $OUT/final/vs_previous__$1.json ] || $O cmp --deck $OUT/start_previous_best.txt --with $F --threads $T ${@:2} --seed 994010 --games 300000 --json $OUT/final/vs_previous__$1.json > $OUT/final/vs_previous__$1.txt 2>&1
  [ -f $OUT/final/vs_fast__$1.json ] || $O cmp --deck $OUT/start_fast.txt --with $F --threads $T ${@:2} --seed 994010 --games 300000 --json $OUT/final/vs_fast__$1.json > $OUT/final/vs_fast__$1.txt 2>&1
}
alt main             $M
alt mana_never       $S --resist $R/resist_mana_never.json
alt mana_always      $S --resist $R/resist_mana_always.json
alt answer_never     $S --resist $R/resist_answer_never.json
alt answer_always    $S --resist $R/resist_answer_always.json
alt half_0.5         $S --noBackup 0.5
alt half_0.6         $S --noBackup 0.6
alt speed_only       $S
alt old_measure      --weights 1.25,1,0.25 --noBackup 0.5
alt t1_double        --weights 2,1,0 --keepProt 1000 --resist $R/resist.json
alt t1_equal         --weights 1,1,0.1 --keepProt 1000 --resist $R/resist.json
alt divergent_strict $M --divergentStrict true
alt floor_5          $M --floor 5
$O cuts --deck $F $W --seed 994003 --games 60000 --stop --json $OUT/final/cuts.json > $OUT/final/cuts.txt 2>&1
note "all done"
touch $OUT/DONE

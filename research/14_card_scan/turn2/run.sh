#!/bin/sh
# All-in on a protected turn 2: turn 1 counts no more than turn 2. Climb, then the win-rate estimate of the result.
D=research/14_card_scan/turn2; P=research/14_card_scan/polish
target/release/optimize.exe climb --deck decks/custom/poly_rog_win_rate.txt --weights 1,1,0.1 --keepProt 1000 --resist research/10_opponents/scn_3farm_removal.json --threads 20 --seed 7708 --games 10000 --verify 60000 --z 2 --rounds 15 --cands $P/cands.txt --keep $P/keep.txt --out $D/list.txt --title "Poly Rog - turn 1 weighted like turn 2" --json $D/climb.json > $D/climb.txt 2>&1
target/release/run.exe --deck $D/list.txt --keepProt 1000 --kinds 1 --trace 20000 --seed 20261217 > $D/trace.txt 2>/dev/null
EXTRA="Burnt Offering;Sacrifice" STRICT=1 NO_INTENT=1 OPAL=1 python research/14_card_scan/convert_test.py 5 $D/trace.txt $D/list_convert.json > /dev/null 2>&1
for pod in 3farm_removal 2farm_removal 3farm; do target/release/optimize.exe stats --deck $D/list.txt --weights 1.5,1,0.1 --keepProt 1000 --resist research/10_opponents/scn_$pod.json --threads 20 --games 100000 --seed 880011 --json $D/list_$pod.json > /dev/null 2>&1; done
rm -f research/14_card_scan/turn2/trace.txt
cd research/13_win_rate && PYTHONIOENCODING=utf-8 python - <<'PY' > ../14_card_scan/turn2/result.txt
import json, winrate as W
L='../14_card_scan/lists/'; T='../14_card_scan/turn2/'
for label,pre in [('best list as it was',L+'base'),('Burnt Offering + Mox Opal',L+'offering_and_opal'),('turn-2 climb',T+'list')]:
    c=json.load(open(pre+'_convert.json'))['outcomes']['full']
    b=json.load(open(pre+'_3farm_removal.json'))['base']
    print('%-28s T1 %.1f byT2 %.1f resolves T1 %.1f byT2 %.1f | on spot %.1f stuck %.1f | win %s'%(label,100*b['by'][0],100*b['by'][1],100*b['resolves'][0],100*b['resolves'][1],100*c['all']['wins'],100*c['all']['stuck'],'  '.join('%.2f'%(100*W.rate(pre+'_%s.json'%p,1,c)['win_rate']) for p in ('3farm_removal','2farm_removal','3farm'))))
PY

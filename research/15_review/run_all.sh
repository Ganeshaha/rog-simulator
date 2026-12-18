#!/bin/sh
# Every run of this review, from the repository root:  bash research/15_review/run_all.sh
# pipe.py skips what is already there; delete runs/<label>/ to run a list again. About 9 minutes a list (13 with "full").
R=research/15_review; O=target/release/optimize.exe; BB=research/14_card_scan/no_necro/list.txt; A=decks/custom/poly_rog_win_rate.txt
C="--keepProt 1000 --resist research/10_opponents/scn_3farm_removal.json --threads 20"
# the two lists as they are
python $R/pipe.py A $A full
python $R/pipe.py B $BB full
# searches (turn weights 1,1,1: the win-rate sum counts a turn-3 resolve nearly as much as turn 2)
$O cuts --deck $BB --weights 1,1,1 $C --seed 515 --games 100000 --keep research/14_card_scan/no_necro/keep.txt --json $R/search/B_cuts_111.json > $R/search/B_cuts_111.txt
$O adds --deck $BB --slot "Tendo Ice Bridge" --cands $R/search/slot_cands.txt --weights 1,1,1 $C --seed 515 --games 100000 --json $R/search/B_adds_tendo.json > $R/search/B_adds_tendo.txt
$O packs --deck $BB --packs $R/search/B_packs.txt --weights 1,1,1 $C --seed 616 --games 200000 --json $R/search/B_packs.json > $R/search/B_packs_out.txt
$O cuts --deck $A --weights 1,1,1 --necroWeight 0.65 $C --seed 515 --games 100000 --keep tools/poly_core.txt --json $R/search/A_cuts_111.json > $R/search/A_cuts_111.txt
$O adds --deck $A --slot "Vexing Bauble" --cands $R/search/A_slot_cands.txt --weights 1,1,1 --necroWeight 0.65 $C --seed 515 --games 100000 --json $R/search/A_adds_bauble.json > $R/search/A_adds_bauble.txt
# the variants (lists/*.txt, written with mklist.py; see README.md)
for v in B0 B0_gamble B0_consult B0_consult_held B0_intent B0_both B0_both_held B1_pact_held A_consult_held A_pact_held; do python $R/pipe.py $v $R/lists/$v.txt; done
for v in B1 A_both_held A2_shores A2_gamble; do python $R/pipe.py $v $R/lists/$v.txt full; done
# tables
PYTHONIOENCODING=utf-8 python $R/final.py A B B0 B1 A_consult_held A_both_held A2_shores A2_gamble > $R/final.txt
PYTHONIOENCODING=utf-8 python $R/sens.py A2_gamble B1 A B > $R/sens.txt
PYTHONIOENCODING=utf-8 python $R/rate.py A B B0 B0_gamble B0_consult B0_consult_held B0_intent B0_both B0_both_held B1 B1_pact_held A_consult_held A_pact_held A_both_held A2_shores A2_gamble > $R/all.txt

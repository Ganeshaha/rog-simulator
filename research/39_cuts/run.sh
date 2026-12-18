#!/bin/bash
# research/39_cuts: round 2 on the main list. Engine-only cut screen (each card outside tools/poly_core.txt -> blank), scored
# like the pipeline's stats step in the field pod (typed model, every standard switch). A pre-filter: the weakest cards then
# go through the full rough pipeline (research/37_focus/job.sh).
cd "$(dirname "$0")/../.."
L=research/37_focus/lists/A_ldv.txt; ww=research/25_win_weights/ww_P7a_3farm_removal.json
e="--tutorProt true --splitKinds true --wordExtra true --caverns0 true --powderLondon true"
M=$(target/release/optimize.exe mull --deck $L --keepProt 1000 --winWeights $ww --mullHands 8000 --threads 24 $e)
echo "mull values: $M"
target/release/optimize.exe cuts --deck $L --keep tools/poly_core.txt --keepProt 1000 --weights 1,1,0.1 \
  --resist research/30_engine_fixes/pods/scn_field_removal.json --typed true --symGift 0.5 --winWeights $ww --mullValues $M \
  --games 60000 --stop --threads 24 --seed 101 $e

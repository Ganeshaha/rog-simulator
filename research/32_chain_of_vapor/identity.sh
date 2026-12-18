#!/bin/bash
# research/32: lists without Chain of Vapor must play exactly as before. Old binaries (target/release, research/30's build)
# against the new ones (target_chain): optimize stats dump + json (Poly-Reanimator + Tainted Pact, 20k games, seed 101) and a
# run.exe trace (600 games), with the quick-test options. Glue only.
cd "$(dirname "$0")/../.."
T=research/32_chain_of_vapor/tmp
L=research/28_field/lists/TPa.txt
O="--powderLondon true --winWeights research/25_win_weights/ww_P7a_3farm_removal.json --mullValues 0.343737,0.315953,0.281716,0.223173,0.151125,0.091657 --tutorProt true"
for tag in old new; do
  D=target/release; [ $tag = new ] && D=target_chain/release
  $D/optimize.exe stats --deck $L --weights 1,1,0.1 --keepProt 1000 --resist research/20_adversarial/pods_otacost/scn_3farm_removal.json --threads 8 --games 20000 --seed 101 --dump $T/id_$tag.bin --json $T/id_$tag.json $O > /dev/null 2>&1
  $D/run.exe --deck $L --keepProt 1000 --kinds 1 --trace 600 --seed 20261217 --threads 4 $O > $T/id_trace_$tag.txt 2>/dev/null
done
for f in id_X.bin id_X.json id_trace_X.txt; do
  a=$T/${f/X/old}; b=$T/${f/X/new}
  if cmp -s $a $b; then echo "identical: $f ($(wc -c < $a) bytes)"; else echo "DIFFERENT: $f"; fi
done

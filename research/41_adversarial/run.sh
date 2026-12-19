#!/bin/bash
# research/41_adversarial: stress the main list and today's swaps without new games. The quick runs of research/37-40 are
# rescored from their game dumps with the opponents' high- and low-interaction tables (scn_<pod>_qhigh / _qlow: the 90th /
# 10th percentile of the tournament lists' interaction), then rated; and rated with the opponents' race before our turn.
cd "$(dirname "$0")/../.."
SRC=research/37_focus/runs_quick/quick; P=research/30_engine_fixes/pods; A=after/target/release/rogsim-after.exe
C=research/21_exploration/cycle,research/28_field/cycle
LABELS="A M M_swanflare_ricovents M2_depl4"
e="--powderLondon true --tutorProt true --splitKinds true --wordExtra true --caverns0 true --typed true --symGift 0.5"
for v in qhigh qlow; do
  for l in $LABELS; do
    D=research/41_adversarial/runs_$v/quick/$l; mkdir -p $D
    cp $SRC/$l/convg_*.json $SRC/$l/list.txt $SRC/$l/necro_cap.txt $SRC/$l/staff_model.txt $SRC/$l/stats_3farm_101.json $D/
    cp $SRC/$l/dump_3farm_101.bin* $D/ 2>/dev/null
    for pod in 3farm_removal 2farm_removal field_removal field_removal_x; do
      target/release/optimize.exe rescore --from $SRC/$l/dump_3farm_removal_101.bin --deck $SRC/$l/list.txt --weights 1,1,0.1 \
        --resist $P/scn_${pod}_$v.json --seed 101 --dump $D/dump_${pod}_101.bin --json $D/stats_${pod}_101.json $e >/dev/null 2>&1 || echo "rescore failed $v $l $pod"
    done
  done
  echo "== opponents' interaction: $v"
  $A rate quick $LABELS --runs-dir research/41_adversarial/runs_$v --necro-cycle $C 2>&1 | grep -v "^convert"
  $A rate quick --diff M2_depl4 A M2_depl4 M_swanflare_ricovents M_swanflare_ricovents M M A --runs-dir research/41_adversarial/runs_$v --necro-cycle $C 2>&1 | grep -v "^convert"
done
echo "== the opponents' race before our turn"
$A rate quick --diff M2_depl4 A M2_depl4 M_swanflare_ricovents M_swanflare_ricovents M M A --runs-dir research/37_focus/runs_quick --necro-cycle $C --race-before $C 2>&1 | grep -v "^convert"

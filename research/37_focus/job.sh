#!/bin/bash
# research/37_focus: one run at rough (default) or quick size with every standard switch. usage: job.sh <label> <list> [extra engine options]
# SIZE=quick for a confirmation (100k games, 5 traces). Win weights: ww_P7a_3farm_removal (the Poly-Reanimator family).
cd "$(dirname "$0")/../.."
D=research/37_focus; label=$1; list=$2; shift 2
ww=research/25_win_weights/ww_P7a_3farm_removal.json
if [ "${SIZE:-rough}" = rough ]; then export RUNS=$D/runs STATS_GAMES=20000 TRACE_N=2; else export RUNS=$D/runs_quick; fi
export THREADS=${THREADS:-5} TTHREADS=${TTHREADS:-3}
e="--tutorProt true --splitKinds true --wordExtra true --caverns0 true"
M=$(${OPT:-target/release/optimize.exe} mull --deck $list --keepProt 1000 --powderLondon true --winWeights $ww --mullHands 8000 --threads $THREADS $e "$@" 2>/dev/null)
python $D/pipe37.py quick $label $list --winWeights $ww --mullValues $M "$@" > $D/logs/$label.out 2>&1
echo "$(grep "^$label " $D/logs/$label.out || echo "$label FAILED")"

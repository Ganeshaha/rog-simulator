#!/bin/bash
# Glue: one quick-size research/30 confirmation run (100k stats games, 5 trace seeds; results in runs/quick). usage: job30.sh "<env assignments or ->" <label> <list> <ww> [extra]
cd "$(dirname "$0")/../.."
D=research/30_engine_fixes
envs=$1; label=$2; list=$3; ww=$4; shift 4
[ "$envs" != "-" ] && export ${envs//,/ }
export RUNS=$D/runs THREADS=6 TTHREADS=2
e="--tutorProt true --splitKinds true --wordExtra true"; [ "$ENGINE30" = "0" ] && e=""
M=$(target/release/optimize.exe mull --deck $list --keepProt 1000 --powderLondon true --winWeights $ww --mullHands 8000 --threads 6 $e "$@" 2>/dev/null)
python $D/pipe30.py quick $label $list --winWeights $ww --mullValues $M "$@" > $D/logs/q_$label.out 2>&1
echo "$(date +%H:%M) $(grep "^$label " $D/logs/q_$label.out || echo "$label FAILED")"

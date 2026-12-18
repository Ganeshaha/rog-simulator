#!/bin/bash
# Glue: a quick run (research/21's pipe.py quick: 1 stats seed, 5 trace seeds) under the mulligans by V, thresholds simulated
# for the list first. usage: quick.sh <label> <list> <ww file> [extra engine options]
cd "$(dirname "$0")/../.."
export RUNS=${RUNS:-research/21_exploration/runs} SUMMARY=0
label=$1; list=$2; ww=$3; shift 3
M=$(${OPT:-target/release/optimize.exe} mull --deck $list --keepProt 1000 --powderLondon true --winWeights $ww --mullHands 8000 "$@" 2>/dev/null)
echo "$label mullValues $M"
python research/21_exploration/pipe.py quick $label $list --winWeights $ww --mullValues $M "$@"

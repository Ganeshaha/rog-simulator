#!/bin/bash
# Glue (research/28 run.sh with the research/30 engine fixes): the list's mulligan thresholds are simulated first with the
# same engine options, then pipe30.py runs.
# usage: run30.sh <quick|full> <label> <list> <ww file> [extra engine options]
cd "$(dirname "$0")/../.."
mode=$1; label=$2; list=$3; ww=$4; shift 4
E30="--tutorProt true --splitKinds true --wordExtra true"
[ "$ENGINE30" = "0" ] && E30=""
M=$(target/release/optimize.exe mull --deck $list --keepProt 1000 --powderLondon true --winWeights $ww --mullHands 8000 $E30 "$@" 2>/dev/null)
echo "$label mullValues $M"
python research/30_engine_fixes/pipe30.py $mode $label $list --winWeights $ww --mullValues $M "$@"

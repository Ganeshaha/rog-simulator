#!/bin/bash
# Glue (research/25's run.sh with this folder's paths): a full run paired with research/21_exploration (same seeds, same runs
# folder), the thresholds simulated for the list first.
# usage: run.sh <label> <list> <ww file> [extra engine options]
cd "$(dirname "$0")/../.."
export RUNS=research/21_exploration/runs
label=$1; list=$2; ww=$3; shift 3
M=$(target/release/optimize.exe mull --deck $list --keepProt 1000 --powderLondon true --winWeights $ww --mullHands 8000 "$@" 2>/dev/null)
echo "$label mullValues $M"
python research/21_exploration/pipe.py full $label $list --winWeights $ww --mullValues $M "$@"

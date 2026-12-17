#!/bin/sh
# Policy variants. Usage: sh cli/run_all.sh [games] > results/variants.txt
cd "$(dirname "$0")/.." || exit 1
G=${1:-4000}
cargo build --release --quiet --bin run || exit 1
RUN=./target/release/run
echo "##### Mulligan for turn 1: keep only a guaranteed turn-1 attempt (down to 3 cards)"; $RUN --games $G --keepTurn 1
echo; echo "##### Mulligan for turn 3: a guaranteed attempt by turn 3 is already a keep"; $RUN --games $G --keepTurn 3
echo; echo "##### Never mulligan below 4 cards"; $RUN --games $G --floor 4
echo; echo "##### Never mulligan below 5 cards"; $RUN --games $G --floor 5
echo; echo "##### No mulligans: every opening seven is kept"; $RUN --games $G --noMull

#!/bin/bash
# Glue: research/28 full runs, second batch: Tainted Pact for Steam Vents plus Flare for Luxury Suite / Proteus Staff, and
# Steam Vents for a held Tainted Pact (stand-in Yawgmoth's Will) to split Pact's value before and after Griselbrand.
cd "$(dirname "$0")/../.."
D=research/28_field; WP=research/25_win_weights/ww_P7a_3farm_removal.json
for l in CPb CPd HPa; do $D/run.sh F28_$l $D/lists/$l.txt $WP > $D/F28_$l.out 2>&1; date; done
echo full2 done

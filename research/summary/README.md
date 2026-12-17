# Every stage's list on the same games

`lists.sh` plays the list each stage ended with on the same 100,000 games (seed 777001) with the measure of
`../11_resolve_search`, and writes one result per list to `lists/`. `tools/build_findings.js` collects these and the
results of the other folders into `gui/findings.json`, which the deck lab shows on its first page.

Run from the repository root, after `cargo build --release`: `bash research/summary/lists.sh 20` (the number is the
thread count), then `node tools/build_findings.js`.

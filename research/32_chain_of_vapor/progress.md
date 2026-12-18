# research/32_chain_of_vapor: progress log

- 2026-12-18 12:20 Start. Read CONTEXT.md, tools/README.md, research/31 protocol, research/30 progress. research/30 still running
  (optimize.exe in tasklist), so everything is built into target_chain / target_chain_after; target/release untouched.
- 12:31 Engine: kind CHAIN (id 206, appended) in tools/kinds.js ('Chain of Vapor' in NAME2KEY, KEEP_PRI 40, last in WANY_ORDER /
  WIS_ORDER), tables.rs regenerated. src/sim/expand.rs: `chain_yield` (net mana of bouncing a tapped permanent and recasting it),
  `chain_land_worth`, the CHAIN case (bounce the best 1..k targets, k <= 4 and <= 1 + tapped lands, only when the total nets
  mana). src/sim/deck.rs: game-log line for it.
- 12:40 Identity (identity.sh): TPa, optimize stats dump + json (20k, seed 101) and run trace (600 games): byte-identical to
  target/release. Root suite 68 passed (tests/test_chain32.rs: 4 new).
- 12:50 after/: `chain_on_rocks` (tapped Vault / Sol Ring / Monolith in the attempt's state line), `mana_c` / `wins_xc` used by
  sample_core; Rules::chain is None unless the trace lists the card. after/ suite 52 passed (tests/chain32.rs: 2 new).
- 12:55 GUI: server.js KEY_NOTE CHAIN; index.html 'Rituals' group. lab.rs role_of already gives "mana" (no change needed).
- 12:57 Variant lists (all pass mk.py --check): rain, staff, trap, land (Luxury Suite). Sanity trace: Chain cast in 3 of 2000
  games. Coordinator: rough screens first (research/rough/rough.sh), quick only for the best one or two. Rough runs started.
- 13:20 Rough screens done (rough_rate.txt, rough_diff.txt). R32_base is byte-identical to research/rough's R_TPa (every stats,
  dump and conversion file). All four Chain variants lose to the base by 0.17-0.36 (field); Luxury Suite -> Chain is the
  closest (-0.18 +/- 0.07 field). Quick test started for that one plus Q32_base (run_quick.sh); traces for the usage tally
  (run_traces.sh, tally.py).
- 13:10 Quick test (run_quick.sh): Q32_base equals Q30_TPa_tutorprot in all 18 files; Luxury Suite -> Chain -0.25 +/- 0.04 field,
  -0.22 +/- 0.03 3farm_removal. After-model value (rain traces, Chain read as a blank via --standin): 80.98 -> 81.17 on-the-spot.
- 13:35 Usage tally (tally.txt): Chain cast in 0.10-0.12% of games, nets 1.1-1.2 mana a cast. README, CONTEXT.md section 16
  written. Verdict: keep it out (as a mana card); interaction use not modelled.

2026-12-18 03:12 started adversarial review of research/18_overnight; read CONTEXT, 18 README/progress, after/src necro.rs rules.rs rate.rs
2026-12-18 03:20 engine fixes: Otawara channel cost gate (after/src/pod.rs, scenarios --otawara-cost), class 12 for the other reanimation spells (optimize.rs, pod.rs); tables research/20_adversarial/pods_otacost; tests pass. Rescored research/18 full runs: N3 28.72->29.73, P2 27.13->28.31, P0 26.27->27.57 (main pod). Starting quick queue q1.
2026-12-18 03:20 quick N3_check done (exit 0)
2026-12-18 03:21 quick N3_L2a done (exit 0)
2026-12-18 03:21 quick N3_L4 done (exit 0)
2026-12-18 03:22 quick N3_L6 done (exit 0)
2026-12-18 03:22 quick N3_animate_citadel done (exit 0)
2026-12-18 03:23 quick N3_bauble_citadel done (exit 0)
2026-12-18 03:24 quick N3_goryo_citadel done (exit 0)
2026-12-18 03:24 quick N3_goryo_springs done (exit 0)
2026-12-18 03:25 quick N3_plunge_citadel done (exit 0)
2026-12-18 03:25 quick N3_probe_citadel done (exit 0)
2026-12-18 03:26 quick N3_rean_goryo done (exit 0)
2026-12-18 03:26 quick N3_swan_citadel done (exit 0)
2026-12-18 03:27 quick N3_verge_citadel done (exit 0)
2026-12-18 03:28 quick P2_goryo_reef done (exit 0)
2026-12-18 03:29 quick P3 done (exit 0)
2026-12-18 03:29 q1 results: land count N3 -2/-4/-6 lands = -0.05/-0.24/-0.72 (main); single swaps for Tarnished Citadel all within noise (B/R land +0.04, Swan Song -0.02, Bauble -0.04, Plunge -0.09, Probe -0.11); Goryo's/Animate Dead for Citadel +0.11+/-0.06; Reanimate->Goryo's now -0.23 (was -0.87: class bug); P2 Shivan Reef->Goryo's +0.14+/-0.02. Starting q2.
2026-12-18 03:30 quick N3_goryo_lux done (exit 0)
2026-12-18 03:30 quick N3_goryo_dispel done (exit 0)
2026-12-18 03:31 quick N3_goryo_flus done (exit 0)
2026-12-18 03:31 quick N3_goryo_anim done (exit 0)
2026-12-18 03:32 quick N3_buried_citadel done (exit 0)
2026-12-18 03:32 quick N3_exhume_citadel done (exit 0)
2026-12-18 03:32 quick N3_necromancy_citadel done (exit 0)
2026-12-18 03:35 quick N3_exhume_citadel done (exit 0)
2026-12-18 03:35 quick N3_necromancy_citadel done (exit 0)
2026-12-18 03:36 q2: third reanimation spell now positive after the class fix: Exhume for Citadel +0.16+/-0.04, Goryo's for Flusterstorm +0.12+/-0.04, for Luxury Suite +0.11+/-0.04, Goryo+Animate +0.18+/-0.07; Buried Alive extra -0.14. Fixed after/ trace reader: LED-discard reanimation lines were dropped (Exhume could not be converted). Starting q4 (combinations).
2026-12-18 03:36 quick N4a done (exit 0)
2026-12-18 03:37 quick N4b done (exit 0)
2026-12-18 03:37 quick N4c done (exit 0)
2026-12-18 03:38 quick N4d done (exit 0)
2026-12-18 03:38 quick P4a done (exit 0)
2026-12-18 03:39 q4: N4a (N3: Tarnished Citadel->Exhume, Flusterstorm->Goryo's Vengeance) +0.23+/-0.03 main, +0.24 2farm, -0.01 3farm; N4c +0.26; P4a (P2 + Goryo's, Exhume) +0.29 vs P2. Starting full runs N4a, P4a, N4c.
2026-12-18 03:40 full N4a done (exit 0)
2026-12-18 03:42 full P4a done (exit 0)
2026-12-18 03:43 full N4c done (exit 0)
2026-12-18 03:47 full results (pods_otacost, Necro x1): N4a 29.99 (+0.26+/-0.03 vs N3 29.73; 2farm +0.27, 3farm +0.02), N4c 30.00 (+0.27, 3farm -0.10), P4a 28.62 (+0.31 vs P2 28.31). x0.65: N4a 28.53, P4a 28.62; P4a-N4a break-even Necro factor ~0.67.
2026-12-18 03:49 Necro model sensitivity (N3, 53,190 samples): dig 2/4/6/8/12/16/20 -> Nmod 0.467/0.502/0.522/0.527/0.492/0.387/0.246; main-phase win +0.005. Model pessimisms small; my factor estimate ~0.73 (0.57-0.87). Root and after cargo test --release pass.
2026-12-18 03:52 saved decks/custom/poly_rog_reviewed.txt (N4a; matches simulated list, mk.py --check OK); README.md written. Done.

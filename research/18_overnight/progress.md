2026-12-17 23:57 started; waiting for research/17_audit_fixes/README.md
2026-12-18 00:02 owner clarification received: rank by 3farm_removal win rate; other pods as checks; tie-break on lower variance (resolved by T2-3, fewer deep mulligans, less risky-line dependence)
2026-12-18 00:48 fixes README present and 5 quiet minutes: starting. Verifying Necropotence fixes in after/src/necro.rs
2026-12-18 00:51 Necro fixes verified (life to lands, LED exile, FF one-shot rituals/Petal/Rain/Vault/Monolith, Rain lands only, one body). FIXED: Pact debt now due in the big turn's upkeep (both Borne and FF lines), tests updated/added (after/tests/audit17_api.rs, overnight18.rs). Added optimize rescore (score a dump against another pod table; checked byte-identical).
2026-12-18 01:05 quick N0_norain done
2026-12-18 01:06 quick P0_norain done
2026-12-18 01:07 quick N0_amulet done
2026-12-18 01:07 quick N0_nomantle done
2026-12-18 01:09 owner ruling: --powderLondon true for every measurement. Stopped the queue; earlier runs (default Powder) moved to old_noLondon/ (not used for conclusions). Restarting everything with --powderLondon true.
2026-12-18 01:09 quick N0 done
2026-12-18 01:11 quick P0 done
2026-12-18 01:11 quick N0_norain done
2026-12-18 01:12 quick P0_norain done
2026-12-18 01:13 quick N0_amulet done
2026-12-18 01:14 quick N0_nomantle done
2026-12-18 01:15 quick P0_nomantle done
2026-12-18 01:16 quick P0_noamulet done
2026-12-18 01:17 quick P0_noboth done
2026-12-18 01:18 quick N0_nochaos done
2026-12-18 01:18 quick N0_nolukka done
2026-12-18 01:19 quick N0_no5 done
2026-12-18 01:20 quick N0_nodiv done
2026-12-18 01:21 quick P0_nochaos done
2026-12-18 01:22 quick P0_nolukka done
2026-12-18 01:24 quick P0_no5 done
2026-12-18 01:25 Proteus Staff correction: warned-Staff model built in Rust (after/src/pod.rs tables staff_warned / _low / _high in research/18_overnight/pods; optimize --staffWarned, default central; test staff_warned_table). --staffWarned false reproduces the research/17 dumps byte for byte. pipe.py now uses research/18_overnight/pods; restaff.py rescored the finished quick runs (old model kept in runs_staff/old, sensitivity in runs_staff/low and high).
2026-12-18 01:25 Staff effect, quick, main pod: P0 28.88 (old) -> 28.14 central (low 28.32, high 28.00); 3farm 36.53 -> 35.33. N0 has no Staff: unchanged 29.91. N0 - P0 main: +1.04 (old) -> +1.78 (central).
2026-12-18 01:25 Staff same-turn check (P0 trace, 6,000 games): 143 attempts with the Staff already in play (2.4% of games); 2 of them had 6+ mana on the attempt turn (could have cast and activated in one turn). Noted, not modelled.
2026-12-18 01:25 quick P0_nodiv done
2026-12-18 01:26 quick N_staff_rain done
2026-12-18 01:26 quick N_staff_swan done
2026-12-18 01:27 quick N_staff_flus done
2026-12-18 01:27 quick N_staff_grave done
2026-12-18 01:28 quick N_staff_intent done
2026-12-18 01:29 quick N_glimmer_rain done
2026-12-18 01:29 quick N_needle_rain done
2026-12-18 01:30 quick N_signet_rain done
2026-12-18 01:30 quick N_needle_swan done
2026-12-18 01:31 quick N_ndom_rain done
2026-12-18 01:32 quick N_rean done
2026-12-18 01:33 quick P_glimmer_rain done
2026-12-18 01:34 quick P_canal_rain done
2026-12-18 01:35 quick P_river_rain done
2026-12-18 01:36 quick P_glimmer_pact done
2026-12-18 01:38 quick P_pactheld done
2026-12-18 01:38 Coordinator note (research/19_web): Otawara, Soaring City (45/48 Blue Farm lists; channel {1}{U} with Tymna + Kraum) was not counted as removal in the pod tables. Added in Rust (after/src/pod.rs, scenarios --otawara): a paid creature/artifact bounce, counted while still in hand (another land for every land drop so far); in the removal classes (removal pods) and as a Staff answer (all pods). New tables: research/18_overnight/pods_ota (pipe.py default now). Without --otawara the tables are byte-identical to research/18_overnight/pods.
2026-12-18 01:38 Staff answer share per Blue Farm opponent, our turn 2 / 3, 3farm_removal: answer card 0.217 / 0.306 -> 0.290 / 0.371 with Otawara; answer card or a tutor 0.668 / 0.761 -> 0.701 / 0.786.
2026-12-18 01:38 Otawara effect, quick, main pod: N0 29.91 -> 28.40 (-1.51); P0 28.14 -> 26.26 (-1.88); 3farm unchanged for lists without a Staff. N0 - P0 main: +1.78 -> +2.14. All finished runs rescored (restaff.py); the earlier models kept in runs_staff/old (research/17) and runs_staff/noota.
2026-12-18 01:39 quick P_canal_wish done
2026-12-18 01:40 quick P_canal_strike done
2026-12-18 01:41 quick P_canal_amulet done
2026-12-18 01:42 quick P_glimmer_swan done
2026-12-18 01:44 quick P_canal_opal done
2026-12-18 01:44 quick P_adn_rain done
2026-12-18 01:45 quick P_pierce_rain done
2026-12-18 01:46 quick P_rean done
2026-12-18 01:47 quick P_rean2 done
2026-12-18 01:49 quick P0_nostaff done
2026-12-18 01:49 quick N_nodep_a done
2026-12-18 01:50 quick N_nodep_b done
2026-12-18 01:51 quick N_nodep_c done
2026-12-18 01:51 quick N_nodep_d done
2026-12-18 01:53 quick P_nodep_a done
2026-12-18 01:54 quick P_nodep_b done
2026-12-18 01:55 quick N_adn_rain done
2026-12-18 01:55 quick N_grimtut_rain done
2026-12-18 01:58 Necropotence model fix (after/src/necro.rs, Config.necro_cap, default on; tests in after/tests/overnight18.rs): Final Fortune is cast in the big turn's end step when the Necropotence cards arrive, so the cleanup step (rule 514.1) discards down to seven before the extra turn. The model let the extra turn use every card drawn. The hand kept: Breach, Brain Freeze, a finisher, LED, then rituals or tutors (the better of two orders). N0 trace: Necropotence wins 56.2% -> 49.6% of samples. All Necropotence runs re-traced (same seeds, same games) and re-converted (reconv.py; before in runs_staff/nocap).
2026-12-18 01:58 Also added: Config.dominance (convert --dominance) for Necrodominance: hand size 5 and no Breach loop (its replacement exiles everything bound for our graveyard). N0 trace read as if the card were Necrodominance: 18.0% wins (vs 49.6%). The engine (src/) maps Necrodominance to the Necropotence kind, so N_ndom_rain's raw number overstates it.
2026-12-18 01:58 Quick, main model (Otawara, warned Staff, hand cap), main pod: N0 27.73, P0 26.26 (N0 - P0 +1.47 +/- 0.06; 2farm +0.96; 3farm -0.25 +/- 0.08).
2026-12-18 01:59 quick N_rean_b done
2026-12-18 02:00 quick N_rean_c done
2026-12-18 02:00 quick N_rean_d done
2026-12-18 02:01 quick N_rean_needle done
2026-12-18 02:01 quick N_rean_animate done
2026-12-18 02:02 quick N_rean_buried done
2026-12-18 02:02 quick N_rean_watery done
2026-12-18 02:03 quick P_rean2_animate done
2026-12-18 02:04 quick P_rean2_rain done
2026-12-18 02:05 quick N2 done
2026-12-18 02:05 quick P2 done
2026-12-18 02:06 quick N2_flus_needle done
2026-12-18 02:06 quick N2_river_needle done
2026-12-18 02:07 quick N2_foot_needle done
2026-12-18 02:07 quick N2_intent_needle done
2026-12-18 02:08 quick N2_dispel_needle done
2026-12-18 02:08 quick N2_shoal done
2026-12-18 02:09 quick N2_river_glim done
2026-12-18 02:09 quick P2_adn done
2026-12-18 02:10 quick P2_staff done
2026-12-18 02:11 quick N2_nodep_a done
2026-12-18 02:12 quick N2_nodep_b done
2026-12-18 02:13 quick N2_nodep_c done
2026-12-18 02:12 Quick screens done (q3-q7). Reanimation (Entomb + Reanimate) is the one clear gain: N_rean +0.77 +/- 0.03 main. Rain of Filth back for Watery Grave: N2 = N0 with Rain of Filth kept, Swan Song -> Reanimate, Watery Grave -> Entomb: +0.96 over N0 main. Necrodominance loses once read as Necrodominance (-0.2 to -1.6). Disrupting Shoal +0.22 but the engine plays it as a Force-like free counter (no matching mana value check): not adopted. Starting full runs: N2, N0, P0, P2, N2_nodep_a, N2_river_needle.
2026-12-18 02:14 full N2 done
2026-12-18 02:16 full N0 done
2026-12-18 02:19 full P0 done
2026-12-18 02:20 full P2 done
2026-12-18 02:22 full N2_nodep_a done
2026-12-18 02:23 full N2_river_needle done
2026-12-18 02:25 Full runs (400,000 games, 4 seeds; traces 10 x 4,000), main pod, Necropotence x1: N2 28.66, N2_river_needle 28.72 (+0.06 +/- 0.01), N0 27.68, P2 27.13, P0 26.27, N2_nodep_a 28.48. At x0.65: N2 27.04, P2 27.13 (+0.08 +/- 0.04: tied in the main pod, P2 ahead in the other two).
2026-12-18 02:25 N3 = N2_river_needle. Starting a London-Powder cut screen of N3 (optimize cuts, score with pods_ota, --stop) to look for more swaps.
2026-12-18 02:28 quick N3 done
2026-12-18 02:28 quick N3_burnt_blank done
2026-12-18 02:29 quick N3_burnt_swan done
2026-12-18 02:29 quick N3_burnt_glim done
2026-12-18 02:30 quick N3_burnt_vents done
2026-12-18 02:31 quick N3_burnt_signet done
2026-12-18 02:31 quick N3_burnt_dark done
2026-12-18 02:32 quick N3_pyretic_swan done
2026-12-18 02:32 quick N3_monolith_swan done
2026-12-18 02:33 quick N3_springs_swan done
2026-12-18 02:34 quick N3_springs_goryo done
2026-12-18 02:35 quick N3_burnt_goryo done
2026-12-18 02:35 quick N3_springs_necromancy done
2026-12-18 02:36 quick N3_springs_ldv done
2026-12-18 02:37 quick N3_springs_snap done
2026-12-18 02:37 quick N3_springs_infernal done
2026-12-18 02:38 quick N3_entomb_goryo done
2026-12-18 02:44 Creative tests on N3 (Goryo's Vengeance, Necromancy, Lim-Dul's Vault, Snap, Infernal Tutor; Burnt Offering and other weak slots) all lose by win rate. Burnt Offering is worth +0.32 over a blank by win rate although the score screen gave +0.01 (its value is after the attempt). Starting a win-rate cut screen of N3: each of the 62 cards outside the core -> blank (quick).
2026-12-18 02:40 quick C_An_Offer_You_Can_t_Refuse done
2026-12-18 02:40 quick C_Arid_Mesa done
2026-12-18 02:40 quick C_Badlands done
2026-12-18 02:40 quick C_Beseech_the_Mirror done
2026-12-18 02:40 quick C_Blackcleave_Cliffs done
2026-12-18 02:40 quick C_Blood_Crypt done
2026-12-18 02:40 quick C_Bloodstained_Mire done
2026-12-18 02:40 quick C_Crystal_Vein done
2026-12-18 02:40 quick C_Daze done
2026-12-18 02:40 quick C_Defense_Grid done
2026-12-18 02:40 quick C_Deflecting_Swat done
2026-12-18 02:40 quick C_Demonic_Tutor done
2026-12-18 02:40 quick C_Desperate_Ritual done
2026-12-18 02:40 quick C_Diabolic_Intent done
2026-12-18 02:40 quick C_Ebon_Stronghold done
2026-12-18 02:40 quick C_Sandstone_Needle done
2026-12-18 02:40 quick C_Fierce_Guardianship done
2026-12-18 02:40 quick C_Flooded_Strand done
2026-12-18 02:40 quick C_Flusterstorm done
2026-12-18 02:40 quick C_Force_of_Will done
2026-12-18 02:40 quick C_Grim_Monolith done
2026-12-18 02:40 quick C_Imperial_Seal done
2026-12-18 02:40 quick C_Jeska_s_Will done
2026-12-18 02:40 quick C_Luxury_Suite done
2026-12-18 02:40 quick C_Marsh_Flats done
2026-12-18 02:40 quick C_Mental_Misstep done
2026-12-18 02:40 quick C_Burnt_Offering done
2026-12-18 02:40 quick C_Misdirection done
2026-12-18 02:40 quick C_Misty_Rainforest done
2026-12-18 02:40 quick C_Dispel done
2026-12-18 02:40 quick C_Mystical_Tutor done
2026-12-18 02:40 quick C_Pact_of_Negation done
2026-12-18 02:40 quick C_Paradise_Mantle done
2026-12-18 02:40 quick C_Peat_Bog done
2026-12-18 02:40 quick C_Personal_Tutor done
2026-12-18 02:40 quick C_Phyrexian_Tower done
2026-12-18 02:40 quick C_Polluted_Delta done
2026-12-18 02:40 quick C_Pyretic_Ritual done
2026-12-18 02:40 quick C_Pyroblast done
2026-12-18 02:40 quick C_Entomb done
2026-12-18 02:40 quick C_Gamble done
2026-12-18 02:40 quick C_Red_Elemental_Blast done
2026-12-18 02:40 quick C_Redirect_Lightning done
2026-12-18 02:40 quick C_Ricochet_Trap done
2026-12-18 02:40 quick C_Rite_of_Flame done
2026-12-18 02:40 quick C_Scalding_Tarn done
2026-12-18 02:40 quick C_Scheming_Symmetry done
2026-12-18 02:40 quick C_Seething_Song done
2026-12-18 02:40 quick C_Serum_Powder done
2026-12-18 02:40 quick C_Springleaf_Drum done
2026-12-18 02:40 quick C_Sulfurous_Springs done
2026-12-18 02:40 quick C_Reanimate done
2026-12-18 02:40 quick C_Tarnished_Citadel done
2026-12-18 02:40 quick C_Thran_Quarry done
2026-12-18 02:40 quick C_Mox_Opal done
2026-12-18 02:40 quick C_Underground_Sea done
2026-12-18 02:40 quick C_Vampiric_Tutor done
2026-12-18 02:40 quick C_Verdant_Catacombs done
2026-12-18 02:40 quick C_Volcanic_Island done
2026-12-18 02:40 quick C_Rain_of_Filth done
2026-12-18 02:40 quick C_Wishclaw_Talisman done
2026-12-18 02:40 quick C_Wooded_Foothills done
2026-12-18 02:41 quick C_An_Offer_You_Can_t_Refuse done
2026-12-18 02:41 quick C_Arid_Mesa done
2026-12-18 02:41 quick C_Badlands done
2026-12-18 02:41 quick C_Beseech_the_Mirror done
2026-12-18 02:41 quick C_Blackcleave_Cliffs done
2026-12-18 02:41 quick C_Blood_Crypt done
2026-12-18 02:41 quick C_Bloodstained_Mire done
2026-12-18 02:41 quick C_Crystal_Vein done
2026-12-18 02:41 quick C_Daze done
2026-12-18 02:41 quick C_Defense_Grid done
2026-12-18 02:41 quick C_Deflecting_Swat done
2026-12-18 02:41 quick C_Demonic_Tutor done
2026-12-18 02:41 quick C_Desperate_Ritual done
2026-12-18 02:41 quick C_Diabolic_Intent done
2026-12-18 02:41 quick C_Ebon_Stronghold done
2026-12-18 02:41 quick C_Sandstone_Needle done
2026-12-18 02:41 quick C_Fierce_Guardianship done
2026-12-18 02:41 quick C_Flooded_Strand done
2026-12-18 02:41 quick C_Flusterstorm done
2026-12-18 02:41 quick C_Force_of_Will done
2026-12-18 02:41 quick C_Grim_Monolith done
2026-12-18 02:41 quick C_Imperial_Seal done
2026-12-18 02:41 quick C_Jeska_s_Will done
2026-12-18 02:41 quick C_Luxury_Suite done
2026-12-18 02:41 quick C_Marsh_Flats done
2026-12-18 02:41 quick C_Mental_Misstep done
2026-12-18 02:41 quick C_Burnt_Offering done
2026-12-18 02:41 quick C_Misdirection done
2026-12-18 02:41 quick C_Misty_Rainforest done
2026-12-18 02:41 quick C_Dispel done
2026-12-18 02:41 quick C_Mystical_Tutor done
2026-12-18 02:41 quick C_Pact_of_Negation done
2026-12-18 02:41 quick C_Paradise_Mantle done
2026-12-18 02:41 quick C_Peat_Bog done
2026-12-18 02:41 quick C_Personal_Tutor done
2026-12-18 02:41 quick C_Phyrexian_Tower done
2026-12-18 02:41 quick C_Polluted_Delta done
2026-12-18 02:41 quick C_Pyretic_Ritual done
2026-12-18 02:41 quick C_Pyroblast done
2026-12-18 02:41 quick C_Entomb done
2026-12-18 02:41 quick C_Gamble done
2026-12-18 02:41 quick C_Red_Elemental_Blast done
2026-12-18 02:41 quick C_Redirect_Lightning done
2026-12-18 02:41 quick C_Ricochet_Trap done
2026-12-18 02:41 quick C_Rite_of_Flame done
2026-12-18 02:41 quick C_Scalding_Tarn done
2026-12-18 02:41 quick C_Scheming_Symmetry done
2026-12-18 02:41 quick C_Seething_Song done
2026-12-18 02:41 quick C_Serum_Powder done
2026-12-18 02:41 quick C_Springleaf_Drum done
2026-12-18 02:41 quick C_Sulfurous_Springs done
2026-12-18 02:41 quick C_Reanimate done
2026-12-18 02:41 quick C_Tarnished_Citadel done
2026-12-18 02:41 quick C_Thran_Quarry done
2026-12-18 02:41 quick C_Mox_Opal done
2026-12-18 02:41 quick C_Underground_Sea done
2026-12-18 02:41 quick C_Vampiric_Tutor done
2026-12-18 02:41 quick C_Verdant_Catacombs done
2026-12-18 02:41 quick C_Volcanic_Island done
2026-12-18 02:41 quick C_Rain_of_Filth done
2026-12-18 02:41 quick C_Wishclaw_Talisman done
2026-12-18 02:41 quick C_Wooded_Foothills done
2026-12-18 02:43 quick C_An_Offer_You_Can_t_Refuse done (exit 0)
2026-12-18 02:43 quick C_Arid_Mesa done (exit 0)
2026-12-18 02:43 quick C_Badlands done (exit 0)
2026-12-18 02:43 quick C_Beseech_the_Mirror done (exit 0)
2026-12-18 02:43 quick C_Blackcleave_Cliffs done (exit 0)
2026-12-18 02:43 quick C_Blood_Crypt done (exit 0)
2026-12-18 02:43 quick C_Bloodstained_Mire done (exit 0)
2026-12-18 02:43 quick C_Crystal_Vein done (exit 0)
2026-12-18 02:43 quick C_Daze done (exit 0)
2026-12-18 02:43 quick C_Defense_Grid done (exit 0)
2026-12-18 02:43 quick C_Deflecting_Swat done (exit 0)
2026-12-18 02:43 quick C_Demonic_Tutor done (exit 0)
2026-12-18 02:43 quick C_Desperate_Ritual done (exit 0)
2026-12-18 02:43 quick C_Diabolic_Intent done (exit 0)
2026-12-18 02:43 quick C_Ebon_Stronghold done (exit 0)
2026-12-18 02:43 quick C_Sandstone_Needle done (exit 0)
2026-12-18 02:43 quick C_Fierce_Guardianship done (exit 0)
2026-12-18 02:43 quick C_Flooded_Strand done (exit 0)
2026-12-18 02:43 quick C_Flusterstorm done (exit 0)
2026-12-18 02:43 quick C_Force_of_Will done (exit 0)
2026-12-18 02:43 quick C_Grim_Monolith done (exit 0)
2026-12-18 02:43 quick C_Imperial_Seal done (exit 0)
2026-12-18 02:43 quick C_Jeska_s_Will done (exit 0)
2026-12-18 02:43 quick C_Luxury_Suite done (exit 0)
2026-12-18 02:43 quick C_Marsh_Flats done (exit 0)
2026-12-18 02:43 quick C_Mental_Misstep done (exit 0)
2026-12-18 02:43 quick C_Burnt_Offering done (exit 0)
2026-12-18 02:43 quick C_Misdirection done (exit 0)
2026-12-18 02:43 quick C_Misty_Rainforest done (exit 0)
2026-12-18 02:43 quick C_Dispel done (exit 0)
2026-12-18 02:43 quick C_Mystical_Tutor done (exit 0)
2026-12-18 02:43 quick C_Pact_of_Negation done (exit 0)
2026-12-18 02:43 quick C_Paradise_Mantle done (exit 0)
2026-12-18 02:43 quick C_Peat_Bog done (exit 0)
2026-12-18 02:43 quick C_Personal_Tutor done (exit 0)
2026-12-18 02:43 quick C_Phyrexian_Tower done (exit 0)
2026-12-18 02:43 quick C_Polluted_Delta done (exit 0)
2026-12-18 02:43 quick C_Pyretic_Ritual done (exit 0)
2026-12-18 02:43 quick C_Pyroblast done (exit 0)
2026-12-18 02:43 quick C_Entomb done (exit 0)
2026-12-18 02:43 quick C_Gamble done (exit 0)
2026-12-18 02:43 quick C_Red_Elemental_Blast done (exit 0)
2026-12-18 02:43 quick C_Redirect_Lightning done (exit 0)
2026-12-18 02:43 quick C_Ricochet_Trap done (exit 0)
2026-12-18 02:43 quick C_Rite_of_Flame done (exit 0)
2026-12-18 02:43 quick C_Scalding_Tarn done (exit 0)
2026-12-18 02:43 quick C_Scheming_Symmetry done (exit 0)
2026-12-18 02:43 quick C_Seething_Song done (exit 0)
2026-12-18 02:43 quick C_Serum_Powder done (exit 0)
2026-12-18 02:43 quick C_Springleaf_Drum done (exit 0)
2026-12-18 02:43 quick C_Sulfurous_Springs done (exit 0)
2026-12-18 02:43 quick C_Reanimate done (exit 0)
2026-12-18 02:43 quick C_Tarnished_Citadel done (exit 0)
2026-12-18 02:43 quick C_Thran_Quarry done (exit 0)
2026-12-18 02:43 quick C_Mox_Opal done (exit 0)
2026-12-18 02:43 quick C_Underground_Sea done (exit 0)
2026-12-18 02:43 quick C_Vampiric_Tutor done (exit 0)
2026-12-18 02:43 quick C_Verdant_Catacombs done (exit 0)
2026-12-18 02:43 quick C_Volcanic_Island done (exit 0)
2026-12-18 02:43 quick C_Rain_of_Filth done (exit 0)
2026-12-18 02:43 quick C_Wishclaw_Talisman done (exit 0)
2026-12-18 02:43 quick C_Wooded_Foothills done (exit 0)
2026-12-18 02:48 The cut-screen queue file had Windows line ends (a \r in the list path): every run failed at once and was logged as done. Fixed (LF queue file, list.txt records rewritten); the cut screen restarted with queue2.sh (one log per run, exit code in progress.md).
2026-12-18 02:46 quick C_An_Offer_You_Can_t_Refuse done (exit 0)
2026-12-18 02:46 quick C_Arid_Mesa done (exit 0)
2026-12-18 02:46 quick C_Badlands done (exit 0)
2026-12-18 02:46 quick C_Beseech_the_Mirror done (exit 0)
2026-12-18 02:46 quick C_Blackcleave_Cliffs done (exit 0)
2026-12-18 02:46 quick C_Blood_Crypt done (exit 0)
2026-12-18 02:46 quick C_Bloodstained_Mire done (exit 0)
2026-12-18 02:46 quick C_Crystal_Vein done (exit 0)
2026-12-18 02:47 quick C_Daze done (exit 0)
2026-12-18 02:47 quick C_Defense_Grid done (exit 0)
2026-12-18 02:47 quick C_Deflecting_Swat done (exit 0)
2026-12-18 02:48 quick C_Demonic_Tutor done (exit 0)
2026-12-18 02:48 quick C_Desperate_Ritual done (exit 0)
2026-12-18 02:48 quick C_Diabolic_Intent done (exit 0)
2026-12-18 02:48 quick C_Ebon_Stronghold done (exit 0)
2026-12-18 02:49 quick C_Sandstone_Needle done (exit 0)
2026-12-18 02:49 quick C_Fierce_Guardianship done (exit 0)
2026-12-18 02:49 quick C_Flooded_Strand done (exit 0)
2026-12-18 02:50 quick C_Flusterstorm done (exit 0)
2026-12-18 02:50 quick C_Force_of_Will done (exit 0)
2026-12-18 02:50 quick C_Grim_Monolith done (exit 0)
2026-12-18 02:51 quick C_Imperial_Seal done (exit 0)
2026-12-18 02:51 quick C_Jeska_s_Will done (exit 0)
2026-12-18 02:51 quick C_Luxury_Suite done (exit 0)
2026-12-18 02:52 quick C_Marsh_Flats done (exit 0)
2026-12-18 02:52 quick C_Mental_Misstep done (exit 0)
2026-12-18 02:52 quick C_Burnt_Offering done (exit 0)
2026-12-18 02:53 quick C_Misdirection done (exit 0)
2026-12-18 02:53 quick C_Misty_Rainforest done (exit 0)
2026-12-18 02:53 quick C_Dispel done (exit 0)
2026-12-18 02:54 quick C_Mystical_Tutor done (exit 0)
2026-12-18 02:54 quick C_Pact_of_Negation done (exit 0)
2026-12-18 02:54 quick C_Paradise_Mantle done (exit 0)
2026-12-18 02:55 quick C_Peat_Bog done (exit 0)
2026-12-18 02:55 quick C_Personal_Tutor done (exit 0)
2026-12-18 02:55 quick C_Phyrexian_Tower done (exit 0)
2026-12-18 02:56 Deck files written (decks/custom/poly_rog_overnight_necro / _poly_only / _reanimator / _no_depletion, all pass mk.py --check). README drafted. Counter-liveness sensitivity (q x0.6 / x1.4) on the full runs: levels move about +/-5, order unchanged. Cut screen 36/62.
2026-12-18 02:56 quick C_Polluted_Delta done (exit 0)
2026-12-18 02:56 quick C_Pyretic_Ritual done (exit 0)
2026-12-18 02:56 quick C_Pyroblast done (exit 0)
2026-12-18 02:57 quick C_Entomb done (exit 0)
2026-12-18 02:57 quick C_Gamble done (exit 0)
2026-12-18 02:57 quick C_Red_Elemental_Blast done (exit 0)
2026-12-18 02:57 quick C_Redirect_Lightning done (exit 0)
2026-12-18 02:58 quick C_Ricochet_Trap done (exit 0)
2026-12-18 02:58 quick C_Rite_of_Flame done (exit 0)
2026-12-18 02:58 quick C_Scalding_Tarn done (exit 0)
2026-12-18 02:59 quick C_Scheming_Symmetry done (exit 0)
2026-12-18 02:59 quick C_Seething_Song done (exit 0)
2026-12-18 02:59 quick C_Serum_Powder done (exit 0)
2026-12-18 03:00 quick C_Springleaf_Drum done (exit 0)
2026-12-18 03:00 quick C_Sulfurous_Springs done (exit 0)
2026-12-18 03:00 quick C_Reanimate done (exit 0)
2026-12-18 03:01 quick C_Tarnished_Citadel done (exit 0)
2026-12-18 03:01 quick C_Thran_Quarry done (exit 0)
2026-12-18 03:01 quick C_Mox_Opal done (exit 0)
2026-12-18 03:02 quick C_Underground_Sea done (exit 0)
2026-12-18 03:02 quick C_Vampiric_Tutor done (exit 0)
2026-12-18 03:02 quick C_Verdant_Catacombs done (exit 0)
2026-12-18 03:03 quick C_Volcanic_Island done (exit 0)
2026-12-18 03:03 quick C_Rain_of_Filth done (exit 0)
2026-12-18 03:03 quick C_Wishclaw_Talisman done (exit 0)
2026-12-18 03:03 quick C_Wooded_Foothills done (exit 0)
2026-12-18 03:05 quick N3_citadel_signet done (exit 0)
2026-12-18 03:06 quick N3_flus_signet done (exit 0)
2026-12-18 03:06 quick N3_dispel_glim done (exit 0)
2026-12-18 03:07 quick N3_citadel_vents done (exit 0)
2026-12-18 03:08 Win-rate cut screen of N3 done: every card is worth something (Tarnished Citadel least, +0.16; Jeska's Will most, +1.28). Swaps into the weakest slots (Citadel, Dispel, Flusterstorm) are within noise. N3 is final. README appendix written.
2026-12-18 03:09 Done. Final checks: core cards present in both Necropotence deck files, no personal or absolute paths in the deliverables, tmp/ empty, large traces deleted. README summary is the final report.

# research/31: is Demonic Consultation still needed? (quick test, 2026-12-18)

Question (owner): after Griselbrand we should just win; why keep Demonic Consultation now that Tainted Pact is in?

Base: Poly-Reanimator + Tainted Pact (research/28_field/lists/TPa.txt; Consultation held, as the Peer into the Abyss stand-in).
Quick runs (research/28_field/quick.sh: same seeds as research/21_exploration/runs/quick/Q30_TPa_tutorprot), the
research/28 pod model plus `--tutorProt true`, rated with `--necro-cycle research/21_exploration/cycle,research/28_field/cycle`.
Lists in lists/ (all pass mk.py --check). run.sh, rate.txt.

| list | Griselbrand wins on the spot | stuck | short | field | 3farm_removal | 2farm_removal |
|---|---|---|---|---|---|---|
| Poly-Reanimator + Pact (base) | 82.4 | 14.3 | 3.2 | 49.13 | 34.11 | 45.47 |
| Consultation -> Steam Vents | 79.1 | 16.2 | 4.7 | 48.64 | 33.84 | 45.05 |
| Consultation -> Flusterstorm | 79.5 | 15.9 | 4.6 | 48.59 | 33.80 | 45.01 |
| Pact -> Steam Vents (= Poly-Reanimator) | 81.0 | 14.9 | 4.1 | 48.87 | 33.96 | 45.24 |

Paired differences, base minus variant (points): Consultation -> Vents +0.48 field / +0.26 3farm_removal / +0.42 2farm_removal
(+/- 0.03); -> Flusterstorm +0.53 / +0.30 / +0.46; Pact -> Vents +0.26 / +0.15 / +0.23 (+/- 0.05).

Finding: keep Consultation. It is worth about half a point, twice what Tainted Pact is worth, because it costs one mana: most
polymorphs leave no mana over, and Griselbrand's draws find one mana more often than two. Through the reanimation route
alone, on-the-spot wins drop 68.6 -> 62.9 without it. Flusterstorm in its place does not make up for it. Both cards stay.
Caveat: quick runs, the research/28 pod model; research/30's typed model was not used.

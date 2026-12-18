# research/23_consult_pact: Tainted Pact early, Demonic Consultation's slot, and the fair no-depletion number

2026-12-18, ~08:10. All runs are full size, paired with research/21's NF (the final list): `run.sh`, with
research/21_exploration/pipe.py and `RUNS=research/21_exploration/runs`. The lists here are NF's simulated list
(research/21_exploration/lists/NF.txt). In it, Peer into the Abyss stands in for a held Demonic Consultation and Yawgmoth's
Will for a held Tainted Pact.

Win rate %, Necropotence by the turn-cycle model (central), 3farm_removal / 2farm_removal / 3farm:

| Variant | Change from NF | Main pod | 2farm | 3farm | vs NF, main (cycle / flat x1 / harsh) | by T2 | spot |
|---|---|---|---|---|---|---|---|
| NF | (both held) | 29.27 | 39.12 | 34.68 | | 84.1 | 83.5 |
| NF_pact | Tainted Pact cast by the engine before the attempt | 29.21 | 39.04 | 34.61 | −0.06 ± 0.03 / −0.04 / −0.07 | 85.1 | 83.0 |
| NF_both | Consultation and Pact both cast by the engine | 28.69 | 38.23 | 33.89 | −0.58 ± 0.03 / −0.51 / −0.61 | 86.8 | 83.0 |
| NF_noc_swan | Consultation cut for Swan Song | 28.92 | 38.52 | 34.26 | −0.35 ± 0.01 / −0.50 / −0.28 | 84.1 | 81.0 |
| NF_noc_river | Consultation cut for Underground River | 28.88 | 38.56 | 34.25 | −0.39 ± 0.01 / −0.45 / −0.35 | 84.8 | 80.8 |
| ND_held | Peat Bog → Glimmervoid, Sandstone Needle → Underground River (both held) | 29.11 | 38.87 | 34.40 | −0.16 ± 0.02 / −0.16 / −0.15 | 83.8 | 83.1 |

Answers:

- **Tainted Pact before Griselbrand: a tie** (−0.06 ± 0.03). Cast early, it gives more attempts by turn 2 (85.1% against
  84.1%), and the engine's dig stops at any card that gives an equally good line, a polymorph included. The cost is a
  smaller Necropotence model (the exiled cards) and no Pact after Griselbrand. Either play is fine.
- **Demonic Consultation: keep it, and hold it.**
  - Cutting it costs 0.35 to 0.5. After Griselbrand it raises the on-the-spot win from about 81% to 83.5%: Praetor's
    Grasp for an opponent's Thassa's Oracle plus Consultation wins without Lion's Eye Diamond.
  - Casting it before the attempt costs about another 0.5. NF_both is −0.58; Pact's share of that is small.
- **No depletion lands:** −0.16 ± 0.02, not research/22's −0.73.

## Every version under the current model (08:30)

These are full runs paired with NF (research/21_exploration/runs; N3, N0, P2 and P0 were re-run here). Win rate %:
3farm_removal / 2farm_removal / 3farm with the Necropotence cycle model (central), then the main pod at flat x1, flat
x0.65 and harsh.

| Name | List | Main | 2farm | 3farm | flat x1 | x0.65 | harsh | vs best | by T2 |
|---|---|---|---|---|---|---|---|---|---|
| Hybrid: Necro + Poly + Reanimation (final) | NF | 29.27 | 39.12 | 34.68 | 30.05 | 28.65 | 28.79 | | 84.1 |
| Hybrid, no depletion lands | ND_held | 29.11 | 38.87 | 34.40 | 29.90 | 28.52 | 28.64 | −0.16 | 83.8 |
| Hybrid, review version (Goryo's) | N4a | 29.03 | 38.99 | 34.61 | 29.98 | 28.51 | 28.47 | −0.24 | 85.5 |
| Hybrid, overnight version (two reanimation spells) | N3 | 28.79 | 38.73 | 34.62 | 29.73 | 28.14 | 28.23 | −0.47 | 85.8 |
| Poly + Reanimation, no Necro (best) | P7a | 28.98 | 38.90 | 35.12 | 28.98 | 28.98 | 28.98 | −0.29 | 78.5 |
| Poly + Reanimation, review version | P4a | 28.61 | 38.56 | 35.21 | 28.61 | 28.61 | 28.61 | −0.66 | 78.5 |
| Poly + Reanimation, overnight version | P2 | 28.31 | 38.33 | 35.27 | 28.31 | 28.31 | 28.31 | −0.96 | 79.1 |
| Necro + Poly, no reanimation (previous pick) | N0 | 27.75 | 37.37 | 33.98 | 28.76 | 26.94 | 27.13 | −1.52 | 85.1 |
| Poly only | P0 | 27.57 | 37.56 | 35.27 | 27.57 | 27.57 | 27.57 | −1.69 | 77.5 |

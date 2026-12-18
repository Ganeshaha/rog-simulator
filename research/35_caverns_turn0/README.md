# research/35: Gemstone Caverns tutor on turn 0 (rough screen, 2026-12-18)

Owner's point: not the starting player (3 games in 4), Gemstone Caverns put in play before the game (a card exiled) pays for
Mystical or Vampiric Tutor on an opponent's turn before ours, and has untapped by our turn 1. Before, the engine only let the
Caverns pay for that tutor in our turn-1 upkeep, which used up its turn-1 mana.

Engine: `--caverns0 true` (Cfg::caverns0, default false): the turn-1 upkeep tutor paid by a pregame Caverns leaves it untapped
(src/sim/expand.rs expand_upkeep). The exiled card was already chosen by search (every distinct card tried, least useful first).
Built in target_t0; flag off is identical (R35_base = R_TPa, every figure).

Rough screen, Poly-Reanimator + Tainted Pact, --tutorProt true: turn-1 wins 6.2% -> 6.8%; win rate +0.02 field (+/- 0.03),
+0.06 3farm_removal (+/- 0.02), +0.04 2farm_removal (+/- 0.03). Small (the hand needs Caverns and Mystical / Vampiric), but it
is how the cards play: use --caverns0 true from now on.

# Context: everything decided so far (read this first)

A condensed record of the long working session (Dec 2026) that built the win-rate pipeline and the current lists.
It is meant for anyone, person or agent, who continues the work. The research/NN folders hold the full detail;
this file says what was decided, why, and where to look. Last updated 2026-12-18 ~01:30.

## 1. The goal

The goal is **the best deck list**: the list that wins as consistently as possible against a cEDH table.
**Blue Farm** (Tymna/Kraum) is the reference opponent.

- **Ranking:** win rate in the `3farm_removal` pod (three Blue Farm decks, removal counted).
- **Checks:** `2farm_removal` and `3farm` (counterspells only).
- **Tie-break:** consistency. That means more attempts resolved by turn 2–3, fewer deep mulligans, and less reliance on
  risky lines.

**Deck:** "Poly Rog". The commanders are Rograkh, Son of Rohgahh and Silas Renn, Seeker Adept; colours U/B/R.

**Plan:**
1. Turn Rograkh into Griselbrand with a polymorph effect: Polymorph, Transmogrify, Reality Scramble, Divergent
   Transformations, Lukka, Chaos Mutation, Proteus Staff.
2. Or resolve Necropotence.
3. Then win with Underworld Breach + Lion's Eye Diamond + Brain Freeze, finished by Mnemonic Betrayal or Praetor's
   Grasp on an opponent's Thassa's Oracle.

## 2. The owner's rules (never break these)

**Deck construction:**
- No creature cards except Griselbrand. U/B/R only.
- `tools/poly_core.txt` is never cut while Necropotence is in the deck. Proteus Staff is cuttable.
- Keep the Breach line, Mnemonic Betrayal and Praetor's Grasp. Keep the rituals. The owner would rather have the rituals
  than the land swaps that replaced them. The current list runs Dark Ritual, Cabal Ritual, Culling the Weak,
  Desperate Ritual, Pyretic Ritual, Rite of Flame, Seething Song, Jeska's Will and Burnt Offering.
- **Lands:**
  - Prefer rainbow / multi-colour lands. No plain mono-coloured lands unless they do more, such as two mana or an
    ability.
  - **Banned:** Crosis's Catacombs, Undiscovered Paradise, Tendo Ice Bridge ("those land swaps are terrible, I'd rather
    have the rituals").
  - **Banned:** lands that tap Rograkh, Holdout Settlement and Survivors' Encampment. They compete with Paradise
    Mantle and Springleaf Drum for his one tap.
- Gamble is allowed.

**How to play the hands:**
- **Mulligans:**
  - Mulligan any hand with Griselbrand unless it can cast Necropotence instead.
  - From the third mulligan on (keep ≤ 6), Griselbrand can be bottomed, so the hand is not dead. The engine does this
    (game.rs ~238).
  - The first two draws are simulated, but they never affect the mulligan decision.
- **Tutors:**
  - Hold Demonic Consultation until after Griselbrand. Measured +0.2 to +0.5 for holding.
  - Tainted Pact early is fine: a polymorph spell turns up well before Griselbrand does.
- **Once Griselbrand resolves, we should just win.**
  - Removal does not matter against a resolved Griselbrand.
  - Reanimate cannot be stopped by removal on Rograkh.
  - Praetor's Grasp can take a missing Breach or Brain Freeze from an opponent ("assume whatever we want is in their
    deck").
- **Rules rulings (owner's, binding):**
  - Redirect spells (Deflecting Swat, Misdirection, Redirect Lightning, Ricochet Trap) DO stop counterspells: the
    counterspell is retargeted to the redirect itself.
  - **Serum Powder, London mulligan:** every mulligan draws 7. Powder can exile those 7 and draw 7, and cards go to the
    bottom only when you keep. Engine flag `--powderLondon true`. This is the owner's ruling even though
    the CR 103.5 text reads otherwise; it is worth about +0.2 points.
  - Mana empties between steps. Peat Bog's BB in the upkeep pays for Vampiric Tutor, and the second B is lost.
  - Mana Vault and Grim Monolith never untap, except via Keys to the House. This applies everywhere, including Final
    Fortune's extra turn.
  - **Springleaf Drum and Paradise Mantle share Rograkh's one tap.**
    - Rograkh is summoning sick the turn he is cast: the Mantle gives nothing then. The Drum still works, because its
      cost taps any creature.
    - Test: `tests/test_drum_mantle.rs`.
  - **Proteus Staff:**
    - Its ability can be activated only as a sorcery. A Staff cast on an earlier turn gives Blue Farm a full turn cycle:
      they can tutor an answer, hold instant bounce or removal for Rograkh, or answer the Staff itself.
    - Cast and used in the same turn, it dodges most cheap counters; of the one-mana ones only An Offer You Can't
      Refuse and Spell Pierce hit it.
    - Being modelled in research/18.
- Wishclaw Talisman costs {1}{B} to cast and {1} to activate, usually on a later turn. It counts for Mox Opal on both
  turns: tap Opal before activating.

## 3. Process rules

- **All game modelling is in Rust.** The engine is `src/sim/*`, with binaries `run` and `optimize`. The after-attempt
  model is `after/` (`rogsim-after`). Python is only glue or a throwaway tally, never a model.
- **Privacy:**
  - Never send the owner's name, email or personal details to outside services.
  - Web requests use the generic User-Agent `rog-simulator/1.0` and send only card names and other public data.
  - The Moxfield deck id must never go into the public repo or to any outside service.
- **No git commits or pushes unless the owner asks.** Nothing has been committed since `8441c25`.
- `data/rules/` (Comprehensive Rules, effective 2026-11-06) is gitignored; don't republish it.
- **Build and run:**
  - In Git Bash, `export PATH="$PATH:$HOME/.cargo/bin"`. Build with `cargo build --release`; test with
    `cargo test --release`. For after/, `cd after && cargo build --release`.
  - The machine has 24 cores. The engine runs about 6–7k games/s on 20 threads. Don't run two big jobs at once.
- **Delegation:** hand simple work to cheaper models (Haiku/Sonnet). Keep judgment on the main model.

## 4. How a list is scored (the pipeline)

1. `optimize stats` (engine) gives, per game, when the attempt happens, what kind it is, and its protection.
2. Pod tables (`research/17_audit_fixes/pods/scn_*.json`, built from Blue Farm lists in research/10_opponents) give the
   chance each attempt resolves, per **attempt class**: polymorph spell, Staff cast this turn, Staff in play, Lukka,
   Reanimate, Beseech→Necropotence, and so on.
3. `run.exe --trace` positions → `rogsim-after convert` gives what happens after the attempt resolves:
   - wins on the spot ≈ 82%;
   - stuck;
   - short of what it needs.
4. The Necropotence model (`after/src/necro.rs`) wins ≈ 57% after research/17's fixes. It used to be 64.6%; it now
   counts life paid to lands, exiles discards, uses Petal and Rain of Filth only once, and charges the Pact upkeep.
5. Win rate = Σ over attempts of P(resolve) × P(win after). Judgment values: after 0.95, stuck 0.55, short 0.35,
   late 0.08.
   - Necropotence wins are often also shown at ×0.65, a discount for interference after it resolves.
   - **Report both ×1 and ×0.65 when comparing Necropotence with polymorph-only.**
6. The old "score" (weights 1.5/1/0.1) over-weighted turn 1 and stopped at the attempt. Don't use it to rank lists. A
   turn-1 attempt is worth about the same as a turn-2 one.

`research/16_engine_additions/pipe.py` and `research/17_audit_fixes/pipe.py` / `mix.py` run the whole pipeline (glue).

## 5. What has been measured (latest numbers first)

Win rate (%) in three pods: 3farm_removal / 2farm_removal / 3farm.

**After research/17's fixes:**

| List | ×1 | ×0.65 |
|---|---|---|
| A2 (Necropotence; `research/15_review/lists/A2_gamble.txt`) | 29.85 / 39.53 / 35.60 | 27.76 / 36.82 / 33.51 |
| B1 (polymorph only; `research/15_review/lists/B1.txt`) | 28.74 / 38.69 / 36.34 | (no Necropotence) |
| A2 − B1 | +1.11 / +0.84 / −0.74 | −0.98 / −1.87 / −2.83 |

The Necropotence call is now close. It depends on how much the Necropotence model is trusted.

**Card values** (points of win rate, research/17 unless noted):
- **Proteus Staff in B1:** +1.2 to +1.8. This was too generous: a waiting Staff was treated as nearly free. Cautious
  version +0.6 to +0.9. Being re-measured with Blue Farm answering a waiting Staff.
- **Divergent Transformations:** +1.0 to +1.3. Its second target is an opponent's creature 30/70/90% of the time on
  turns 1/2/3; otherwise Silas Renn.
- **Serum Powder:** +0.26 to +0.32, plus about 0.2 with the London-mulligan ruling.
- **Flare of Duplication:** −0.25 to −1.0 everywhere (research/16).
- **Red blasts:** about +0.08 each against counterspells only; real supply is exhausted. Overmaster −0.02.
- **Natural Breach wins** (Breach + LED + Brain Freeze without Griselbrand): 0.1–0.5% of attempts, worth ≤ +0.03.
- **Hard-casting Griselbrand off 8 mana on turn 2:** < 0.1–0.2.
- **Disrupting Shoal:** answers only 4–7% of Blue Farm's free counters.
- **Leftover mana after a polymorph** (all rituals cast first): none 70%, 1 = 20%, 2 = 9%. It came from red rituals
  47%, lands and rocks 31%.
- **A pre-attempt Demonic Consultation** leaves Breach + Freeze in the library only 38% of the time. That is why it
  is held.

**Mulligans** (recommended list, 50k games):
- Kept the first 7: 39.8%. Free mulligan: 24.0%. Keeps at 6: 14.4%; 5: 8.2%; 4: 4.1%; 3: 9.6%.
- 91.5% of games have guaranteed lines. An attempt by turn 2: 88.1%.

**Owner questions and their status:**
- Jeweled Amulet vs Paradise Mantle, Strike It Rich, Curse of Opulence, Arcane Signet / Fellwar Stone, the talismans:
  tested earlier and below the cut. Being re-tested in research/18 against the fixed model.
- Reanimate / Entomb / more reanimation: re-tested in research/18 (`*_rean*`).
- Rain of Filth (now counts only lands), the 5-mana polymorphs (Chaos Mutation, Lukka), a Phyrexian Tower-based lighter
  list, a version without depletion lands: research/18.

## 6. Lists on disk

- `decks/custom/poly_rog_win_rate.txt`: the earlier win-rate pick.
- `research/15_review/recommended.txt`: the same list plus Gamble.
- `research/15_review/lists/B1.txt`: the best polymorph-only list.
- research/18 writes its finals to `decks/custom/poly_rog_overnight_*.txt`.

## 7. Engine and model history (what was wrong and was fixed)

- **research/16:**
  - New kinds and flags: Flare of Duplication; `--breachWin`; `--consultSafe`; the trace's state line shows pool and
    graveyard.
  - The after-model was ported from Python to Rust with 0 mismatches.
- **research/17:**
  - Opponents' tables split per attempt class (Staff, Lukka, Beseech, Reanimate).
  - Divergent's second target; upkeep-paying lands; Breach fuel 3.
  - Necropotence model fixes:
    - life paid to lands;
    - the Lion's Eye Diamond discard is exiled;
    - Final Fortune's turn: Petal, Rain of Filth, Vault and Monolith are not reused, and the Pact upkeep is charged;
    - one creature to sacrifice;
    - Lotus Petal is no Breach loop;
    - Seal / Scheming Symmetry life.
- **Wrong claims that were corrected:**
  - Redirects not stopping counters (they do).
  - Wishclaw costing 2 total (it is {1}{B} + {1}).
  - Rain of Filth counting every permanent (it counts lands).
- **Known optimism still in the model:**
  - Per-turn opponents' tables don't see earlier turns.
  - Removal-pod probabilities are judgment-based.

## 8. Ideas not yet tried, or worth a second look

- Package combinations, rather than single swaps: Necropotence package size, reanimation package, red-blast package,
  Staff vs Spell Pierce vs Gamble.
- Lists from recent cEDH results (edhtop16, the cEDH decklist database) for Rograkh/Silas and similar Grixis turbo
  decks: cards they play that we never tried.
- Whether the engine should hold Proteus Staff until it can cast and activate it in the same turn.

## 9. Web research (research/19_web, 2026-12-18)

**Rograkh lists in the field** (276 lists from EDHTop16):
- The tournament polymorph deck is **Rograkh + Tevesh Szat (B/R)**, polymorphing into Sire of Insanity or Valgavoth.
  Its package nearly matches ours: Transmogrify, Reality Scramble, Divergent Transformations, Lukka, Gamble, Intent and
  the red rituals.
- Rograkh + Silas in the field is a Necropotence/Breach/Oracle deck with no polymorphs; it averages 23.4 lands to our 34.
- No tournament list plays Griselbrand, Polymorph, Chaos Mutation or Proteus Staff.
- Paradise Mantle is in 41 of 48 Silas lists; Jeweled Amulet in 1.

**Candidates never tried:**
- Yawgmoth's Will
- Emergence Zone: flash for the sorcery polymorphs at an opponent's end step
- Blightstep Pathway, Blazemire Verge, Raucous Theater
- Ad Nauseam
- wheels
- Intuition
- Snapback

**Blue Farm, per list** (48 lists):
- free counters 6.7
- one-mana counters 5.4
- instant creature bounce or removal 4.7
- instant artifact answers 2.8: Chain of Vapor, Otawara, Into the Flood Maw
- tutors that find instants 8.4

Otawara (45 of 48 lists) was missing from the pod scenarios' removal; this was passed to research/18 to check.

## 10. Overnight study (research/18, finished 2026-12-18 ~03:00)

All lists use `--powderLondon true`. Win rate (%) in three pods: 3farm_removal / 2farm_removal / 3farm.

| List | Win rate | Main pod, Necropotence ×0.65 |
|---|---|---|
| **N3, pick** (`decks/custom/poly_rog_overnight_necro.txt`) | 28.72 / 38.51 / 35.56 | 27.13 |
| No depletion lands (`poly_rog_overnight_no_depletion.txt`) | 28.48 / 38.16 / 35.19 | |
| P2, polymorph + reanimation, no Necropotence (`poly_rog_overnight_reanimator.txt`) | 27.13 / 37.14 / 35.27 | ties N3 |
| Polymorph only (`poly_rog_overnight_poly_only.txt`) | 26.27 | |
| A2, the previous pick | 27.68 | |

N3 = A2 with Swan Song → Reanimate, Watery Grave → Entomb, Underground River → Sandstone Needle.

**Card answers:**
- Rain of Filth +0.3: keep.
- Paradise Mantle beats Jeweled Amulet by 0.24.
- Entomb + Reanimate +1.0. Buried Alive −1.1 and Goryo's −0.9; why Goryo's loses that much is unexplained.
- Cutting Divergent −0.76, Lukka −0.57, Chaos Mutation −0.19.
- Necrodominance loses. Ad Nauseam and Staff are ties in the Necropotence list. No depletion lands costs −0.24.

**Engine changes:**
- Otawara now counts as removal; this lowered every list by about 1.5.
- Proteus Staff has a warning cycle: Staff over a blank in P0 is +0.44, down from +1.25.
- Final Fortune trims the hand to 7 before the extra turn. Necropotence wins fell from 56% to 50%.

### Adversarial review (research/20_adversarial, finished ~03:50)

**Bugs fixed:**
- Otawara's channel cost was too cheap: it costs {3}{U} on turn 1 and {2}{U} later with Tymna/Kraum. Fixing it added
  about 1 point to every list.
- Animate Dead, Goryo's, Necromancy, Exhume and Shallow Grave were wrongly stopped by removal on Rograkh; they now have
  their own class.
- The trace reader misread a Lion's Eye Diamond discard of Griselbrand.

**New best list: N4a,** `decks/custom/poly_rog_reviewed.txt`. It is N3 with Tarnished Citadel → Exhume and
Flusterstorm → Goryo's Vengeance.

| List | Main pod, Necro ×1 | Necro ×0.65 | Change |
|---|---|---|---|
| N4a | 29.99 | 28.53 | +0.26 ± 0.03 over N3 |
| N3 | 29.73 | | |
| P4a (no Necropotence: P2 + Goryo's and Exhume; `research/20_adversarial/lists/P4a.txt`) | 28.62 | 28.62 | |

**Necropotence:**
- Break-even factor N4a vs P4a ≈ 0.67–0.69.
- The reviewer's estimate is about 0.73 (range 0.57–0.87): the model ignores the opponents' turn cycle before the big
  turn and their full hands on it.
- Not settled.

**Other findings:**
- Fewer lands hurt: −4 lands −0.24, −6 lands −0.72.

The exploration round (research/21_exploration) runs next.

## 11. Exploration round (research/21_exploration, finished 2026-12-18 ~07:00)

**Necropotence is now valued by a model, not a flat factor** (`rogsim-after rate --necro-cycle research/21_exploration/cycle`):
- A Necropotence cast on our turn t is worth (1 − race) × the Necro model's wins × the chance the Borne Upon a Wind / Final
  Fortune line beats the Blue Farm hands on turn t + 1 (untapped, full hands, the optimiser's `fight` rule), by our
  protection on that turn.
- race = an opponent wins with Oracle / Consultation or Ad Nauseam in the turn cycle: 1.4 / 5.1 / 9.9 % for a Necropotence
  on our turn 1 / 2 / 3 (3 Blue Farm).
- Variants: paid answers open 0.5 / 0.75 / 1.0 of the time (low / central / high), race ×0.5 / ×2, and "harsh" (Fierce
  Guardianship / Swat free from turn 2; a bound).
- Effective Necropotence factor ≈ 0.8. The flat mode is unchanged and reproduces research/20.

**Verdict: keep Necropotence.** The best Necro list beats the best list without it by 0.29 ± 0.04 (central); it loses
only in the harsh bound (+0.19 for the list without) and in the counters-only pod (+0.44 for it). Break-even flat factor
≈ 0.73.

**New best list: NF,** `decks/custom/poly_rog_final.txt` = N4a with Goryo's Vengeance → Animate Dead, Blood Crypt →
Flusterstorm, Ebon Stronghold → Shallow Grave, Sulfurous Springs → Blazemire Verge.

| List | Main pod, cycle model | Flat ×1 | Flat ×0.65 | Change (cycle) |
|---|---|---|---|---|
| NF | 29.27 | 30.05 | 28.65 | +0.24 ± 0.02 over N4a (+0.20 to +0.32 in every variant) |
| N4a | 29.03 | 29.98 | 28.51 | |
| P7a (no Necropotence: P4a + 5 swaps; `research/21_exploration/lists/P7a.txt`) | 28.98 | 28.98 | 28.98 | +0.37 ± 0.02 over P4a |

NF is slightly less consistent: an attempt or Necropotence by turn 2 in 84.1 % of games (N4a 85.5 %).

**Card answers:**
- Reanimation: Entomb + four spells (Reanimate, Animate Dead, Exhume, Shallow Grave); each is worth ~0.3, a fifth loses.
- Counters gain under the model (big turn against untapped opponents): one more one-mana counter, two lands fewer.
- Red blasts beat one-mana blue counters by 0.06–0.10 a slot. Staff loses in the Necro list, stays in the list without.
- Blazemire Verge +0.01 for Sulfurous Springs; Raucous Theater −0.23; Blightstep Pathway = Luxury Suite in the engine.

**Engine changes (after/, all behind switches, tests in after/tests/exploration21.rs):**
- The cycle model (`pod::necro_cycle`, `necro::prot_cell`, `rate::CycleModel`).
- `convert --goryo-exile`: Goryo's / Shallow Grave leave no Griselbrand to draw next turn (−0.01).
- `convert --adn-fix`: Ad Nauseam was valued as a Griselbrand in play at mana value 4. Fixed, it is a tie without
  Necropotence (was +0.19) and −0.2 to −0.3 with it.
- Blazemire Verge, Blightstep Pathway, Raucous Theater added to `data/cards.json` from Scryfall.

**Open:** opponent-turn plays (design in the README); our own counters in the race; Fierce / Swat in the attempt tables;
Disrupting Shoal's model; the CTR_U lumping.

## 12. No-depletion version and an open caveat (2026-12-18 ~07:15)

**No-depletion version:** `decks/custom/poly_rog_final_no_depletion.txt`. It is the final list with Peat Bog →
Glimmervoid and Sandstone Needle → Underground River, and scores **−0.16 ± 0.02** in the main pod (research/23).
research/22's −0.73 was wrong: that run let the engine cast Consultation and Pact early.

**Consultation and Pact (research/23):**
- Tainted Pact cast before Griselbrand is a tie with holding it (−0.06 ± 0.03). Either play is fine.
- Demonic Consultation is worth 0.35 to 0.5 held: after Griselbrand, Grasp for an opponent's Oracle plus Consultation
  wins without Lion's Eye Diamond. Cast early it costs about 0.5 more. Keep it and hold it.
- **Stand-ins:** simulated lists use Peer into the Abyss for a held Consultation and Yawgmoth's Will for a held Pact.
  Deck files have the real names. Never simulate a deck file directly when you mean "held".

**Fierce Guardianship / Deflecting Swat (owner's ruling, 2026-12-18):** Blue Farm's commanders are not out that early,
so these are not counted against our turn 1–3 attempts or the Necropotence big turn, as in the tables since research/10.
research/21's "harsh" variant is only a stress test.

**Opponents racing us:** an opponent winning before our turn-2 or turn-3 attempt (research/21's race chances 1.4% and
6.4%) would cost the hybrid about 0.26 and P7a about 0.31 (estimated from the stats). That doesn't change the ranking.

## 13. Mulligans weighted by win rate (research/25_win_weights, 2026-12-18 ~08:50)

**The change:** the mulligan now uses V(attempt) = P(resolve | class, turn, protection) x P(win | resolved) + (1 - P(resolve)) x
late, the pipeline's own per-game worth, built from the pod table and the list's conversions (`optimize weights`; table
`research/25_win_weights/ww_3farm_removal.json`). It bottoms by V and stops by an optimal-stopping rule: keep when V of the best
keep is at least the simulated expected V of mulliganing once more (NF: first seven 0.303, free-mulligan seven 0.273, six 0.224,
five 0.161, four 0.102). The owner's mulligan rules are kept (tested). In-game line choice is unchanged: the owner said "just
picking the fastest line is fine".

**It is the default** of run / optimize / lab now. `--winWeights false` gives the old mulligans byte for byte; earlier
research numbers need that flag to reproduce.

| Main pod, cycle central | old | new | difference |
|---|---|---|---|
| NF | 29.27 | 32.59 | **+3.33 +/- 0.04** (2farm +4.20, 3farm +3.84; bottoming alone +0.13) |
| P7a | 28.98 | 33.00 | **+4.03 +/- 0.03** |
| P7a - NF | -0.29 | **+0.41 +/- 0.04** | harsh +0.80, low +0.32, high +0.54, flat x1 -0.26 |

- **What changes:** fewer bare sevens kept (19.5 % vs 34.0 %), more sixes and fives, fewer forced threes; attempts by turn 2
  84 % -> 67 %, by turn 3 90 % -> 91 %; attempts with backup 30 % -> 45 %. A bare turn-2 polymorph resolves only ~16 % in the
  removal pod, so a protected or fresh hand is worth more.
- **V by turn and protection (Polymorph):** bare 0.41 / 0.21 / 0.13 on turns 1 / 2 / 3; one free counter 0.69 / 0.45 / 0.28.
  Earlier is always better at equal protection; turn 2 with a free counter beats turn 1 bare.
- **Necropotence verdict:** under the new mulligans the list without it (P7a) leads by 0.41. It leans on turn-3 attempts,
  which the tables overrate (no Fierce / Swat): the two tie if turn-3 resolve chances are x0.66. Close; leaning towards P7a.
  The policy gain itself holds down to x0.27.

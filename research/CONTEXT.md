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
  - **Except Orcish Bowmasters (owner, 2026-12-18):** an opposing Bowmasters (in play, or flashed in) pings our face once per
    card we draw. Each draw-seven then costs 14 life, so we stop after two activations: 14 cards, 28 life, alive. Necropotence
    and Ad Nauseam put cards into hand without drawing, so they are immune. Not modelled yet: use the conversion model's
    `two_activations` variant for those games (research/13 measured 72% → 9% on-the-spot wins at two activations).
  - **Tutors may fetch protection (owner, 2026-12-18):** for example, lands + Mana Vault + a polymorph in hand, with a free
    tutor up: tutor for Fierce Guardianship or Deflecting Swat, then attempt. Not modelled yet (research/29 item 3: 13.5%
    of the Poly-Reanimator's attempts go off bare with a tutor unused in hand).
  - **Flare of Duplication (owner, 2026-12-18):** it copies any instant or sorcery we cast (Entomb, Exhume, Shallow Grave,
    Reanimate, tutors; never enchantments), and it can copy an opponent's counterspell to protect any spell. So it is a free
    counterspell on every line that does not need Rograkh, who is sacrificed to it. On polymorph lines it works only hardcast
    for {1}{R}{R}.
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
- **Standard switches from 2026-12-18 on** (all default off, so old results reproduce): engine `--tutorProt true
  --caverns0 true` (research/30 also `--splitKinds true --wordExtra true` with the typed model); convert `--led-loop`
  and, for lists with Ad Nauseam, `--adn-own --adn-life` (research/30, 34, 35). First looks are rough screens
  (`research/rough/rough.sh`, 20k games); full size only to confirm.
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

**Names to use with the owner** (the short codes are hard to follow; write the name, with the code in brackets if needed):

| Name | Code | What it is | File |
|---|---|---|---|
| **Poly-Reanimator** (current best) | P7a | polymorph + reanimation, no Necropotence | `decks/custom/poly_rog_final_v2.txt` |
| Poly-Reanimator + Tainted Pact | TPa | Poly-Reanimator with Steam Vents → Tainted Pact (research/28: +0.12, field +0.20) | `decks/custom/poly_rog_final_v3_pact.txt` |
| Poly-Reanimator + Tainted Pact + Flare | CPb | the above with Luxury Suite → Flare of Duplication | `decks/custom/poly_rog_final_v3_pact_flare.txt` |
| + Flare, Symmetry → Dispel (candidate) | CPb_a | the above with Scheming Symmetry → Dispel (research/30: field +0.22; depends on the Symmetry ruling) | `decks/custom/poly_rog_final_v3_pact_flare_dispel.txt` |
| Hybrid + Flare | NF_c | Hybrid with Scheming Symmetry → Flare of Duplication (research/30: +0.26, field +0.33) | `decks/custom/poly_rog_final_flare.txt` |
| Poly-Reanimator + Ad Nauseam | P8d | Poly-Reanimator with Ad Nauseam for Ebon Stronghold | research/26 lists |
| Protected Turn-2 | P7a family | the Poly-Reanimator tuned for protected turn-2 wins | `decks/custom/poly_rog_protected_t2.txt` |
| **Hybrid** (previous best) | NF | polymorph + Necropotence + reanimation | `decks/custom/poly_rog_final.txt` |
| Hybrid, no depletion lands | ND_held | Hybrid with Glimmervoid / Underground River for Peat Bog / Sandstone Needle | `decks/custom/poly_rog_final_no_depletion.txt` |
| Hybrid, reviewed version | N4a | the Hybrid before the exploration round's swaps | `decks/custom/poly_rog_reviewed.txt` |
| Hybrid, overnight version | N3 | the overnight study's pick | `decks/custom/poly_rog_overnight_necro.txt` |
| Poly-Reanimator, earlier versions | P4a, P2 | earlier steps of the Poly-Reanimator | research/20, research/18 |
| Poly + Necro | N0 | polymorph + Necropotence, no reanimation | research/23 |
| Pure Poly | P0 | polymorph only | research/23 |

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
- **research/31 (with Pact in the list, quick runs):** cutting Consultation from Poly-Reanimator + Pact costs 0.48 on the
  field (0.53 for Flusterstorm in its place); cutting Pact instead costs 0.26. On-the-spot Griselbrand wins 82.4 → 79.1
  without Consultation, 81.0 without Pact: one mana fits where two does not. Keep both.
- **research/35:** a pregame Gemstone Caverns pays for Mystical / Vampiric Tutor on an opponent's turn and untaps for our
  turn 1 (`--caverns0 true`, owner's point). Turn-1 wins 6.2 -> 6.8%, +0.02 to +0.06 win rate. Use it from now on.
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

## 14. Mulligans checked; new best list (research/26_verify_mull, 2026-12-18 ~10:00)

**Verdict on research/25's mulligans: real inside the model, a little smaller once the opponents' race is counted.** No bug
inflates the gain. One leak was found (the mulligan's planner saw the game's drawn turn of the first opposing creature, for
Divergent Transformations); blinding it (`--mullDivBlind true`) changes nothing (0.00 / +0.03). V does not count draws or
protection twice: kept and played, hands make more than V says (bare and no-line hands are undervalued; protected hands are on
target), and the thresholds are on the same scale. The owner's mulligan rules hold.

**Race before our attempt (new, `rogsim-after rate --race-before research/21_exploration/cycle`):** an attempt on turn t is
worth (1 - P(an opponent has already won)): 1.4 % before our turn 2, 6.5 % before turn 3 (3 Blue Farm, central). Gain of the
rule: NF +3.33 -> +2.96, P7a +4.03 -> +3.60. Putting the race into V (table field "before") moves the thresholds by ~0.01 and
does not improve the results; research/25's table stays the default.

**Re-rank under the new mulligans** (main pod, cycle central; with the race): P7a 33.00 (32.16), P8d 32.75, NF 32.59 (31.82),
N4a 32.39, ND_held 32.23. **P7a - NF = +0.41 +/- 0.04** (+0.37 with the race; low +0.32, high +0.54, 2farm +0.75, 3farm +1.11;
only the flat Necropotence x1 model prefers NF, by 0.26). **New best list: P7a, saved as `decks/custom/poly_rog_final_v2.txt`**
(no Necropotence; hold Demonic Consultation). Under the new mulligans the Necropotence sevens are thrown back unless a free
counter backs them, because a resolved Necropotence is worth ~0.40 in the model against ~0.87 for Griselbrand: that model input
is the weakest link of the verdict.

**Swaps (quick, both lists):** no protection-for-speed swap gains (Spell Pierce / Swan Song / Flusterstorm for a land, Staff
or Diabolic Intent, Commandeer, Force of Negation, Vexing Bauble: -0.01 to -0.30). Disrupting Shoal +0.37 at full size is the
known artefact (played as a Force of Will). Ad Nauseam -0.25; no depletion lands -0.36.

**Mulligan guide for play** (research/26 README section 4): first seven, keep turn-1 lines, turn-2 lines with usable
protection, the natural Breach line, turn-3 lines with a free counter plus more; throw back bare turn-2 polymorphs, bare
turn-3 lines and no-line hands. Free seven: also keep turn-2 Entomb + reanimation and turn-3 with one free counter. Six: keep
any turn-2 line. Five: keep any sure line. Four: keep any four (going to three gains nothing, `--mullNoLine` what-if).

New tools: `optimize guide` (what the rule keeps, by kind of hand), `optimize calib [--keepN n]` (V against the game's worth).

## 15. Field pod, Flare of Duplication, Tainted Pact (research/28_field, 2026-12-18 ~11:10)

**Field pod (new):** `field_removal` draws one of 25,461 real TopDeck tables per trial (research/27_topdeck/field) and plays
all three real lists through the Blue Farm rules (`rogsim-after scenarios|cycle --field … --field-cards …`; tables in
research/28_field/pods and /cycle; `field_removal_x` = sensitivity with 2-mana counters, Daze and other commanders' early
Fierce / Swat). pipe.py adds both pods (FIELD=0 to leave out); `rate` shows them when every list has them. Gaps: stax and
graveyard hate not in play; the race counts only Oracle / Consultation / Ad Nauseam wins. The field is softer than 3 Blue
Farm (counters near 2farm level): win rates ~47-48%.

**Re-rank by the field** (cycle central; vs Poly-Reanimator): Poly-Reanimator 47.74; Pure Poly 47.35 (−0.39); + Ad Nauseam
47.25 (−0.49); Hybrid 46.81 (**−0.93 ± 0.05**; −0.87 with the race; 3farm_removal −0.41, with the race −0.34); Hybrid no
depletion 46.21 (−1.53); Poly + Necro 45.35 (−2.39). Best list unchanged. Always pass `--necro-cycle` together with
`--race-before` (alone, the Necropotence lists fall back to the flat model).

**Flare of Duplication as protection (owner rulings):** free by sacrificing Rograkh on lines that do not need him (copies an
opponent's counter retargeted at it, or our spell), hard cast {1}{R}{R} on polymorph / Staff lines. Mask widened to u32
(`Bk`; P_FLARE, P_FLARE_HARD); `--flareProt false` = old ritual-only model; lists without Flare byte-identical. Results
(full, paired): Poly-Reanimator Steam Vents → Flare +0.17 (field +0.07); Hybrid Dispel → Flare +0.21 (field +0.13).

**Tainted Pact as the real card in the Poly-Reanimator:** Steam Vents → Tainted Pact **+0.12 ± 0.02 (field +0.20 ± 0.03)**,
best Pact slot. Held only (Yawgmoth's Will stand-in) it is −0.02; casting it before Griselbrand adds +0.15 (it passes
Griselbrand and loses in ~1 cast in 5, but finds polymorphs in ~41%). With Flare for Luxury Suite as well: +0.20 / field
+0.16. Lists: `decks/custom/poly_rog_final_v3_pact.txt` (best by the field) and `poly_rog_final_v3_pact_flare.txt`.
Scheming Symmetry → Pact −0.53, → Dispel −0.70 (quick): the model credits Symmetry as Imperial Seal (no opponent tutor), so
these overstate its value. `--digLog true` names what a Pact / Consultation dig exiles in traces.

**Ad Nauseam paid in life (research/34_ad_nauseam, rough, 2026-12-18):** `convert --adn-life` (with `--adn-own`; after/src/adn.rs)
reveals card by card paying mana value from 40 minus life already paid, stops when the hand wins or life <= highest mana value
left + 1 (Griselbrand stays in the library: stop at 9). On the spot 82% → **~25%**; it stops for want of mana (Ad Nauseam is cast
with exactly five, land drop used), not life. Owner's rule "Breach + Lion's Eye Diamond + a tutor wins" is right (Diamond escape
loop; `wins_xc` counts one crack only), worth +1.4 points of the 25%. Swap vs base: Poly-Reanimator + Ad Nauseam −1.12 (field
−1.89), Pact list Ebon Stronghold → Ad Nauseam −1.39 (field −2.30). **Ad Nauseam earns no slot.**

## 16. Chain of Vapor as a mana card (research/32_chain_of_vapor, 2026-12-18)

**Chain of Vapor** (kind CHAIN, owner's idea: bounce our own tapped rocks, copies paid with tapped lands, and recast them) is
in the engine and the after-model; lists without it are byte-identical. It loses in every slot of Poly-Reanimator + Tainted
Pact: rough −0.18 to −0.36 (field), quick Luxury Suite → Chain **−0.25 ± 0.04** (field). It is cast in ~0.1% of games and is
worth ~0.2 points of on-the-spot wins after Griselbrand (Rain of Filth ~1.2). Its real use is interaction, which is not
modelled. Keep it out.

## 17. Engine fixes, typed opponents, re-rank (research/30_engine_fixes, 2026-12-18 ~13:40)

(Numbered 17: section 16 was taken by research/32 while this ran.) Every change is behind a flag, default output byte-
identical; `research/30_engine_fixes/pipe30.py` / `run30.sh` turn them all on. Tests: root 68, after/ 50 pass.
- **Tutors fetch protection** (`--tutorProt true`): a spare tutor at the win check fetches the protection that scores best
  by the win-weights value (Pact, Force, Swat, Fierce, Misdirection, Daze, Shoal, Commandeer, Misstep, FoN, Redirect
  Lightning, blasts, one-mana counters, Offer, Flare, Defense Grid). Worth **+1 point** to every list. Not on the Breach line.
  The win-weights tables are untyped, so tutors fetch Pact of Negation (first of equals).
- **Typed opponents** (`optimize --typed true`, pods `scenarios --typed`): Otawara answered only by Deflecting Swat or Redirect
  Lightning (not Defense Grid); Bowmasters countered by Force / Pact / Daze, redirected by Swat / Redirect Lightning
  (Griselbrand then capped at 2 activations); Opposition Agent (when we searched), Lavinia (free spells / attempts above our
  land count), opponents' Dispel; Scheming Symmetry gives an opponent a free counter with chance `--symGift` (0.5; bound 1).
  New kinds REDIRL and SYMM (`--splitKinds`). Ad Nauseam is its own class (13). Costs every list **2.2-3.1 points**.
- **Bowmasters caps Griselbrand** (`convert --gris2`, `<dump>.bow`, rate): −0.15 to −0.2 in the removal pods.
- **Necropotence routes to Griselbrand** (`convert --necro-gris`): Hybrid conversion 51.7 → 53.7%, rate ~unchanged.
- **Re-rank** (full, cycle central; cut by the owner to six lists), vs Poly-Reanimator + Tainted Pact (46.40 field / 31.19
  3farm_removal / 42.17 2farm_removal): + Flare +0.01 / +0.06 / +0.03; Poly-Reanimator (= Protected Turn-2) −0.17 / −0.09 /
  −0.15; Hybrid −1.09 / −0.42 / −0.86; Hybrid no depletion −1.81 / −0.81 / −1.47; + Ad Nauseam −0.10 / +0.48 / +0.20 but
  overstated (82% Ad Nauseam; research/34 puts it at ~25%: no slot). **Best list unchanged.** Same order with the race.
- **Swaps** (rough, then quick): **Hybrid Scheming Symmetry → Flare +0.26 (field +0.33)** → `decks/custom/poly_rog_final_flare.txt`.
  + Flare list Symmetry → Dispel −0.02 (field **+0.22**) → candidate `decks/custom/poly_rog_final_v3_pact_flare_dispel.txt`;
  + Tainted Pact Symmetry → Flare +0.06 (field +0.12), → Dispel −0.09 (+0.09). Symmetry's verdict hinges on its gift: at
  g = 1 every Symmetry swap gains ~0.9 (3farm_removal) to 1.4 (field) more, at g = 0 that much less. **Owner (2026-12-18): Scheming Symmetry stays in by default (it seemed good to the owner) but is not locked: it can be tested and cut on clear evidence.**
  Protection for speed (Misstep, Staff, Luxury Suite → Dispel) still loses.
`convert --led-loop` puts the Diamond escape loop (more cracks with Breach in play, paid by spare graveyard fuel; 3 kept as the
engine's `breach_fuel`) into the shared `wins_xc`: Griselbrand on the spot +0.1, win rates +0.01 to +0.02 on every top list,
ranking unchanged (research/34 README, follow-up).

## 18. Focus lists: Proteus Staff's slot (research/37_focus, batch 1, rough, 2026-12-18 ~2:00 PM)
Owner: Staff out; two focus lists, A = Poly-Reanimator + Tainted Pact (TPa), B = Pact + Flare (CPb). Rough (20k stats, 2 traces),
every standard switch plus `--caverns0`, convert `--led-loop`. Field (= field_removal column) vs keeping Staff:
**Lim-Dûl's Vault +0.20 (A) / +0.13 (B)**, the only card that beats Staff; Steam Vents −0.04 / −0.10; Grim Tutor −0.08 / −0.15;
Jeweled Amulet −0.08 / −0.22; Flusterstorm (= Dispel = Spell Pierce, one kind) −0.15 / −0.22; Necromancy −0.35 / −0.30;
Brainstorm −0.40 / −0.39; A: Flare −0.08. **Staff → Lim-Dûl's Vault** in both (confirm at quick). Owner: of the one-mana counters
Flusterstorm is the real card. (Column note: the last column is field_removal_x, not field.)
Gitaxian Probe (research/38_probe): the planner now lets Probe draw the card a top-deck tutor just put on top, the same main
phase (expand.rs PROBE arm; tests/test_probe38.rs). Lists without Probe are unchanged.
Result (rough, Staff → Probe): −0.40 (A) / −0.45 (B) field vs Staff, −0.60 / −0.57 vs Lim-Dûl's Vault; the new same-turn
draw changes almost nothing (−0.03 / −0.06 vs the old engine, noise): the line comes up in ~0.1% of games. Probe earns no slot
here; unmodelled: seeing a hand before going off, and a free spell for Brain Freeze / Breach.
**Confirmed (quick, 2:16 PM):** Staff → Lim-Dûl's Vault +0.20 ± 0.05 (Tainted Pact list) / +0.16 ± 0.03 (Flare version) field.
Flare version vs Luxury Suite version, both with Vault: −0.07 ± 0.10 field, +0.08 3farm_removal: level. Owner: of near-identical
lists keep the better/simpler one, so **the main list = `decks/custom/poly_rog_main.txt`** (A_ldv: Tainted Pact list, Luxury
Suite, Vault): 46.68 field / 31.40 3farm_removal / 42.47 2farm_removal (quick). All further swaps go into it.
Lim-Dûl's Vault model: {U}{B}, any card to the top, main phase only (not yet castable in the upkeep like Vampiric), life
(~8 on average to find a card in an 85-card library) not tracked, the other four cards not used.
Lim-Dûl's Vault castable in the upkeep like Vampiric (expand_upkeep, two sources for {U}{B}; tests/test_probe38.rs): used in
~1 Vault cast in 5, win rate unchanged (main list −0.02 ± 0.02 field, quick). Both models give Vault the same value.

## 19. Round 2: what each card of the main list is worth (research/39_cuts, 2026-12-18 ~2:57 PM)
Engine-only cut screen (`optimize cuts`, field pod, typed, 60k games with --stop; `research/39_cuts/cuts.txt`) as a filter,
then the 12 lowest through the full rough pipeline (card → blank, paired, field): Defense Grid 0.81, Burnt Offering 0.87,
Mox Opal 0.76, Lim-Dûl's Vault 0.62, Ebon Stronghold 0.55, Diabolic Intent 0.54, Misdirection 0.45, Red Elemental Blast 0.35,
Pyroblast 0.30, Redirect Lightning 0.28, Swan Song 0.27, **Ricochet Trap 0.25** (lowest). Every card is worth ≥ 0.25; the
engine-only screen misses what happens after Griselbrand (Burnt Offering, Vault, Diabolic Intent score ~0 there).
Vault's engine-only score (−0.10, fewer turn-2 attempts) is a mulligan effect (Vault hands kept more); the full pipeline
values it at 0.62. Fix: Lim-Dûl's Vault no longer counts as a library search for Opposition Agent (game.rs search_turn).
Round 3: Ricochet Trap / Swan Song slots ← Steam Vents, Grim Tutor, Jeweled Amulet, Flare (r3.*; base M = main list rebuilt).
**Round 3 (quick, 3:16 PM):** Swan Song → Flare +0.10 ± 0.04 field (+0.16 3farm_removal); Swan Song → Steam Vents +0.02;
both Swan Song → Flare and Ricochet Trap → Steam Vents **+0.14 ± 0.03** field / +0.19 / +0.15 → adopted. Main list now
46.80 field / 31.58 / 42.61 (quick; base label for further screens: M2 = research/37_focus/lists/M_swanflare_ricovents.txt).
Grim Tutor, Jeweled Amulet lose in both slots (rough).

## 20. Packages on the main list (research/40_packages, 2026-12-18 ~3:45 PM)
Rough (field / 3farm_removal vs main list): treasure for the depletion lands (Peat Bog, Sandstone Needle → Curse of Opulence,
Strike It Rich) −0.64 / −0.44; + Guild Artisan −0.46; + two Talismans −0.75; three Talismans alone −0.47; full package with
three Talismans −1.18; Curse + Strike on top of the depletion lands (for Redirect Lightning, Pyroblast) +0.09 / −0.04 rough,
−0.24 quick (with two more depletion lands); Necropotence + Borne Upon a Wind + Final Fortune (for the three red answers)
−1.37 / −1.00. **More depletion: Redirect Lightning → Saprazzan Skerry, Pyroblast → Svyelunite Temple** +0.28 rough,
**+0.10 ± 0.05 field quick** (3farm_removal −0.02, 2farm +0.03) → adopted; + Dwarven Ruins for Red Elemental Blast −0.06.
The tapped lands (all depletion and sac-lands enter tapped, tappedLands=3) add nothing on turn 1; they gain by turns 2-3.
Main list: 46.90 field / 31.56 / 42.63 (quick); latest measured copy research/37_focus/lists/M2_depl4.txt.

## 21. Stress check of the main list (research/41_adversarial, 2026-12-18 ~4:05 PM; no new games, 13 s)
Today's quick runs rescored with the opponents' high- and low-interaction tables (scn_*_qhigh / _qlow) and rated with the
race before our turn. Main list vs the morning list (Tainted Pact list with Staff), field / 3farm_removal: high interaction
+0.25 / +0.11; low +0.62 / +0.50; race +0.38 / +0.22. By step: Flare + Steam Vents +0.12 to +0.19 in every model (robust);
Lim-Dûl's Vault and the two depletion lands buy speed: +0.1 to +0.35 with low interaction or the race, ~0 (−0.09 to +0.06)
with high interaction. No step loses beyond noise anywhere. List checks: 100 cards, singleton, deck rules OK.

## 22. Timeline of the lists under today's model (research/42_timeline, rough, paired, 2026-12-18 ~4:05 PM)
Field win % (field_removal): owner's original 39.7; all-in speed 34.1 (84.8% attempts by T2, but unprotected); fast wins +
backup (Dec 17) 43.0; first win-rate pick 43.5; overnight Hybrid 44.5; reviewed Hybrid 45.0; final Hybrid 45.3;
Poly-Reanimator 46.5; + Tainted Pact (with Staff) 46.4; **main list 46.9**. Main − original +7.2 ± 0.2; − Hybrid +1.6 ± 0.2;
− Tainted Pact list +0.5 ± 0.1. The RogSi Ad Nauseam reference list failed in convert (not rated).

## 23. What Demonic Consultation does after Griselbrand (research/43_consult, rough, paired, 2026-12-18 ~4:10 PM)
New convert switches `--consult-no-oracle` (Consultation cannot finish Grasp + opponent's Oracle) and `--consult-cost N`
(its tutor cost). Main list, field: Consultation worth **0.70** vs a blank (3farm_removal 0.42) = Grasp + Oracle finish
**0.34** + one-mana discount **0.11** + being one more held tutor **0.25**. On-the-spot Griselbrand wins 82.6 → 81.0 (no
Oracle finish) → 80.5 (as a 2-mana tutor) → 79.7 (none): it decides ~3 games in 100 where Griselbrand resolves. A held
two-mana tutor in its place keeps 0.25 of 0.70; a replacement must add ≥ 0.45 (≥ 0.28 if the Oracle line is halved).
**Model gap found and fixed (4:15 PM):** the after-Griselbrand check did not count **Gamble** or **Lim-Dûl's Vault** as tutors
(they were blanks there). `convert --more-tutors` adds them (Gamble {R} to hand, random discard ignored; Vault {U}{B} to the
top); now standard in research/37_focus/pipe37.py (CONV_EXTRA default `--led-loop --more-tutors`; runs before it are not
paired with runs after). Main list +0.34 field with it (47.22 rough). Consultation re-split with it: **0.56** total = Grasp +
Oracle finish **0.33** + one-mana discount 0.08 + one more held tutor **0.15**. A plain two-mana tutor in its place keeps only 0.15 of the 0.56.
CONSULT_DEBUG=1 (env, convert) prints each position Consultation decides (2019 sampled, before --more-tutors): they are
short a piece, not mana. Share of those positions holding each card after the draws: Breach 15%, Lion's Eye Diamond 23%,
Brain Freeze 17%, Praetor's Grasp 33%, Burnt Offering 27%.
Personal Tutor → Vexing Bauble −0.97, → Deadly Rollick −1.10 field (rough, before --more-tutors); Personal Tutor's
telegraph (opponents see the card on top) is not modelled.

## 24. Loss audit after Griselbrand (research/44_loss_audit, 2026-12-18)
`LOSS_DEBUG=1 rogsim-after convert` prints every position that does not win on the spot (with the mana the model counts).
Main list, 2000 traced games, one draw each: 1797 Griselbrand positions, 1500 win on the spot (83.5%). Of the ~300 that
do not: 177 can make under 5 mana from all 35 cards (Griselbrand cast tapped out, no free mana drawn; cannot even cast
Burnt Offering), 99 make 5-7 (typically one or two short of Grasp + Oracle + Consultation = 6), 24 make 8+ (a piece missing
and not tutorable). 270 have the pieces in reach ("stuck", valued 0.55), 30 do not ("short", 0.35). Readable sample:
research/44_loss_audit/positions.txt. The losses this turn look real; the open question is the value of passing with
Griselbrand and a full hand. `rate` now reads env RATE_STUCK / RATE_SHORT. Consultation (cut, field): 0.56 at 0.55/0.35;
0.33 at 0.75/0.55; 0.14 at 0.90/0.75. Its Oracle-finish share: 0.33 / 0.19 / 0.07.
**Same turn (owner, 2026-12-18: the same turn matters, not the next).** Two gaps in the after-Griselbrand check fixed, now
standard in pipe37 (CONV_EXTRA default `--led-loop --more-tutors --led-breach --breach-escape`):
- `--led-breach`: Lion's Eye Diamond pays for Underworld Breach (cracked while Breach is on the stack; the discarded hand is
  escaped later). Before, Breach had to be paid without the Diamond.
- `--breach-escape`: the tutor that found Breach is escaped for Brain Freeze (before, only Demonic Tutor was).
Main list, same 5 traces (H_base vs I_base): wins on the spot after Griselbrand **83.7% → 85.2%**; field +0.32. Consultation
with the fixes (H_base − H_cut): 0.48 field (was 0.52); on the spot 85.2% with it, 83.2% without.
What is left (15.5% of Griselbrand positions): 7.5% under two mana from all 35 cards (tapped out, no free mana drawn),
1.8% two to four, 6.2% five or more; 14.0% have the pieces in reach, 1.5% not. Not modelled yet: the graveyard from before
the attempt (rituals, tutors, Petal, Diamond cast earlier, escapable once Breach is out; the trace gives only its size);
at most ~1.5% of positions (Breach castable, no Diamond) could gain from it.
The next-turn code (env NEXT_TURN, `Rules::next_turn` / `pick_hand`) stays but is not used: next turn ~85% assemble before
the opponents' turn (life is spent by the draws, so no Griselbrand draws next turn).
**Owner decision (2026-12-18):** Personal Tutor cut for Pyroblast in the main list: too telegraphed in real games (the card
put on top tells the table the line). Not tested, by the owner's choice; the win-rate header of the list predates it.

## 25. Lands vs interaction (research/45_lands, rough, paired, 2026-12-18 ~5:35 PM)
Base N = main list with Pyroblast for Personal Tutor (research/37_focus/lists/N0.txt). Field (race before our turn alike):
Blazemire Verge → Curse of Opulence +0.02 ± 0.04 (tie); → Talisman of Dominance −0.19; Exotic Orchard → Flusterstorm −0.07
± 0.06 (near tie); + Thran Quarry → Swan Song −0.29; + Forbidden Orchard → Spell Pierce −0.47; + Starting Town → Mystical
Dispute −0.87. Each land past the first traded for a counter costs ~0.2-0.4 (turn-2 attempts fall 61.3 → 59.0%).
Kept: the main list as is. Curse and one Flusterstorm-for-a-land are free choices within noise.
Pending (owner asked to be reminded): a mulligan sweep: when to keep an unprotected turn-1/turn-2 win by hand stage.
**Owner decision (2026-12-18):** Blazemire Verge → Tarnished Citadel in the main list (and N0.txt); not tested.
**Owner decision (2026-12-18):** Lim-Dûl's Vault → Deadly Rollick in the main list (Vault mostly set up turn-3 attempts: 52 of 84 casts in 2000 traced games); not tested. Earlier rough screen in Personal Tutor's slot: Rollick −1.10 field (removal of opposing creatures is barely modelled).
**Two lists (owner, 2026-12-18):** `decks/custom/poly_rog_main.txt` = Main list (owner's): Pyroblast, Tarnished Citadel, Deadly Rollick; `decks/custom/poly_rog_math.txt` = Main list by the numbers (Personal Tutor, Blazemire Verge, Lim-Dûl's Vault). Rough: owner's −0.84 field (turn-2 attempts +0.7, turn 3 −0.9, same-turn after Griselbrand −1.1).
**Remora + Rhystic (2026-12-18, rough, owner's list):** Exotic Orchard → Mystic Remora, Thran Quarry → Rhystic Study: −0.41 ± 0.10 field (draws 2/1 per cycle), −0.39 ± 0.06 (3/2); 3farm_removal −0.33 / −0.30. Turns 1-3 only: their later value is not counted.
**Owner's list (2026-12-18):** Blackcleave Cliffs → Mystic Remora, Luxury Suite → Rhystic Study (not tested; the same swap for Exotic Orchard / Thran Quarry was −0.4 field).
**Vexing Bauble (owner's list O = research/37_focus/lists/O.txt, rough):** Exotic Orchard → Vexing Bauble −0.08 ± 0.12 field, −0.10 ± 0.08 3farm_removal (tie); turn-2 attempts 61.6 → 60.9. Owner's list O: 45.70 field / 30.74 3farm_removal.
**Owner's list:** Exotic Orchard → Vexing Bauble adopted (test copy research/37_focus/lists/O2.txt = run O_bauble).

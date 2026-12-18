# research/29_audit: other decisions resting on a stale basis or a wrong card model

2026-12-18. A read-only audit of research/13-27, the two lists and the engine, looking for mistakes of the same kinds as
Tainted Pact (a cut never re-tested) and Flare of Duplication (a card modelled narrower than it is). Left out on purpose,
because research/28 handles them: Flare of Duplication, Tainted Pact in the Poly-Reanimator, the field pod itself.

Nothing in `src/`, `after/`, the deck files or research/28 was changed. One small engine run was made: a 4,000-game trace of
the Poly-Reanimator (`run.exe`, 4 threads, 30 s). Everything else is read from existing outputs:
- the research/21 dumps of the research/26 runs (`P7a_wwr`, `NF_wwr`);
- the research/21 cut screens;
- the Blue Farm lists in research/10.

The tallies are glue in this folder: `class_tally.py`, `tutor_timing.py` and `bare_tutor.py`.

**List names:**
- **Poly-Reanimator**: P7a, `decks/custom/poly_rog_final_v2.txt`.
- **Hybrid**: NF, `decks/custom/poly_rog_final.txt`.
- **Poly-Reanimator + Ad Nauseam**: P8d.

## Summary

The ranked list is in section 1. The three clearest cases:
- **Scheming Symmetry is modelled as Imperial Seal.** The model counts it at +0.94; its real worth may be near zero or below.
- **Our protection answers Otawara and Orcish Bowmasters in the removal pods.** It cannot, in real play.
- **Tutors can never fetch protection.** 13.5 % of the Poly-Reanimator's attempts go off bare while an unused tutor sits in
  hand.

**The Necropotence verdict is fragile.** The Poly-Reanimator leads the Hybrid by +0.41. That margin is about the size of one
tuning round, and both lists were tuned under the old mulligans. Most of the gaps found here push towards the Hybrid when
they are fixed (section 2).

## 1. Ranked list (clear cases first)

### 1. Scheming Symmetry is simulated as Imperial Seal, so the opponent's free tutor is ignored (kind (c))

**Where.**
- `tools/kinds.js:158` (and `src/sim/tables.rs:240`) maps `'Scheming Symmetry': 'SEAL'`, the same kind as Imperial Seal.
- `expand.rs` (`VAMP | MYSTICAL | SEAL`, ~l.841) treats it as "main phase, tutor to the top".
- It is in both lists. The research/21 cut screen of the Hybrid values it at **0.94**, more than Imperial Seal (0.86); see
  `research/21_exploration/cut_screen_NF.txt`.
- In the Poly-Reanimator it was never screened: the research/21 screen of the Poly-Reanimator + Ad Nauseam left out every
  card worth 0.5 or more.

**Why it is wrong.** The real card reads "Choose two target players. Each of them searches their library for a card, then
shuffles and puts that card on top." The two targets must be different players, so an opponent always gets a tutor. That
card goes on top of their library and they draw it before our next turn.
- The trace (`tutor_timing.py`) shows the Seal kind tutoring on a turn before the attempt in **20.5 %** of the
  Poly-Reanimator's games. It is never used on the attempt turn itself.
- Imperial Seal and Symmetry share the kind, so about **10 % of games** use Symmetry before an attempt.
- In every one of those games, one Blue Farm opponent has had a free tutor before our attempt. They can fetch Force of Will,
  Fierce Guardianship or Pact of Negation for our attempt, or Oracle / Consultation to race us.

**Direction and size.** The model overrates Symmetry in both lists. Rough cost:
- 10 % of games, times a 0.3-0.4 chance the attempt would have resolved, times a 0.4-0.7 chance one more free answer stops
  it, times about 0.8 after-value, times a 0.5-1 chance the opponent spends the tutor on an answer.
- That gives about **0.5 to 2 points**, against the +0.94 the model credits.
- So the real card is worth somewhere around -1 to +0.4.
- It is a cut candidate in both lists, and the obvious slot for Tainted Pact in the Poly-Reanimator.

**Re-test.**
1. Cheap first step: include Symmetry's slot in research/28's Pact screen. Run Poly-Reanimator: Symmetry → Tainted Pact
   (real card), and Symmetry → Dispel. Do the same in the Hybrid: Symmetry → Swan Song. Use the Poly-Reanimator's V table,
   3farm_removal and field_removal, stand-ins as usual.
2. Then the proper fix in the engine: a `--symmetryGift` switch. When the Seal kind is Symmetry and it was cast on a turn
   before the attempt, give the attempt one more free stop, drawn from the opponents' free-counter share. Re-screen Symmetry
   in both lists with it.

### 2. Every piece of our protection answers Otawara and Orcish Bowmasters (kind (c))

**Where.** `after/src/pod.rs`, `one_trial`: the removal (`REMOVAL_1`, `REMOVAL_2` = Bowmasters, and `ota`) is added to the
same untyped `paid` pile as the counterspells. `src/bin/optimize.rs` `fight` (l.181) then lets each of our pieces cancel any
one stop. Proteus Staff in play is class 11 in `class_rule`, so only removal stops it, and the warned-Staff table counts
Otawara and bounce as its answers.

**Why it is wrong.** The research/10 Blue Farm lists play Otawara in 45 of 48 and Bowmasters in 40 of 48. These, with
Chain of Vapor (47), Into the Flood Maw (44) and Snapback (44), are nearly all their removal.
- **Otawara's channel is an ability.** Only Deflecting Swat and Redirect Lightning can deal with it. Force of Will, Pact,
  Fierce Guardianship, Daze, Misdirection, Mental Misstep, the one-mana blue counters, An Offer You Can't Refuse, Pyroblast,
  REB, Ricochet Trap and Defense Grid cannot.
- **Bowmasters is a creature spell whose ping is a triggered ability.**
  - Force of Will, Pact, Daze, Swat, Redirect Lightning and Defense Grid (a tax) can stop it.
  - Fierce (noncreature only), Offer, Swan Song, Dispel, Flusterstorm, Misdirection (Bowmasters has no target), Misstep (mana
    value 2) and the blasts (it is black) cannot.
- About 35-40 % of the removal cards in their lists are these two.

**Direction and size.**
- **Overall:** protection on the polymorph-type attempts is overrated in 3farm_removal, the ranking pod. Rough size 0.3-1.0
  points per list.
- **The Poly-Reanimator** has 64.5 % of its games on removal-vulnerable attempt classes (polymorphs, Lukka, Beseech into a
  polymorph, Staff). The Hybrid has 55.7 % (`class_tally.py`). The Poly-Reanimator also has Proteus Staff (5.9 % of games).
- **Effect of the fix on the verdict:** the gap moves 0.05-0.2 towards the Hybrid.
- **Effect on cards:** it devalues Proteus Staff most (item 6), and relatively raises Deflecting Swat and Redirect Lightning,
  the only real answers to Otawara.

**Re-test.** This needs an engine change:
- Give the pod cell a fourth count, "uncounterable stops" (Otawara; Bowmasters as a separate "creature" stop).
- In `fight`, only Swat, the redirects that can target abilities (Redirect Lightning), and against Bowmasters also Force of
  Will, Pact, Daze and Grid may cancel them.
- Then rerun both lists, full, in 3farm_removal and field_removal, and rerun Staff → Dispel in the Poly-Reanimator.

### 3. Tutors can never fetch protection (kind (b), the Flare kind)

**Where.** `src/sim/mod.rs:922-931` (`wt_any`, `wt_is`, `wt_so`) and `tools/kinds.js:205-207` (`WANY_ORDER`, `WIS_ORDER`).
- What the model lets a tutor find: the win spells, rituals, rocks, a few lands, Entomb and the Breach pieces.
- What it never lets a tutor find: Force of Will, Pact of Negation, Fierce Guardianship, Deflecting Swat, Daze, Misdirection,
  one-mana counters, blasts or Defense Grid.
- This holds for every tutor in both lists: Vampiric, Mystical, Imperial Seal, Symmetry, Demonic Tutor, Diabolic Intent,
  Wishclaw, Gamble, Beseech, and the Hybrid's Tainted Pact.

**Why it matters.** Under research/25's values a bare turn-2 polymorph is worth 0.21 and one with a free counter 0.45. With
the attempt already in hand, tutoring for Pact of Negation or Fierce is often the best real play. Those two are free to cast,
so only the tutor's own mana is needed.
- The trace (`bare_tutor.py`) shows 52 % of the Poly-Reanimator's attempts are bare.
- **13.5 % of all attempts are bare with an unused tutor still in hand**, mostly on turn 2.

**Direction and size.**
- Both lists are undervalued. If a quarter to a half of those games could have fetched a free counter, that is +0.7 to 1.4
  points of V. The real gain is smaller, because mana and timing limit it.
- The effect on the verdict is close to neutral.
- It does bias card choices:
  - It undervalues tutors against protection and speed: Diabolic Intent is the weakest card of both lists at 0.22-0.24.
  - It biases research/26's protection-for-speed screen.
  - It biases the mulligan values of hands holding an attempt plus a tutor.

**Re-test.** This needs an engine change:
- When the hand already holds a castable attempt, add the protection kinds to `wt_any` (and the instants among them to
  `wt_is`). Vampiric, Mystical and Seal put the card on top, so it arrives for next turn's attempt.
- Then rerun the cut screens of both lists (quick, the new mulligans), and research/26's swap screen.

### 4. "Hold Demonic Consultation" was carried from the Hybrid to the Poly-Reanimator, and the engine cannot play the real early line (kinds (a) and (d))

**Where.**
- research/23 (`README.md:24-26`) measured Consultation held against cast early **only in the Hybrid**: early cost about 0.5.
- The Poly-Reanimator's header (`poly_rog_final_v2.txt:11-12`) applies the rule there.
- With `--consultSafe` (the default), the engine's Consultation can only name Necropotence or a Breach piece:
  - `src/sim/expand.rs:383` and `:857`;
  - `src/sim/mod.rs:931-933`, `wt_cs`.

**Why it is stale.**
- In the Hybrid, an early Consultation names Necropotence.
- In the Poly-Reanimator there is no Necropotence, so the engine's early Consultation can only name Breach pieces. That is
  useless before Griselbrand.
- The real early play (name Polymorph or Transmogrify on a turn-2 or turn-3 hand without an attempt) has never been
  simulated for this list under the current model. The last related number is research/15's polymorph-only B0 (held +0.21
  over cast). It came before consultSafe, before Otawara, and under the old mulligans.
- This is the Consultation analogue of the Tainted Pact case.

**Direction and size.** The sign is unknown. The cost of casting early is losing the after-Griselbrand Consultation (0.35-0.5
held, research/23) plus a ~7 % chance of exiling Griselbrand. A selective use (only when no other attempt is reachable) is
probably positive. Expect ±0.3.

**Re-test.**
- Lists: the Poly-Reanimator with the real Demonic Consultation instead of the Peer into the Abyss stand-in, `--consultSafe
  false`, everything else as research/26.
- Pods: quick, then full in 3farm_removal and field_removal.
- If the naive engine play loses by less than ~0.3, a policy "cast early only if no attempt this turn or next" is worth
  building.

### 5. Both finalists were tuned under the old mulligans; the verdict compares two lists that were not re-tuned (kind (a))

**Where.** Every swap that built the Poly-Reanimator and the Hybrid was measured under the old mulligans:
- the Poly-Reanimator: P4a → P5e → P7a (research/20 l.72, research/21 l.181-185);
- the Hybrid: N4a → NF (research/21 l.19-21).

research/25 then changed the rule and the scores moved by +3.3 to +4.0 points. Under the new rule only one quick screen was
run: research/26's protection-for-speed screen (l.185-206), Spell Pierce / Commandeer / Bauble / Force of Negation into a
few slots. There was no cut screen and no add screen.

**Why it is stale.** research/26 itself says the rule changes what is kept: Necropotence sevens are thrown back unless a free
counter backs them. So the Hybrid's Necropotence package and its counters may want a different shape. research/21's
"nothing to cut in the Necropotence package" was measured under the old rule. One tuning round moved the lists by
+0.24 to +0.37, and the verdict margin (+0.41, +0.37 with the race) is about the same size.

**Direction.** Unknown; it could go either way.

**Re-test.**
- Quick cut screens of both lists under the new mulligans, with each list's own V table and `--race-before`.
- Then an add screen into the five weakest slots of each, and the top three swaps at full size.
- Then compare tuned against tuned.
- Do it after items 1-3, so the screens use the corrected models.

### 6. Proteus Staff in the Poly-Reanimator stays on a -0.03 margin that items 2 and 11 bias (kind (c))

**Where.**
- research/26 swap screen (`README.md:188`): Staff → Spell Pierce -0.03 / -0.08 / -0.21 (quick, ±0.03-0.09).
- Earlier worth 0.23 (research/21 screen of the Poly-Reanimator + Ad Nauseam, old mulligans).

**Why it is biased.**
- Item 2: the Staff's main answers are Otawara and bounce, and the model lets our counters cancel Otawara.
- Item 11: the mask lends a one-mana counter the same spare mana as a blast. Its cap of one blue one-mana counter per attempt
  sits the other way.
- The Staff is also a slow line: research/26's guide gives a bare Staff line a V of 0.17.
- The owner allows cutting it.

**Direction and size.** Staff is overrated by perhaps 0.05-0.2. A one-mana counter or a tutor probably beats it.

**Re-test.**
- After item 2's fix: the Poly-Reanimator with Staff → Dispel. Dispel is unconditional against instants, the most faithful
  card for this lump.
- Also Staff → Tainted Pact (check that research/28's TP lists cover this slot).
- Quick, then full, in 3farm_removal and field_removal.

### 7. Ad Nauseam is scored with the polymorph-mix table (kind (b))

**Where.** `src/sim/ww.rs:36`: `attempt_class_of` falls through to class 0 ("poly") for Ad Nauseam. In
`after/src/pod.rs` `one_trial`, class 0's paid pile adds creature removal and, 39 % of the time, the red blasts.

**Why it is wrong.** Ad Nauseam is a black instant that targets nothing.
- Removal on Rograkh and Pyroblast / REB cannot stop it.
- It is also castable in the last opponent's end step. That is not modelled (item 12).
- Its cards are put into the hand, not drawn, so Bowmasters is no threat to it after it resolves.

**Direction and size.** The Poly-Reanimator + Ad Nauseam (-0.25 against the Poly-Reanimator under the new mulligans,
research/26 l.97) is scored too low. Maybe 0.1-0.2, which could make it a tie.

**Re-test.**
- Engine: map Ad Nauseam to its own class. Base it on class 9 (counterspells, all five one-mana counters, no blast, no
  removal, no Misstep).
- Rerun the Poly-Reanimator + Ad Nauseam against the Poly-Reanimator, full, in 3farm_removal and field_removal, with the
  Poly-Reanimator's V table and `--adn-fix`.

### 8. The Necropotence model wins only through Borne Upon a Wind or Final Fortune, then Breach (kind (b), Hybrid only)

**Where.**
- `after/src/necro.rs:186-260`: the only enablers are Borne and Final Fortune. `main_win` and the Fortune turn call
  `wins_x`.
- `after/src/rules.rs:290`: `wins_x` is the Breach + Lion's Eye Diamond + Brain Freeze line only.

**Why it is narrow.** Necropotence's cards meet the deck's own plan, and the model never uses it:
- On the big turn's main phase, in Final Fortune's turn, or under Borne's flash:
  - Rograkh plus a polymorph;
  - Entomb plus Reanimate / Animate Dead / Exhume / Shallow Grave.
- At instant speed in the Necropotence end step: Chaos Mutation, Divergent, and Entomb + Shallow Grave.
- In the Hybrid's research/21 conversion, the Necropotence resolutions end like this:
  - 52 % win;
  - **32 % "enabler cast, no win (mana or pieces)"**;
  - 15 % "no enabler".
- Some of those losses would win through Griselbrand. Life limits it: Necropotence and Griselbrand both cost a life a card.

**Direction and size.** The Hybrid is undervalued. Necropotence is 13 % of its games and resolves about half the time, so a
few points more of Necropotence wins is +0.1-0.3 for the Hybrid. research/26 already calls the Necropotence value "the
weakest link of the verdict".

**Re-test.**
- In `necro_core_c`, add the Griselbrand routes: polymorph with Rograkh in play, or Entomb plus a reanimation spell, with
  the mana of the line.
- Value them by the Griselbrand after-model, at the life left.
- Reconvert the Hybrid's research/26 runs and re-rate with the cycle model (central, low, high).

### 9. Opposition Agent, Lavinia and Dispel are missing from the Blue Farm model (kind (e))

**Where.** `after/src/pod.rs` constants (l.8-24) have no flag for them. In the research/10 lists:

| Card | Blue Farm lists | What it does to us |
|---|---|---|
| Opposition Agent | 17 of 48 | Flash, {2}{B}. On Entomb it exiles Griselbrand for the whole game. It steals every tutor's card (Demonic Tutor, Vampiric, Mystical, Seal, Gamble, Wishclaw, Intent, Beseech) and our fetches. Polymorphs, Staff and Lukka reveal rather than search, so they are safe. |
| Lavinia, Azorius Renegade | 10 of 48 | {W}{U}, cast on their turn 1-2. It counters every spell cast without mana: free Rograkh, Moxen, Petal, Lion's Eye Diamond, Force of Will, Pact, Fierce, Misdirection, Daze. It forbids noncreature spells of mana value above our land count: every polymorph on turns 1-3, and Necropotence on turn 2. Entomb and the reanimation spells (mana value 1-2) still work. |
| Dispel | 17 of 48 | {U}, counters an instant: our counterspells, and our instant attempts (Chaos Mutation, Divergent, Shallow Grave, Goryo's). |

**Direction.**
- Opposition Agent favours the Hybrid: its Necropotence line does not search, and the Poly-Reanimator leans harder on
  Entomb (25 % of games against 22 %).
- Lavinia favours the reanimation-heavy Poly-Reanimator: it has the fifth reanimation spell, Goryo's, and no Necropotence to
  lose.
- Dispel is a small pessimism for both, slightly larger for protection-heavy hands.
- Each is roughly 0.1-0.3 for the verdict. Opposition Agent and Lavinia partly cancel.
- Entomb's very high worth (2.3-2.7) is overrated by Opposition Agent's absence.

**Re-test.** In the pod model:
- Opposition Agent: a paid stop (three mana, the q chance) for attempts that used Entomb or a tutor that turn. The engine
  must log "Entomb or tutor this turn" in the result word.
- Lavinia: a permanent seen on the opponents' turns 1-2. With it, classes 2-6, 8 and 10 fail on turns where our lands are
  fewer than the spell's mana value, and free Rograkh costs {2}.
- Dispel: a paid stop for instant attempts, and an answer to our protection.
- Regenerate 3farm_removal and rerun both lists.

### 10. The field's stax and graveyard hate are passive in research/28's field pod (kind (e))

**Where.** research/27 `README.md:52-53` gives these field shares, all of lists:

| Card | Kind | Share of field lists |
|---|---|---|
| Endurance | graveyard hate | 14.1 % |
| Deathrite Shaman | graveyard hate | 14.7 % |
| Dauthi Voidwalker | graveyard hate | 3.5 % |
| Grafdigger's Cage | graveyard hate | 8.4 % |
| Drannith Magistrate | stax | 8.5 % |
| Deafening Silence | stax | 8.9 % |
| Vexing Bauble | stax | 25.1 % |
| Opposition Agent | stax | 15.4 % |

research/27 l.59 and research/28's progress say non-Blue-Farm decks count as passive except for Swords, Snuff Out, Bolt and
Silence.

**Direction.**

| Card | What it hurts | Which list it favours |
|---|---|---|
| Endurance, Deathrite, Dauthi | reanimation only | the Hybrid, which has Necropotence |
| Drannith | Rograkh and Silas from the command zone, so every polymorph and Staff line | the Hybrid, then reanimation |
| Grafdigger's Cage | reanimation and polymorphs (library), and Breach | the Hybrid slightly (Necropotence) |
| Vexing Bauble (opponents') | free Rograkh, Moxen and free protection | neither: it hurts both |
| Deafening Silence | ritual turns | neither: it hurts both |

Net: the field verdict moves towards the Hybrid, perhaps 0.1-0.4.

**Re-test.** In research/28's field mode, give these cards flags:
- graveyard hate: a free or paid stop for classes 7 and 12 and Entomb;
- Drannith: blocks classes 2-6, 8, 10 and 11 when seen before our turn;
- Bauble: a tax of {2} on Rograkh, and our free pieces off.

Then rerun both lists on field_removal.

### 11. The protection mask double-counts cards and mana (kind (c), small)

`src/sim/mod.rs` `backup_mask` (l.436-483) has three faults:
- **Pitch cards.** Force of Will and Misdirection need `blue >= 2` (l.456). The blue count includes protection that is also
  counted on its own (Swan Song, Pact, the other pitch card). For example, Force of Will plus Swan Song with one spare {U}
  counts both, but Force must exile the Swan Song. Force of Will plus Misdirection with no other blue card counts both.
- **Spare mana.** The one-mana blue counter and the red blast are each checked against the same spare mana
  (`can(0,1,0)`, `can(0,0,1)`, l.473-474). One spare mana therefore counts two cheap counters.
- **The other way:** only one blue one-mana counter (and one blast) is ever counted (`prot_cell`, `ww.rs:43-48`). This
  matters only with two spare mana (9 % of attempts).

Net: the mask is a little generous, more so for the Poly-Reanimator. It has fewer spare blue cards to pitch: no Dispel,
Flusterstorm or Borne.

**Re-test.** Make the mask consume fodder and mana jointly. Then rerun both lists (quick) and research/26's
protection-for-speed screen.

### 12. Instant-speed plays in the last opponent's end step are not modelled (kind (b); known since research/21 §5)

The cards that miss this are Entomb, Vampiric, Mystical, Goryo's, Shallow Grave, Chaos Mutation, Divergent, Tainted Pact,
Consultation and Ad Nauseam. It undervalues these instants against the sorceries (Imperial Seal / Symmetry, Personal Tutor,
Reanimate, Animate Dead, Polymorph). It is roughly neutral between the lists; Goryo's is in the Poly-Reanimator only.
Re-test: research/21 §5's design.

### 13. Wishclaw Talisman: the opponent never gets it (kind (c), small)

`expand.rs` ~l.1030 removes the Talisman and gives no one a tutor. In the trace, Wishclaw tutors on a turn before the attempt
in only 1.0 % of games (5.65 % on the attempt turn). The overrating is under 0.05. No re-test is needed unless item 1's gift
switch is built; then apply it here too.

### 14. Other narrow models: small, no decision hangs on them

| Card | What the engine misses | Note |
|---|---|---|
| Jeska's Will | Its second mode (exile the top three, play them this turn). With Rograkh out it is always both modes. | Kept anyway as a ritual; only the mulligan values move. |
| Borne Upon a Wind | It is a dead blue card before Necropotence. The real card is a {1}{U} cantrip that lets the sorcery polymorphs be cast at instant speed. | Hybrid only; slightly undervalues it. |
| Reality Scramble | Its retrace, after a Gamble discard. | |
| Forbidden Orchard, Swan Song | The Spirit and the Bird they give an opponent would be a legal second target for Divergent. | |
| An Offer You Can't Refuse | The two Treasures it gives the opponent, which could pay for a second paid answer. | That one is the other way: the engine is generous. |

### 15. Blazemire Verge counts red as always available (kind (c), trivial)

The real card's red needs a Swamp or Mountain (`kinds.js:175-178`; research/21 flags it). It was adopted at +0.01 over
Sulfurous Springs, so the real swap is about level. Not worth a run.

### 16. Speculative, for the owner's ruling rather than a run

- **Bowmasters after Griselbrand resolves.** On the battlefield it pings for each card drawn: one Griselbrand draw-seven
  gives seven damage, enough to kill him. Necropotence and Ad Nauseam put cards into the hand, so they are immune. This
  conflicts with the owner's rule "removal does not matter against a resolved Griselbrand". If the owner wants it modelled,
  it favours the Hybrid.
- **The Griselbrand-in-hand mulligan rule** ("mulligan unless it can cast Necropotence") was written for the Necropotence
  lists. In the Poly-Reanimator, Griselbrand + Lion's Eye Diamond + Exhume or Shallow Grave is a real line, and the engine
  can play it (`NEED_GY`). It shows up in about 1 % of sevens, so it is worth under 0.1. It is the owner's rule; ask before
  changing it.

## 2. Which way each gap pushes Poly-Reanimator vs Hybrid

| Item | Pushes towards | Rough size on the verdict |
|---|---|---|
| 2 Otawara / Bowmasters answered by everything | Hybrid (the Poly-Reanimator has 9 points more of its games on removal-vulnerable classes, plus the Staff) | 0.05-0.2 |
| 8 Necropotence model only through Borne / Fortune → Breach | Hybrid | 0.1-0.3 |
| 9 Opposition Agent | Hybrid | 0.05-0.2 |
| 9 Lavinia | Poly-Reanimator | 0.05-0.15 |
| 10 Field graveyard hate, Drannith | Hybrid | 0.1-0.4 (field pod only) |
| 16 Bowmasters on Griselbrand (if the owner wants it) | Hybrid | unknown |
| research/25's own caveat: turn-3 attempts overrated | Hybrid | the lists tie at x0.66 |
| 4 Consultation early in the Poly-Reanimator | Poly-Reanimator | 0-0.3 |
| 7 Ad Nauseam class (the Poly-Reanimator + Ad Nauseam) | Poly-Reanimator + Ad Nauseam | 0.1-0.2 |
| 1 Symmetry, 3 tutors-for-protection, 11 mask, 12 end-step plays | about neutral (both lists) | - |
| 5 both lists un-retuned | either | ±0.3 |

Most of the one-sided items favour the Hybrid. The +0.41 for the Poly-Reanimator should be read as "about a tie" until items
1, 2, 5 and 8 are done.

## 3. Checked and found sound (no action)

- **Stand-ins (kind (d)).** The only stand-in error found is research/22's. It is known and was corrected by research/23.
  Every simulated list in research/18-26 that is meant to hold Consultation or Pact uses Peer into the Abyss / Yawgmoth's
  Will; the polymorph-only P0 casting its real Pact early is by design. The after-model maps the stand-ins back to the real
  cards (`after/src/main.rs:89`). Item 4 is the one stand-in assumption that was never tested.
- **Combined swaps.** Some swaps were measured only together: research/14's Burnt Offering + Mox Opal, research/18's N3 and
  P2, and research/21's P5e (four swaps).
  - Burnt Offering and Mox Opal are protected by the owner's ritual and fast-mana rules.
  - The P5e swaps have since been tested singly in reverse. research/26 measured Diabolic Intent → Spell Pierce at -0.19
    (Dispel → Intent came in with P5e), and research/21's cut screen of the Poly-Reanimator + Ad Nauseam (a single list,
    not P7a's own) covers Animate Dead, Phyrexian Tower and Verge.
  - The N3 swaps were re-measured on N3 and later lists.
  - P2's Rain of Filth → Entomb + Tainted Pact → Reanimate is research/28's case.
- **Measurements from before a fix that were later redone.**
  - Goryo's -0.87 (redone after the class fix: -0.23, then adopted on the Poly-Reanimator side at 0.28).
  - Animate Dead -0.17 and Necromancy -0.24 (both redone in research/21).
  - Ad Nauseam's "tie" (redone with `--adn-fix`, and research/26 under the new mulligans; but see item 7).
  - The no-depletion -0.73 (research/23, -0.16; research/26, -0.36).
- **Paradise Mantle vs Jeweled Amulet.** Measured in the old research/18 lists. The Poly-Reanimator's Amulet was later cut
  for Animate Dead in a measured swap (research/21).
- **The one-mana blue counter lump.** Swan Song, Dispel and Flusterstorm are near-equal in real play on our turns.
  - All of Blue Farm's counters and nearly all its removal are instants.
  - Our turns carry a high storm count, so Flusterstorm's copies make its "unless they pay {1}" close to a hard counter.
  - The lump is fair, except against Bowmasters and Otawara (item 2).
- **Lands with abilities** (Gemstone Caverns, Phyrexian Tower, Crystal Vein, Thran Quarry, depletion lands, Ebon Stronghold,
  Luxury Suite and Blackcleave Cliffs read as untapped B/R, Starting Town) are modelled correctly for turns 1-3, apart from
  Verge (item 15).
- **Gamble, Beseech, Lukka, Diabolic Intent, Culling the Weak, Phyrexian Tower:** sacrifice, random discard, bargain and the
  -2 timing match the real cards closely enough. Their only narrowness is the tutor target list (item 3).

## Files

- `README.md`: this report.
- `class_tally.py`: attempt classes and protection shares from the research/26 dumps (`P7a_wwr`, `NF_wwr`).
- `tutor_timing.py`: in a `run.exe --trace` file, when the Seal kind and Wishclaw tutor relative to the attempt.
- `bare_tutor.py`: bare attempts holding an unused tutor.

The 4,000-game trace was made with:

```
target/release/run.exe --deck research/21_exploration/lists/P7a.txt --keepProt 1000 --kinds 1 --trace 4000 --seed 777 \
  --threads 4 --powderLondon true --winWeights research/25_win_weights/ww_P7a_3farm_removal.json --mullValues <P7a_wwd's>
```

The trace itself was not kept; it is in the session scratchpad.

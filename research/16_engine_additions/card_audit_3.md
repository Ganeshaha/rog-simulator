# Card audit 3: tutors, polymorph effects, protection

Read-only audit of 37 cards against the Oracle text, mana cost and type line in `data/cards.json`. All 37 are in
`data/cards.json`. Sources checked: `tools/kinds.js`, `src/sim/{mod,expand,game}.rs`, `after/src/{rules,necro,trace}.rs`,
`src/bin/optimize.rs` (resist table), `research/10_opponents/{scenarios,resist,pod}.py`, `research/15_review/recommended.txt`
and `research/15_review/lists/B1.txt`.

Confirmation run: `run.exe --deck research/15_review/lists/B1.txt --games 4000 --threads 4`, traced. B1 attempt mix: Polymorph 36.4%,
Transmogrify 24.8%, Divergent 13.4%, Reality Scramble 9.3%, Proteus Staff 6.9%, Lukka 6.1%, Chaos Mutation 3.1%, via Beseech 6.6%.
The scratch trace was deleted afterwards.

Impact scale: **none**, **small**, **could change a card choice**.

---

## ERRORs

### E1. Redirect spells are counted as answers to counterspells (could change a card choice; depends on a ruling, verify)

**Where:**
- `tools/kinds.js:166,170`: Redirect Lightning and Ricochet Trap are mapped to `BLAST_R`, the same kind as Pyroblast.
- `tools/kinds.js:248`: Deflecting Swat (`P_SWAT`) and Misdirection (`P_MISDIR`) are "free" backup.
- `src/sim/mod.rs:428,430,446`: all four count for any attempt.
- `src/bin/optimize.rs:105-106`: Swat and Misdirection go into `strong`, the same bucket as Force of Will. Redirect Lightning and Ricochet Trap go into `cheap`, the same bucket as Swan Song.
- `src/bin/optimize.rs:161` (`fight`): each of our cards in those buckets answers one opposing counterspell, whatever it is.

**Card text:**
- Deflecting Swat: "You may choose new targets for target spell or ability."
- Misdirection: "Change the target of target spell with a single target."
- Redirect Lightning: "As an additional cost to cast this spell, pay 5 life or pay {2}. Change the target of target spell or ability with a single target."
- Ricochet Trap: "If an opponent cast a blue spell this turn, you may pay {R} rather than pay this spell's mana cost. Change the target of target spell with a single target."

None of these counters anything. Against a counterspell aimed at our attempt, a redirect only helps if the counterspell can be pointed at another spell. A spell cannot target itself (CR 115.5), so the only other spells on the stack are our attempt and the redirect itself.

Whether a resolving redirect may name itself as the new target is a rulings question. The Oracle text in `data/cards.json` does not settle it, and I did not verify it here (no web). The usual cEDH reading is that Swat does nothing against a counterspell unless another spell of ours is on the stack. If that reading is right, all four fail in the common case.

They do work against single-target removal on Rograkh, which `scn_*_removal.json` counts: Swords, Path, Chain of Vapor and Snuff Out can be pointed at another creature. That needs another creature in play, which scenarios.py itself puts at 30% / 70% / 90% (`scenarios.py:42`).

**Game state:**
- T2, Rograkh in play, we cast Transmogrify holding Deflecting Swat. An opponent pitches Force of Will at Transmogrify.
- Stack: Transmogrify, Force of Will, Swat. Swat can only move Force of Will onto Transmogrify (no change) or onto Swat (disputed).
- The engine records "Deflecting Swat" as free backup (B1: 4.6% of attempts). `fight` treats it as a Force of Will of ours, so the attempt resolves.

**Why it matters:** B1 and recommended.txt both play all four (four protection slots). Dispel, Swan Song, Flusterstorm, Mystical Dispute or a second blast would be scored the same while really working. If the ruling goes the other way (a redirect may name itself), the current model is correct and this finding disappears.

### E2. Proteus Staff is scored as a counterable polymorph (could change a card choice)

**Where:**
- `src/sim/game.rs:823-825`: `rec.necro` is false for `PSTAFF`.
- `src/bin/optimize.rs:224` (`resolves`): every non-Necropotence attempt uses the "poly" table.
- `research/10_opponents/scenarios.py:48-51`: the KINDS table has no row for the Staff.

**Card text:** "{2}{U}, {T}: Put target creature on the bottom of its owner's library. … Activate only as a sorcery."

The win is an **activated ability**. Force of Will, Pact of Negation, Fierce Guardianship, Swan Song, Flusterstorm and the rest cannot counter it. Only removal on Rograkh in response, or a Stifle effect, stops it.

When the Staff is cast in the same turn, the artifact spell can be countered, but only by FoW, Pact, Fierce Guardianship, An Offer, Spell Pierce and Mindbreak Trap. Swan Song, Flusterstorm, Miscast and Dispel cannot (they need an enchantment, instant or sorcery). `PAID_POLY` counts all of them.

**Game state:** T1 Proteus Staff (3 mana). T2 activate it with {2}{U}. The resist table scores this as if three Blue Farm opponents could counter it with any free or one-mana counterspell. In reality only removal on Rograkh stops it.

**Size:** in the B1 trace there were 251 Staff attempts.
- 69 had the Staff cast on an earlier turn. These are uncounterable, and are scored against the full counterspell table.
- 182 cast it the same turn. For these, the one-mana stops in `PAID_POLY` mostly do not apply.

**Why it matters:** this biases against Proteus Staff, which the poly-core notes mark as cuttable, and against keeping it over another polymorph.

### E3. Lukka is scored as vulnerable to Flusterstorm, Miscast and Swan Song (small)

**Where:** `research/10_opponents/scenarios.py:52` and `resist.py:29`: `PAID_POLY = PAID_NECRO | {'Flusterstorm', 'Miscast'}`. PAID_NECRO already includes Swan Song. This set is applied to every non-Necropotence attempt, Lukka included.

**Card text:**
- Lukka is a "Legendary Planeswalker".
- Flusterstorm: "Counter target instant or sorcery spell unless its controller pays {1}."
- Swan Song: "Counter target enchantment, instant, or sorcery spell."
- Miscast counters an instant or sorcery.

None of the three can target Lukka. Like Necropotence, Lukka should only see An Offer, Spell Pierce and the Silences as paid stops.

**Game state:** T2 Lukka, with an opponent holding Flusterstorm and mana open. The model counts it as a live stop with chance q = 0.5, but Flusterstorm has no legal target.

**Size:** Lukka is 6.1% of B1 attempts. It is biased against Lukka, scaled by q (0.3 / 0.5 / 0.6).

### E4. Pact of Negation is free backup for Necropotence even when the win needs a later upkeep (small)

**Where:**
- `src/sim/mod.rs:427`: P_PACT is always usable.
- `after/src/necro.rs:64` (`fortune_turn`) and `:138`: the Final Fortune line is scored, and a free counter in hand is only recorded.

**Card text:**
- Pact of Negation: "At the beginning of your next upkeep, pay {3}{U}{U}. If you don't, you lose the game."
- Necropotence's cards arrive at the end step. The after-model wins either with Borne Upon a Wind that same end step, which is fine, or with Final Fortune's extra turn.
- Final Fortune's extra turn has an upkeep, where Pact asks for {3}{U}{U}.

**Game state:**
- T1 Necropotence, with an opponent's Force of Will answered by our Pact.
- End step: Final Fortune.
- Extra turn upkeep: Pact's trigger asks for 3UU with one or two lands, so we lose.

**Where it applies:** recommended.txt plays Necropotence, Final Fortune and Pact of Negation. B1 has no Necropotence. For polymorphs, the after-model wins in the same turn, so Pact is correct there.

### E5. A Beseech the Mirror that casts Necropotence is scored with the Necropotence table (small)

**Where:** `src/sim/game.rs:823-825`: `rec.win` is the free-cast card, so Necropotence goes to the "necro" table, whose paid stops exclude Flusterstorm and Miscast.

**Card text:** Beseech the Mirror is a Sorcery, and Flusterstorm counters an "instant or sorcery spell". The opponent can counter Beseech itself.

**Game state:** a bargained Beseech for Necropotence, with Flusterstorm open. The real chance of being stopped is higher than the Necropotence table says.

**Where it applies:** recommended.txt only (B1 has no Necropotence). Via Beseech is about 6–7% of attempts, of which a part is Necropotence.

### E6. after/ charges Imperial Seal's 2 life for Scheming Symmetry (small)

**Where:**
- `after/src/trace.rs:188` and `after/src/necro.rs:31` count lines containing "tutor with Imperial Seal".
- The engine logs the SEAL kind as "Imperial Seal or Scheming Symmetry" (603 such lines in the B1 trace). Both cards map to `SEAL` in `tools/kinds.js:158`.

**Card text:**
- Imperial Seal: "… You lose 2 life."
- Scheming Symmetry: "Choose two target players. Each of them searches their library for a card, then shuffles and puts that card on top." It has no life loss.

**Game state:** a B1 game that used Scheming Symmetry before a T2 Polymorph has 2 life too few in after/. At the margin, `acts = (40 - loss - 1) / 7` loses one Griselbrand activation. It is biased against lists with Scheming Symmetry, slightly.

### E7. Reality Scramble counts as a win with Silas Renn as the only creature (none today)

**Where:**
- `src/sim/expand.rs:601`: `n_cre` counts any creature.
- `src/sim/mod.rs:801`: need_cre is 1.

**Card text:** "Reveal cards from the top of your library until you reveal a card that shares a card type with that permanent." Silas is an Artifact Creature, so Reality Scramble on Silas stops at the first artifact card, not at Griselbrand.

**Game state:** Rograkh sacrificed to Culling the Weak and not recast, Silas in play, Reality Scramble cast: the engine counts a win. It never happened in 4,000 B1 games, because recasting Rograkh for {2} is always cheaper than Silas. Polymorph, Transmogrify, Lukka, Staff and Divergent on Silas are fine.

---

## Simplifications that could change a card choice

- **Divergent Transformations always has an opponent's creature as its second target** (README "Assumptions"; `src/sim/mod.rs:763-765`). The card says "Exile two target creatures."
  - In the B1 trace, 447 of 450 Divergent attempts had only one creature of ours: 50 on T1 as the second player, 371 on T2, 26 on T3. Every one relies on an opponent having a creature.
  - The repository's own guess for "another creature in play" is 30% / 70% / 90% on T1 / T2 / T3 (`scenarios.py:42`), used for the opponents' Misdirection and Commandeer.
  - Biased **for** Divergent, which is 13.4% of B1 attempts.
- **Defense Grid stops everything unless it is countered when cast** (`optimize.rs:173-175`). The card says "Each spell costs {3} more to cast except during its controller's turn". It is a tax, not a stop. Biased for, small (in play at 1.4% of attempts).

---

## Which of our cards can actually stop a blue counterspell aimed at our polymorph or Necropotence

| card | vs a blue counterspell | condition / note |
|---|---|---|
| Pyroblast, Red Elemental Blast | yes | {R}. Blue spells only; no use against Snuff Out, Swords, Deadly Rollick |
| Dispel | yes | {U}. Counters an instant |
| Swan Song | yes | {U}. They get a 2/2 flier |
| An Offer You Can't Refuse | yes | {U}. They get two Treasures, which can pay a Flusterstorm or Daze tax |
| Flusterstorm | soft | {U}. Fails if they pay {1} |
| Force of Will, Pact of Negation | yes | Pact: 3UU next upkeep (see E4) |
| Fierce Guardianship | yes | Only with our commander in play: Rograkh is still in play while the polymorph is on the stack |
| Daze | soft | Only with an Island in play; fails if they pay {1} |
| Mental Misstep | only vs mana value 1 | Flusterstorm, Swan Song, An Offer, Spell Pierce, the blasts, Misstep. Never vs FoW, Pact, Fierce or Mindbreak Trap. The resist table handles this; the engine's "free backup" share does not (documented) |
| Misdirection, Deflecting Swat, Redirect Lightning, Ricochet Trap | only with another spell to point it at | See E1. They work against single-target removal on Rograkh when another creature is in play |
| Flare of Duplication | not modelled | Hard cast {1}{R}{R}, a copy of their counterspell aimed at the original would counter it. Free by sacrificing Rograkh only works for Necropotence (a polymorph needs him) |

---

## Per-card table

Engine = `tools/kinds.js` + `src/sim`. after/ = `after/src`. File:line points at the main place.

| card | real cost and text (short) | engine | after/ | verdict | matters | file:line |
|---|---|---|---|---|---|---|
| Beseech the Mirror | {1}{B}{B}{B} sorcery. Bargain (sacrifice artifact, enchantment or token); exile a card; if bargained, may cast it free when its MV ≤ 4, else to hand | cost 1BBB; fodder artifact/enchantment/token; free cast if `KV ≤ 4` (Polymorph, Transmogrify, Scramble, Necropotence yes; Lukka 5, Chaos 5, Divergent 7 no); otherwise tutor to hand | cost 4 for any piece (free cast), Grasp +2 for the Oracle; bargain fodder not checked | correct engine; after/ biased for (fodder); pod model E5 | small | kinds.js:44, expand.rs:633-665, rules.rs:72,213 |
| Chaos Mutation | {3}{U}{R} instant. Exile any number of target creatures (different controllers); each controller reveals until a creature card, puts it onto the battlefield | cost 3UR, one creature of ours; cast in main phase only | n/a (Griselbrand in play) | correct (instant speed unused: biased against, tiny) | none | kinds.js:48 |
| Demonic Consultation | {B} instant. Name a card, exile top six, reveal until it, take it, exile the rest | top six checked (named card there = whole library gone); exiles what it passes; under --consultSafe only names Necropotence or Breach pieces | cost 1, chance 1 − 6/library | correct | none | game.rs:184-186, rules.rs:215-217 |
| Demonic Tutor | {1}{B} sorcery, any card to hand | 1B, to hand, shuffles | cost 2 | correct | none | expand.rs:828 |
| Diabolic Intent | {1}{B} sorcery; additional cost: sacrifice a creature; any card to hand | needs a creature, every sacrifice tried; Rograkh recast at +{2}; LED in response optional | cost 2, no creature check (Griselbrand can be sacrificed after his draws) | correct; after/ for, negligible | none | expand.rs:841-844 |
| Divergent Transformations | {6}{R} instant, undaunted (−1 per opponent): two target creatures exiled; each controller reveals until a creature card | cost 3R; MV 7 (not Beseech-able); second target an opponent's creature except T1 as starting player | n/a | simplification (documented), biased **for** | could change a card choice | mod.rs:763-765 |
| Gamble | {R} sorcery. Any card to hand, then discard a card at random | random discard from the real hand including the tutored card; no LED with it; keep minimum `gambleMin` | not used as a tutor after Griselbrand | correct engine; after/ biased against, small | small | game.rs:918-925 |
| Imperial Seal | {B} sorcery, card to top, lose 2 life | sorcery, top; life not tracked (documented) | 2 life | correct | none | expand.rs:815 |
| Lukka, Coppercoat Outcast | {3}{R}{R} planeswalker; −2: exile your creature, reveal until a creature with greater MV, put it in play | cost 3RR, MV 5, −2 at once on a creature of ours | n/a | engine correct; pod model ERROR E3 (against) | small | scenarios.py:52 |
| Mystical Tutor | {U} instant, instant or sorcery to top | upkeep or main; finds win spells that are instant or sorcery plus `WIS_ORDER`; not Necropotence or Lukka | direct for Brain Freeze, Grasp, Consultation, Pact; Breach via Demonic Tutor | correct | none | expand.rs:104-120, mod.rs:814 |
| Personal Tutor | {U} sorcery, sorcery card to top | main phase only; `wt_so` filters to sorceries (Chaos and Divergent excluded; the earlier instant error is fixed) | direct only for Grasp; otherwise via Demonic Tutor | correct | none | expand.rs:806, mod.rs:817 |
| Polymorph | {3}{U} sorcery; destroy target creature; its controller reveals until a creature card | 3U, one creature of ours | n/a | correct | none | kinds.js:47 |
| Proteus Staff | {3} artifact; {2}{U},{T}: creature to bottom, reveal until a creature; sorcery speed | cast 3, activate 2U while untapped, same turn or later | n/a | engine correct; pod model ERROR E2 (against) | could change a card choice | expand.rs:931-938 |
| Reality Scramble | {2}{R}{R} sorcery; permanent you own to bottom, reveal until a shared card type; retrace | 2RR, any creature of ours; retrace not modelled | n/a | ERROR E7 with Silas only (none today); retrace biased against, tiny | none | expand.rs:601 |
| Scheming Symmetry | {B} sorcery; two target players each tutor a card to top | as Imperial Seal; the opponent's tutor is ignored | 2 life charged wrongly (E6) | engine biased for, tiny; after/ ERROR E6 | small | kinds.js:158, trace.rs:188 |
| Tainted Pact | {1}{B} instant; exile from top until you take one, or two with the same name | digs, stops at the planned card or any card that keeps the line; Griselbrand exiled makes the polymorphs dead; duplicate-name stop not modelled (no basics in B1 or recommended) | cost 2, chance 1 | correct | none | game.rs:189-205 |
| Transmogrify | {3}{R} sorcery; exile target creature; reveal until a creature | 3R, one creature of ours | n/a | correct | none | kinds.js:47 |
| Vampiric Tutor | {B} instant, card to top, lose 2 life | upkeep or main; life not tracked (documented) | 2 life | correct | none | expand.rs:104-120 |
| Wishclaw Talisman | {1}{B} artifact, 3 counters; {1},{T}, remove a counter: card to hand; an opponent gains control; only during your turn | cast 1B; activate {1} in own main phase, removed from our battlefield after; the opponent's use of it ignored | cost 3, or 1 if already in play (`Wishclaw*`) | correct (opponent's tutor: biased for, tiny) | none | kinds.js:35, expand.rs:1004-1011 |
| Peer into the Abyss | {4}{B}{B}{B} sorcery (draw half the library); stand-in for a held Consultation | not in NAME2KEY: `BLANK_2` (black, like Consultation, so the same for Chrome Mox and Force of Will); keep priority 10 instead of 80, so it is bottomed first in mulligans and put back first by Brainstorm | `--standin` renames it Demonic Consultation; shares BLANK_2 with Burnt Offering, names drawn at random | correct use; slightly against the held Consultation | small | kinds.js (no entry), trace.rs:69-73 |
| An Offer You Can't Refuse | {U} instant; counter a noncreature spell; its controller gets two Treasures | 1-mana blue counter, plus "own-spell for Treasures"; the opponent's Treasures ignored | n/a | correct (small for) | none | kinds.js:108 |
| Daze | {1}{U}; alternative: return an Island; counter unless its controller pays {1} | free with an Island (duals or Island-typed lands); resist: works 75% | n/a | correct / judgment | none | mod.rs:431-433 |
| Defense Grid | {2} artifact; others' spells cost {3} more except in their turn | cast 2; protection from the battlefield; resist: stops everything unless countered when cast | in ARTS (Mox Opal count) | simplification biased for | small | optimize.rs:173-175 |
| Deflecting Swat | {2}{R}; free with a commander in play; choose new targets for a spell or ability | free with Rograkh or Silas in play; counted as a counterspell (strong) | in FREE_CTR (recorded only) | ERROR E1 (rules-dependent) | could change a card choice | mod.rs:430, optimize.rs:105 |
| Dispel | {U} instant; counter an instant | CTR_U, needs {U} | n/a | correct | none | kinds.js:170 |
| Fierce Guardianship | {2}{U}; free with a commander in play; counter a noncreature spell | free with a commander in play | in FREE_CTR | correct | none | mod.rs:430 |
| Flusterstorm | {U} instant; counter an instant or sorcery unless {1}; storm | CTR_U, counted as a hard counter | n/a | simplification biased for (soft) | small | kinds.js:166 |
| Force of Will | {3}{U}{U}; alternative: 1 life and exile a blue card | free with another blue card in hand; life not tracked | in FREE_CTR | correct | none | mod.rs:428 |
| Mental Misstep | {U/P}; counter a spell with MV 1 | free; engine "free backup" counts it fully (documented); resist: only vs one-mana stops and Missteps | n/a | engine biased for (documented); resist correct | small | mod.rs:427, optimize.rs:166 |
| Misdirection | {3}{U}{U}; alternative: exile a blue card; change the target of a single-target spell | free with another blue card; counted as a counterspell (strong) | in FREE_CTR | ERROR E1 (rules-dependent) | could change a card choice | mod.rs:428, optimize.rs:105 |
| Pact of Negation | {0}; counter; next upkeep pay {3}{U}{U} or lose | free, upkeep payment ignored | in FREE_CTR | correct for polymorphs; ERROR E4 for Necropotence + Final Fortune | small | mod.rs:427 |
| Pyroblast | {R}; counter if blue / destroy if blue | BLAST_R, {R} | n/a | correct (vs non-blue removal in the removal pods: for, small) | none | kinds.js:166 |
| Red Elemental Blast | {R}; counter a blue spell / destroy a blue permanent | as Pyroblast | n/a | correct | none | kinds.js:166 |
| Redirect Lightning | {R} + (5 life or {2}); change the target of a single-target spell or ability | BLAST_R: {R}, counted as a one-mana counter; life ignored | n/a | ERROR E1 (rules-dependent) | could change a card choice | kinds.js:170 |
| Ricochet Trap | {3}{R}, or {R} if an opponent cast a blue spell this turn; change the target of a single-target spell | BLAST_R: always {R}, counted as a one-mana counter | n/a | ERROR E1; {R} vs non-blue removal is wrong (for) | could change a card choice | kinds.js:166 |
| Swan Song | {U}; counter an enchantment, instant or sorcery; they get a 2/2 Bird | CTR_U | n/a | correct | none | kinds.js:166 |
| Flare of Duplication | {1}{R}{R} instant; alternative: sacrifice a nontoken red creature; copy an instant or sorcery | only free, sacrificing a red creature (Rograkh) to double a ritual: right values (Rain of Filth not doubled, Culling needs a second creature); never hard cast, never copies a tutor or an opposing counterspell | n/a | correct as modelled; unmodelled uses biased against | small | expand.rs:337-352, 138-156 |

---

## How the opponents' model classifies our attempts

`optimize.rs` has only two tables: "necro" for Necropotence and the natural Breach win, and "poly" for everything else.
`scenarios.py` refines the "poly" table with the KINDS shares for Commandeer and Misdirection.

| attempt | table | right? |
|---|---|---|
| Polymorph, Transmogrify, Chaos Mutation | poly; Commandeer and Misdirection need another creature; REB on the blue share (39%) | correct |
| Divergent | poly; Misdirection never (two targets) | correct (but see the engine assumption above) |
| Reality Scramble | poly; Commandeer and Misdirection always (another permanent we own) | correct |
| Lukka | poly | **E3**: Flusterstorm, Miscast and Swan Song cannot target it |
| Proteus Staff | poly (not in KINDS) | **E2**: the activation cannot be countered |
| Beseech the Mirror | poly, or necro when it casts Necropotence | **E5**: the Necropotence table ignores Flusterstorm and Miscast on the Beseech |
| Necropotence | necro (Swan Song, Offer, Spell Pierce, Silences; no removal) | correct |
| Reanimate | poly (removal counts) | already known wrong; Mental Misstep also hits it (MV 1), noted in scenarios.py |
| natural Breach | necro | biased for: Brain Freeze (a blue instant), the finisher and the Oracle are further spells to counter (0.0% of B1 attempts) |

Documented and not flagged: the opponents' Fierce Guardianship and Deflecting Swat are not counted (`resist.py:12`). This is biased for us on our turn 3.

Cards checked: 37 (all found in `data/cards.json`).

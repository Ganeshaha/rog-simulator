# Card audit 2: mana artifacts, rituals and the win line

Read-only audit. 32 cards checked against the Oracle text, mana cost and type line in `data/cards.json` (all 32 are there).
Places checked: the engine (`tools/kinds.js`, `src/sim/{expand,game,mod}.rs`; `tables.rs` is generated from kinds.js), the
after-Griselbrand / Necropotence model (`after/src/rules.rs`, `after/src/necro.rs`), and the lists
`research/15_review/recommended.txt` and `research/15_review/lists/B1.txt`.
Cost arrays in kinds.js are `[generic, U, B, R]`.

Behaviour was confirmed by reading the code. One run of `target/release/run.exe` on a copy of `recommended.txt` was made to
see how often hands are mulliganed and Serum Powder is used. `--n` is not a flag the runner knows, so it ran its default
20,000 games, more than the 5,000 allowed (twice: once to look for classification output, once to read the summary). The
scratch folder has been deleted.

## Fixes reported as made in `after/`: verified

| Fix | Verdict | Where |
|---|---|---|
| Rain of Filth counts lands, not permanents | **Fixed.** `lands_out` counts only lands on the battlefield in both models | `after/src/necro.rs:127`, `after/src/rules.rs:302-304`, used at `rules.rs:188` |
| Final Fortune is paid for | **Fixed**, with two gaps (ERRORs 3 and 5 below): Final Fortune plus the tutor cost must be paid on the first turn (`mana(first) - extra >= 2`), and rituals spent then are gone in the extra turn | `necro.rs:64-79` |
| Mana Vault reused across turns | **Fixed in the code.** `rit` leaves out only Sol Ring, so Mana Vault and Grim Monolith give their mana in one of the two turns, not both. **But `after/README.md:146` still says "Vault and Monolith are still reused, as before".** The README is out of date (ERROR 8) | `necro.rs:62-66` |

## ERRORs, most important first

### Could change a card choice

**1. Serum Powder after the second mulligan exiles and redraws only the cards being kept, not seven.** `src/sim/game.rs:375-410`
Card text: *"Any time you could mulligan and this card is in your hand, you may exile all the cards from your hand, then draw that many cards."*
With the London mulligan the bottoming happens only once you keep. At the moment you could mulligan, you are holding all seven
cards. The engine instead bottoms `7 - keep_n` cards first (the comment at :375 says "bottoming for this mulligan has already
happened"). It then exiles the `keep_n` cards left, draws `keep_n`, and calls `best_keep(&hand, keep_n, ..)` on those cards
alone (:406-407), so there is no choice left. The bottomed cards also stay in the library instead of being exiled.
Game state: third hand (two mulligans, so keep 6), seven cards with Powder and no line. By the card, Powder exiles all seven,
draws seven, and you keep the best six. The engine bottoms one card, exiles six, draws six at random and must keep or
mulligan exactly those six. At keep 3 the real Powder picks 3 from a fresh 7; the engine takes 3 random cards.
This biases against Serum Powder (and slightly for it, since the bottomed cards can still be tutored). It matters
because the engine mulligans deep: in the run above only 63.2% of kept hands were seven cards (6: 14.3%, 5: 8.7%, 4: 4.0%,
3: 9.8%), and Powder was used in 11.3% of games. Powder is a mulligan-only card and is cuttable, so this can move its cut decision.

### Small

**2. Under Necropotence, the hand discarded by Lion's Eye Diamond is exiled, but the Breach check lets the Diamond's mana pay for a Brain Freeze that was in that hand.** `after/src/necro.rs:134,77` → `after/src/rules.rs:238,258`
Necropotence: *"Whenever you discard a card, exile that card from your graveyard."* LED: *"Discard your hand, Sacrifice this artifact: Add three mana of any one color."*
`wins()` takes Breach from `m0` and Brain Freeze plus the loop from `m1 = m0 + 3`, so it assumes Brain Freeze is cast from the
graveyard after the Diamond is cracked. With Necropotence in play, a Brain Freeze discarded by the Diamond is exiled, so it
has to be cast from hand first, out of `m0`. A Mnemonic Betrayal or Praetor's Grasp in hand is exiled the same way, and the
cards the Diamond discards are not fuel.
Game state: Necropotence big turn with 3 mana open, in hand Underworld Breach, Brain Freeze, LED and Mnemonic Betrayal. The
model counts a win (Breach 2 ≤ 3; 2+2 ≤ 6). In the game: Breach, crack LED, and Brain Freeze and Betrayal are exiled, so the loop cannot start.
This biases for Necropotence and LED in the Necropotence model, in positions where `m0 < Breach + Brain Freeze`.

**3. Final Fortune's extra turn uses Lotus Petal and Rain of Filth again after they paid for Final Fortune.** `after/src/necro.rs:66-77`
Lotus Petal: *"{T}, Sacrifice this artifact: Add one mana of any color."* Rain of Filth: *"lands you control gain 'Sacrifice this land: Add {B}.'"*
Only cards with a `NET` entry count as rituals (`rit`, :66), so only those can be marked spent. `mana(&first, ..)` (:73) can
pay {R}{R} with Petal (`free`) or Rain (`put(rain, 1, lands_out)`), but `p2` (:74-76) still holds them, and the extra turn
still has the same `lands_out` and land mana in `perm`.
Game state: battlefield of one land and Chrome Mox; pool holds Final Fortune, Lotus Petal, Rain of Filth plus pieces. The
first turn pays RR with the Mox and the Petal; the extra turn counts the Petal again. Or Rain sacrifices two lands for
Fortune, and the extra turn still taps both lands and sacrifices them again.
This biases for Final Fortune (and Petal / Rain). A mana or two in a few positions.

**4. Culling the Weak and Diabolic Intent both sacrifice the one Griselbrand.** `after/src/rules.rs:179-186, 212`
Culling the Weak: *"As an additional cost to cast this spell, sacrifice a creature. Add {B}{B}{B}{B}."*
Culling is dropped only when an EXTRA card (Burnt Offering / Sacrifice) is used (:183). Intent is skipped only when an EXTRA
card is in the pool (:212). With Culling and Diabolic Intent and no Burnt Offering, `mana()` counts Culling's +3 and
`ways()` also uses Intent, with Griselbrand as the sacrifice both times. After a polymorph, Rograkh is gone (recasting him costs {2}).
Game state: after Polymorph, Griselbrand draws Culling, Diabolic Intent, Breach and LED. The model sacrifices him twice.
This biases for Culling the Weak in lists with Intent (recommended.txt has both; B1 has no Intent). About {2} short at most.

**5. Lotus Petal alone is treated as a Breach loop.** `after/src/rules.rs:240`
`loop_c = 0` when Petal or LED is in the pool. LED nets +1 a cycle (escape {0}, three mana; Brain Freeze {1}{U}). Petal nets
−1 (one mana from Petal against two for Brain Freeze), and Mnemonic Betrayal plus the Oracle (5 mana) are never charged. The
real loop needs Petal together with a ritual that nets mana, where Petal gives the {U}. The `LOOP=1` test in
`research/15_review/README.md:148`, called pessimistic, still counts Petal as a loop.
Game state: Breach, Brain Freeze, Petal and Betrayal, two mana over: counted as a win, but the line runs out of mana after two cycles.
This biases for Petal (never cut, so no card choice changes) and for the Breach line. It is rare: by the time the pool is big,
it usually also holds a ritual.

**6. The natural Breach win asks for 6 graveyard cards. By the card text, 3 are enough.** `src/sim/mod.rs:671` (`breach_fuel: 6`), `src/sim/expand.rs:440-443`; `README.md:231`
Brain Freeze: *"Target player mills three cards. Storm …"*; Underworld Breach: escape = *"mana cost plus exile three other cards from your graveyard."*
After LED is cracked, Brain Freeze's escape exiles 3. Breach itself was cast before it, so storm is at least 1 and Brain Freeze
mills us for at least 6. The Diamond's escape then takes 3 of those, and every later cycle mills more than it exiles. So 3
cards (besides LED and Brain Freeze) start the loop.
Game state: Breach, LED and Brain Freeze in hand, 2 other cards in hand and 2 in the graveyard (4 fuel once LED discards): the
line works, but the engine rejects it. This biases against Breach, Brain Freeze, Betrayal and Grasp in the engine. Breach is only 0.2% of
attempts, so the effect is small. It is a setting, but the README states 6 as a requirement of the line.

**7. Burnt Offering and Final Fortune are blanks in the engine, and the README does not say so.** `src/sim/deck.rs:187` (not in `NAME2KEY`, `tools/kinds.js:140-192`)
Burnt Offering: *"sacrifice a creature. Add X mana in any combination of {B} and/or {R}, where X is the sacrificed creature's mana value."*
Before the attempt this is nearly right: Rograkh has mana value 0, so Burnt Offering makes nothing from him. Only Silas (3)
would give +2 net. Final Fortune only matters after Necropotence, which `after/` models. The README lists Borne Upon a Wind
as not simulated (:165) but not these two. This biases against them very slightly. Documentation only.

### None (documentation)

**8. `after/README.md:146` is out of date.** It says Mana Vault and Grim Monolith "are still reused, as before". The code
(`necro.rs:62-66`) treats them as one-turn rituals. The code is right and the README is wrong.

## Documented simplifications (not errors; direction given)

- Necropotence model: all ~35 cards are used on Final Fortune's turn, but cleanup discards down to 7 (and Necropotence exiles
  those discards). The two mana for Borne / Final Fortune at the end step may come from sorceries (Rite of Flame, Jeska's Will) and
  from artifacts that only arrived at the end step. Colours (RR, 1U, Brain Freeze's U from B/R rituals) are not checked. All of these bias for Necropotence, Final Fortune and Borne
  (`research/14_card_scan/necro_model.py` docstring; `research/15_review/README.md:146,148`).
- Engine: Cabal Ritual has no threshold, Grim Monolith's {4} untap and Strike It Rich's flashback are not modelled (all lose
  mana or are rare; slightly against). Jeska's Will is a fixed 6 red and ignores its second mode (`README.md:372`). Every pod
  is assumed to hold an opposing Thassa's Oracle for Betrayal and Grasp (`README.md:230`; for). The owner's Grasp rule takes a missing Breach or Brain Freeze
  from an opponent's library (`research/15_review/README.md:25`; for).
- `after/`: Cabal Ritual gets threshold (2,5) once five or more mana pieces are in the pool (a stand-in for seven graveyard
  cards; roughly fair). Jeska's Will counts 5. Mox Amber counts without checking for Rograkh or Silas in the Necropotence model (for, tiny).
  A Springleaf Drum already on the battlefield could tap Griselbrand for one more mana; that is not counted (against, tiny).

## Per-card table

E = engine (`src/sim`, `tools/kinds.js`); A = `after/`. "Matters": none / small / could change a card choice.

| Card | Real cost and text (short) | Engine | after/ | Verdict | Matters | file:line |
|---|---|---|---|---|---|---|
| Burnt Offering | {B} instant; sac a creature, X = its MV in B/R | blank (black) | (1,8): sacrifices Griselbrand; Culling and Intent dropped | E: biased against (Silas would give +2; Rograkh MV 0 gives 0); A: correct (colours unchecked) | small | deck.rs:187; rules.rs:53,179-186 |
| Cabal Ritual | {1}{B}; BBB, threshold BBBBB at 7+ in graveyard | 1B → BBB, no threshold | (2,3), (2,5) with ≥5 pieces in pool | E: biased against (documented); A: stand-in | none | kinds.js:37; expand.rs:140; rules.rs:187 |
| Chrome Mox | {0}; imprint a nonartifact nonland card from hand; taps for its colours | imprint skips artifacts, lands, colourless; colour mask of that card; no imprint only as Opal fodder | +1 free, imprint not checked | correct | none | expand.rs:302-326; rules.rs:162 |
| Culling the Weak | {B} instant; sac a creature; BBBB | B + any creature → BBBB; Rograkh recast {2} | (1,4); the Griselbrand sacrifice also used by Intent | E: correct; A: **ERROR 4** | small | expand.rs:141,742; rules.rs:183,212 |
| Dark Ritual | {B} instant; BBB | correct | (1,3) | correct | none | expand.rs:140 |
| Desperate Ritual | {1}{R} instant Arcane; RRR; splice {1}{R} | 1R → RRR; splice ignored (no other Arcane in either list) | (2,3) | correct | none | kinds.js:39,157 |
| Grim Monolith | {2}; T: CCC; doesn't untap; {4}: untap | correct; no untap ({4} for 3 never gains) | (2,3); one turn only in Final Fortune | correct | none | expand.rs:890; mod.rs:927; necro.rs:66 |
| Jeska's Will | {2}{R} sorcery; R per card in an opponent's hand; with a commander both modes | 2R → 6 R (`--oppHand`), exile mode ignored | (3,5) | simplification, slightly against (documented) | none | expand.rs:145; README.md:372 |
| Jeweled Amulet | {0}; {1},T: charge, note the mana type; T, remove: that type | correct (colour or colourless stored, one-turn delay) | not modelled (B1 only) | correct / against, tiny | none | expand.rs:947-966 |
| Lion's Eye Diamond | {0}; discard hand, sac: three of one colour, instant only | correct, including in response to tutors | +3 to m1; **under Necropotence the discards are exiled (ERROR 2)** | E: correct; A: ERROR 2 | small | expand.rs:366,969; rules.rs:195,258 |
| Lotus Petal | {0}; T, sac: one any colour | correct | +1 free; **counted as a full Breach loop (ERROR 5)**; **reused in Final Fortune's turn (ERROR 3)** | E: correct; A: ERRORs 3, 5 | small | expand.rs:886; rules.rs:162,240; necro.rs:73-77 |
| Mana Vault | {1}; T: CCC; doesn't untap; upkeep {4} untap | correct; stays tapped | (1,3); one turn only in Final Fortune (fixed; README stale) | correct (ERROR 8 doc) | none | mod.rs:927; necro.rs:62-66; after/README.md:146 |
| Mox Amber | {0} legendary; any colour among legendary creatures/planeswalkers | `legend_mask` (Rograkh R, Silas UB, Griselbrand B; he *is* legendary: "Legendary Creature — Demon") | +1 free (Griselbrand there); Necropotence model does not check for a legend | correct (A for, tiny) | none | mod.rs:224-231,866; rules.rs:162 |
| Mox Diamond | {0}; discard a land or it goes to the graveyard; any colour | only cast with a land to discard; land goes to the graveyard | +1 if a spare land after the land drop | correct | none | expand.rs:288-301; rules.rs:167 |
| Mox Opal | {0} legendary; metalcraft (3 artifacts incl. itself): any colour | `count_arts >= 3` (Opal, Silas, Treasures count) | other free artifacts + battlefield ≥ 2 (leaves out rocks, Amulet, Treasures) | correct (A slightly against) | none | mod.rs:222,864; rules.rs:168-171 |
| Paradise Mantle | {0}; equip {1}; creature taps for any colour | equip {1}; summoning sickness respected | for metalcraft only (Griselbrand is summoning sick) | correct | none | expand.rs:988; mod.rs:881 |
| Pyretic Ritual | {1}{R} instant; RRR | correct | (2,3) | correct | none | expand.rs:143 |
| Rain of Filth | {B} instant; lands gain "sac: {B}" | sacrifices every land for B each (lands tapped first by normalize) | lands only (fixed); **reused in Final Fortune's turn (ERROR 3)** | E: correct; A: ERROR 3 | small | expand.rs:147-153; necro.rs:127; rules.rs:188 |
| Rite of Flame | {R} sorcery; RR + R per Rite in each graveyard | R → RR (singleton) | (1,2) | correct | none | expand.rs:142 |
| Seething Song | {2}{R} instant; RRRRR | correct | (3,5) | correct | none | expand.rs:144 |
| Sol Ring | {1}; T: CC | correct | (1,2); untaps in Final Fortune's turn (cost counted again, against, tiny) | correct | none | mod.rs:859 |
| Springleaf Drum | {1}; T, tap an untapped creature: any colour | correct; summoning-sick creatures allowed (the cost is not the creature's {T}) | Necropotence: +1 with Rograkh; after Griselbrand: not counted | correct (A against, tiny) | none | mod.rs:867-876; necro.rs:89 |
| Strike It Rich | {R} sorcery; Treasure; flashback {2}{R} | R → Treasure; no flashback | not modelled (net 0) | correct / against, tiny | none | expand.rs:146 |
| Serum Powder | {3}; T: C; may exile the hand and draw that many when you could mulligan | **bottoms first, then exiles and draws only `keep_n`** | in ARTS only | **ERROR 1** (against) | could change a card choice | game.rs:375-410 |
| Necropotence | {B}{B}{B} enchantment; skip draw; discards exiled; pay 1: card at next end step | BBB; counts as an attempt | 8 life, keep 7, pay down to 1; **discard exile ignored for LED (ERROR 2)** | E: correct; A: ERROR 2 + documented "generous" points | small | kinds.js:46; necro.rs:86-140 |
| Final Fortune | {R}{R} instant; extra turn, lose at its end step | blank (red) | paid (fixed); colour and the 7-card hand documented; **Petal/Rain reused (ERROR 3)** | ERROR 3; biased for (documented) | small | necro.rs:64-79 |
| Borne Upon a Wind | {1}{U} instant; flash this turn; draw | blank (blue, documented) | 2 mana at the end step, then everything is castable | correct (colour documented) | none | necro.rs:132-135; README.md:165 |
| Underworld Breach | {1}{R} enchantment; escape; sacrificed at end step | 1R; one-turn win; **fuel 6 where 3 is enough (ERROR 6)** | cost 2 from m0 | E: biased against (ERROR 6); A: correct | small | expand.rs:403-503; rules.rs:151 |
| Brain Freeze | {1}{U} instant; storm; mill 3 per copy | loop with LED (UUU); fuel 6 (ERROR 6) | cost 2; ritual-only loop ignores {U} (documented); Petal loop (ERROR 5) | see ERRORs 5, 6 | small | expand.rs:429-446; rules.rs:240 |
| Mnemonic Betrayal | {1}{U}{B} sorcery; cast from opponents' graveyards | finisher in library or hand, never cast; assumes an opposing Oracle | finisher flag; its 5 mana never charged (fine with LED) | simplification for (documented) | none | expand.rs:408-409; rules.rs:248 |
| Praetor's Grasp | {1}{B}{B} sorcery; exile a card from an opponent's library, may play it | as Betrayal | cost 5 (3 + Oracle UU); Grasp rule for Breach / Brain Freeze | simplification for (documented) | none | rules.rs:152,205 |
| Griselbrand | {4}{B}{B}{B}{B} legendary 7/7; pay 7 life: draw 7 | MV 8, legendary, only creature card; a hand holding him is a mulligan unless it can cast Necropotence; never exiled by Powder | activations `min(cap, 5, (40-loss-1)/7)`; Reanimate costs 8 life | correct | none | kinds.js:53; game.rs:404; rules.rs:311 |

Cards checked: 32 (all present in `data/cards.json`).

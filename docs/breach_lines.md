# How RogSi wins with Underworld Breach

Audience: a cEDH player reading this repository, and a programmer who will model
"natural" Breach wins (wins without Griselbrand) in the goldfish simulator.

**How this repository's list differs.** The polymorph list here plays no creature except Griselbrand, so it has no
Thassa's Oracle of its own. Wherever this document ends the loop with "escape Thassa's Oracle", the list instead mills
itself and the opponents with Brain Freeze and then casts an opposing Thassa's Oracle with Mnemonic Betrayal or
Praetor's Grasp. Praetor's Grasp can also take a missing Underworld Breach or Brain Freeze from an opponent's library.
Rule 6 and rules 10 to 12 of section 8 have to be read with that change.

How to read the tags:

- **[S1]..[S12]** point to the numbered sources at the end.
- **[derived]** means I worked it out from the card's Oracle text (checked on
  Scryfall, see S12). No primer I could read says it.
- **[not verified]** means I could not confirm it from a source I opened.

The web research was thinner than hoped. Several primer sites returned 403 or
could not be reached (listed at the end). No source I could read gave a detailed
RogSi-specific Breach walk-through, so the generic Breach lines carry most of this
document. The RogSi-specific facts come from S1 to S3.

## 1. Summary

Underworld Breach (cost 1R) gives every nonland card in your graveyard escape.
The escape cost is the card's mana cost plus exiling three other cards from your
graveyard. Breach is sacrificed at the beginning of the end step, so everything
happens in one turn [S12][S8].

Lion's Eye Diamond (LED, cost 0) turns your whole hand into three mana of one
colour, at instant speed. Once Breach is out, LED can be cast again from the
graveyard for 0 mana plus three exiled cards, so it is a repeatable mana source.
Brain Freeze (1U, storm) mills three cards per copy. Escaped over and over, it
mills you (which refuels the graveyard) and opponents. Each loop pass costs LED
(0) and Brain Freeze (1U) and gives back UUU, so mana grows by one blue per pass
[S4][S7].

The loop ends one of two ways. The primary win in the RogSi list is to mill
your own library to zero and escape Thassa's Oracle, whose trigger wins with an
empty library [S1][S7]. The backup is to point enough Brain Freeze copies at
every opponent so they lose when they next draw [S1][S7].

## 2. The core loop step by step

Start state (S7, Learn cEDH, the most detailed text I could read):

- Underworld Breach in hand, with {1}{R} available in your main phase.
- LED and Brain Freeze in hand or in the graveyard.
- Six expendable cards between hand and graveyard. If LED starts in the
  graveyard, nine (at least three of them already in the graveyard for the first
  LED escape). Pieces and cards reserved for the finish (such as Oracle) do not
  count as expendable.

Sequence [S7], with the Commander Spellbook version [S4] where it differs:

1. Cast Breach (1R).
2. Cast LED from hand for 0, or escape it from the graveyard (0 plus exile three).
3. Crack LED: discard your hand, sacrifice it, add UUU. Brain Freeze must already
   be in the graveyard at this point. If it is in your hand, the discard puts it
   there.
4. Escape LED for {0}, exiling three other cards.
5. Escape Brain Freeze for {1}{U}, exiling three other cards, targeting yourself.
   Storm copies are made for each spell cast earlier this turn. Point enough
   copies at yourself to fund the next escapes, since each copy mills three.
6. Repeat steps 3 to 5 while there is fuel. Each pass leaves one more U and adds
   two spells to the storm count [S7].
7. Finish (section 5).

### Numbers

| Quantity | Value | Source |
|---|---|---|
| Mana to start | {1}{R} for Breach, {0} for LED. The U comes from LED. | S7 |
| LED output | UUU (one colour of your choice) | S12 |
| Cost of one pass | LED escape 0 + Brain Freeze 1U = 1 mana of U | S4, S7 |
| Net mana per pass | +1 U | S7 |
| Graveyard cards exiled per pass | 6 (3 for LED, 3 for Brain Freeze) | S4, S7 |
| Self-mill per pass | 3 per self-targeted copy. Spellbook shows 6 (original plus one copy). | S4 |
| Fuel needed to start | 6 expendable cards (Spellbook, Learn cEDH). 9 if LED starts in the graveyard (Learn cEDH). | S4, S7 |

Sources disagree on the threshold. Commander Spellbook and Learn cEDH say six
[S4][S7]. A search-result excerpt of the EDHREC variant pages said three, and
the EDHREC page I opened lists the prerequisite as "at least six" [S5]. My own
count [derived]: if LED is cast from hand and you skip the first LED escape, the
only exile is Brain Freeze's three cards, and the Brain Freeze copies (storm
count at least 2 from Breach and LED) mill at least 6 cards, enough to refuel.
So the true minimum may be three. Six is the safe number the primers give.
Treat the lower number as [not verified].

Learn cEDH calls this "a finite graveyard-fuel sequence, not an unlimited mana
loop" [S7]. Commander Spellbook and EDHREC label it as infinite self-mill [S4][S5].
For a simulator the practical difference is small: both end with an empty library
if the milled cards keep the graveyard stocked. The finite framing matters if
the library is nearly empty or the opponent has graveyard hate.

### Brain Freeze targeting

- Self first. You must mill yourself enough to pay the next escapes (3 exiled per
  escape) [S7].
- Once fuel is safe, send extra copies to each opponent. Learn cEDH says to
  target each opponent with enough copies to mill their remaining library [S7].
  Commander Spellbook says copies beyond the first go to opponents and each
  opponent mills three per copy [S4].
- Opponents milled to zero lose when they next draw, so this is a win at the
  opponent's draw step, not instantly. This matters because Breach is gone by
  then; any plan that relies on it must be finished before the end step [S12].
- Keep Thassa's Oracle (or another finisher) and three other cards out of the
  escape payments if you want the Oracle finish [S7].

## 3. Tutoring for the pieces

Honest summary: primers I could read say little about tutor sequencing for the
Breach line. The RogSi article lists the tutors in the deck but does not say
which goes to which piece [S1]. The Learn cEDH primer is for a different deck and
says it has no true tutor for Breach [S7]. The table below combines what is
stated with what follows from card text. Every "finds" and "hand" cell is
[derived] unless a source tag is given.

| Tutor | Cost | What it can find | How the card gets to hand | Notes |
|---|---|---|---|---|
| Demonic Tutor | 1B | Any card | Straight to hand | Listed in the RogSi list [S1] |
| Diabolic Intent | 1B + sacrifice a creature | Any card | Straight to hand | Rograkh is the free creature [S1][S3]. Called "a second Demonic Tutor" [S1] |
| Vampiric Tutor | B, lose 2 life | Any card | Top of library, you draw it next draw step | Instant, so cast it at an opponent's end step. Listed [S1] |
| Imperial Seal | B, lose 2 life | Any card | Top of library, draw next turn | Sorcery. Listed [S1] |
| Mystical Tutor | U | Instant or sorcery only: Brain Freeze, Wheel of Fortune, Timetwister | Top of library, draw next turn | Listed [S1]. Cannot find Breach (enchantment) or LED (artifact) |
| Beseech the Mirror | 1BBB | Any card (exiled face down, goes to hand unless cast via bargain) | Hand | Listed [S1]. Expensive |
| Mastermind's Acquisition | 2BB | Any card | Hand | A Goldfish search excerpt suggests it as backup for when Brain Freeze fails to finish. Not in the RogSi list I read. [not verified] |
| Gamble | R | Any card | Hand, but one card is discarded at random | With an empty hand it acts like Entomb: see example 3. Goldfish search excerpt only [S9, excerpt]. |
| Entomb | B | Any card | Straight to graveyard | Goldfish excerpt only. Whether a RogSi list plays it: [not verified] |
| Intuition | 2U | Three cards, opponent picks one for hand, rest to graveyard | Mixed | Used in Legacy Breach: gives access to all pieces at once [S10]. A search excerpt of another primer says it needs 6 mana on your turn [not verified]. Not in the RogSi list [S1] |
| Wishclaw Talisman | 1B, then 1 + tap | Any card | Hand | Once per turn, only your turn, an opponent gets the Talisman afterwards [S7][S12] |
| Demonic Consultation / Tainted Pact | B / 1B | Named card (Consultation) or any unique card (Pact) | Hand | Learn cEDH uses them as library-emptying effects in the Oracle line, not as tutors [S7]. Both exile cards from your library, which helps the Oracle finish |

### Where the card ends up matters

Brain Freeze can be in hand or graveyard at the moment LED is cracked, because
LED discards a hand-held Brain Freeze into the graveyard anyway [S7]. Breach must
be cast first, from hand. LED can be in hand or graveyard (but see the fuel
count in section 2). The top-of-library tutors (Vampiric, Imperial Seal,
Mystical) do not bring the card into hand until a draw step, so they are
"set up this turn, win next turn" plays [derived]. No source I read describes
sequencing them.

Tutors shuffle (Demonic Tutor, Gamble, Entomb and others), which destroys any
top-of-library setup. Do not set a card on top and then tutor [derived].

### Worked example hands (illustrative, my own construction)

All examples assume a red source for Breach (for example Ancient Tomb or a
land that makes R; see section 7 for Rograkh mana).

1. Mystical Tutor setup. Hand: Breach, LED, Mystical Tutor, plus at least four
   more cards (fuel) and a way to pay 1R.
   Turn A, at an opponent's end step (it is an instant): cast Mystical Tutor,
   fetch Brain Freeze to the top. Turn A+1, draw Brain Freeze. Cast Breach, cast
   LED, crack it (Brain Freeze is in hand and is discarded to the graveyard, or
   cast it first as a spell and escape it later), then follow section 2.
   If it is turn 1 and you are on the play, the realistic version is to cast
   Mystical Tutor on turn 1 and win on turn 2. Whether the primers consider this
   a good line: [not verified]. The primers I read say nothing about
   Mystical Tutor in Breach lines.
2. Direct tutor. Hand: Breach, LED, Demonic Tutor, three or more cards. Cast
   Demonic Tutor for Brain Freeze, then Breach, then LED, then crack. With only
   3 spare cards you hit the 6-card threshold [S7] only if the discarded hand
   (Brain Freeze, plus the others) provides it, so count exactly.
3. Gamble as Entomb. Cast Breach and LED, crack LED (hand is now empty), then
   cast Gamble from the graveyard with escape (R plus three exiled cards), or
   from hand while it is the only card left. Gamble fetches Brain Freeze into
   an otherwise empty hand, and the "discard a card at random" step discards
   that only card. Brain Freeze is now in the graveyard and escapable.
   This follows from Gamble's text [derived]. A Goldfish search excerpt says
   Gamble plays "more like Entomb" after LED [S9, excerpt].
4. Wishclaw. With 1B and 1 spare, Wishclaw Talisman (1B) then activate (1, tap)
   the same turn to get Brain Freeze or Breach [derived from S12 text; whether
   RogSi lists play it: [not verified]].

## 4. When and how to crack Lion's Eye Diamond

LED's text: discard your hand and sacrifice it for three mana of one colour,
instant speed only [S12].

What sources say:

- Learn cEDH: cast Breach first, cast or escape LED, then crack with Brain Freeze
  already in the graveyard or in hand. Escape LED for {0} straight afterwards
  [S7].
- Spellbook: the loop requires Breach and LED on the battlefield and Brain Freeze
  in the graveyard. Crack LED first, then cast LED from the graveyard, then
  Brain Freeze [S4].
- SCG (Legacy Breach lists): with Breach on the battlefield you do not need cards
  in hand to win, so LED can force the combo through Daze or Spell Pierce [S10].
  The same article says Silence and Orim's Chant are must-counter cards on combo
  turns [S10].
- A Goldfish search excerpt adds that Gamble-like tutors work like Entomb after
  LED [S9, excerpt].

What follows from the rules [derived]:

- Mana from LED empties at the end of the step or phase, so crack LED only when
  you can spend the UUU in the same phase. Brain Freeze is a sorcery, so you
  need an empty stack in your main phase.
- Cracking LED with a tutor on the stack: the hand is discarded, but a card the
  tutor then puts into your hand is not. Demonic Tutor on the stack, crack LED,
  then Brain Freeze arrives in hand after the discard and can be cast directly.
  This is consistent with the rules but I found no primer that says so.
- Do not crack LED before Breach resolves. With no Breach, the mana is wasted and
  the hand is gone [derived].

## 5. Lines without LED, and fallback finishes

| Line | What it needs | Source |
|---|---|---|
| Lotus Petal in place of LED | Petal crackable for 1 mana, escape for 0 plus three exiled cards. Brain Freeze finisher. | S2 (swap named), S8 (Petal escaped repeatedly) |
| Ritual or mana-positive spell | Any cracked ritual, Petal, or Mox Opal sacrificed, "a mana positive or neutral spell" | S2 |
| Wheel of Fortune loop with LED | LED makes RRR, escape Wheel for {2}{R}, each player discards and draws seven, escape LED again, repeat. Gives infinite draw and looting for everyone | S6, S8 |
| Wheel / Timetwister as the restock | RogSi article suggests cheap restocks after LED empties the hand: Wheel of Fortune, Wheel of Misfortune, Timetwister | S1 |
| Other escape cards with LED | False Memories, Breaking // Entering, Glimpse the Unthinkable, Ambassador Laquatus (as a mill source), per a search-result excerpt | S5-style pages, excerpt, [not verified] |
| Sevinne's Reclamation | Mentioned only as a Breya tutor-route in a search excerpt | [not verified] |

Finish options:

1. Thassa's Oracle: mill your library to zero, keep Oracle and three other
   cards in the graveyard, reserve UU, escape Oracle, let the trigger resolve
   with an empty library. If LED is on the battlefield, crack it for blue first
   [S1][S7]. Oracle's mana cost UU is paid by the escape, so you need UU free
   [S7][S12].
2. Mill opponents out with Brain Freeze copies, win at their next draw [S1][S7].
3. If Oracle is exiled or lost, RogSi's closing sequence changes: mill the
   opponents instead [S1].
4. Grapeshot or other storm payoffs: mentioned only for Modern Breach lists in
   S11; none of the RogSi material I read uses it. [not verified for RogSi]

## 6. What stops the line and how primers play around it

| Threat | What it does | What primers say |
|---|---|---|
| Rest in Peace, Grafdigger's Cage | Exiles graveyards or stops casting from them | Shuts Breach off [S7] |
| Other graveyard hate (Endurance-style, Tormod's Crypt) | Wipes the fuel | "Anything that wipes the graveyard nullifies an entire Breach" [S9b] |
| Necropotence on the table | Discarded cards are exiled, so no fuel | Called out [S7] |
| Opponent who skips their draw | Survives a mill win | Called out [S7] |
| Reshuffle or draw replacement effects | Prevent the mill win | Called out [S7] |
| Faerie Mastermind | Forces draws for 3U | Called out [S7] |
| Counterspells on Breach | Breach is only a 2-mana enchantment; cheap protection is Silence, Voice of Victory, Force of Will, Pact of Negation, Mental Misstep, Flusterstorm | S7 (the last three protect against opposing combos) |
| Dauthi Voidwalker (opponent's) | Exiles cards that would go to your graveyard, so fuel and LED vanish | Not in a primer I read [derived from Scryfall text]. [not verified as a primer point] |
| Taxers, Chalice, Null Rod, Collector Ouphe, Abrupt Decay on Breach | Legacy hate list | S10 (Legacy, not cEDH) |

## 7. What is specific to Rograkh

All from S3 unless marked [derived].

- Rograkh costs 0 and is a legendary red creature. That is the main reason the
  pair is played: it is a free creature that opens red for Underworld Breach [S1][S3].
  Silas is mostly for colour identity; the article says you hardly ever cast him [S1].
- Creature-sacrifice spells it enables on turn 1: Culling the Weak (B: add BBBB),
  Diabolic Intent (1B tutor) [S3]. Infernal Plunge (R: add RRR) is described as a
  "red Dark Ritual" [S3]. Oracle text of all three checked [S12].
- Mana from Rograkh: Mox Amber (taps for a colour among your legendary creatures
  and planeswalkers, so Rograkh enables it) and Springleaf Drum (taps a creature,
  adds one mana of any colour) [S3][S12]. The article gives the one-line summaries
  only; the reasoning about what each needs is from Oracle text.
- These sacrifice spells are one-shot per creature. Each use puts Rograkh in the
  graveyard or command zone; recasting costs 0 plus commander tax of 2 per prior
  cast [derived]. A simulator should treat them as one-shot boosts, not a loop.
- For Breach: a turn-1 red source for the 1R is what Rograkh really delivers.
  Mox Amber gives R for Breach with Rograkh in play [derived].

## 8. What a simulator would need to count a natural Breach win

Rules, stated so a program can check them. "Fuel" means cards in hand plus
graveyard other than Breach, LED, Brain Freeze, Thassa's Oracle and any other
finisher.

Preconditions on the combo turn (your own main phase, empty stack):

1. Underworld Breach is in hand (it cannot be cast from anywhere else) and
   {1}{R} is available. Breach must resolve; counted as lost if countered.
2. LED is in hand or graveyard (battlefield counts after being cast).
3. Brain Freeze is in hand or graveyard, or can be put there this turn by a
   direct tutor (Demonic Tutor, Diabolic Intent, Gamble with empty hand, Beseech
   the Mirror) before cracking LED.
4. Fuel >= 6 (conservative, from S4 and S7). Fuel >= 9 if LED starts in the
   graveyard (S7). The lower value 3 is [derived, not verified]. A first
   implementation should use 6 and 9 and allow the lower threshold as an option.
5. Blue is available after LED: LED always provides UUU, so a blue source is not
   required before the crack.
6. Thassa's Oracle is in the graveyard (milled or discarded), or somewhere in the
   library to be milled in, or in hand. For the Oracle finish, keep UU of the
   mana pool free and 3 other graveyard cards free for the escape.

Sequencing rules for the check:

7. Cast Breach, cast LED (if not already in the graveyard), then crack LED.
   Never crack before Breach has resolved.
8. After the crack the hand is empty (except any card a tutor added after the
   discard). Do not count cards drawn or tutored after the crack as fuel unless
   they stay in hand.
9. Loop: LED escape (0, exile 3), Brain Freeze escape (1U, exile 3). Each pass
   needs 6 graveyard cards exiled, returns UUU, so net mana +1. A simulator
   should model the number of copies as storm count (spells cast this turn
   before Brain Freeze) and self-mill 3 per self-targeted copy.
10. The library is considered empty when the loop has milled it to zero, with
    enough fuel left to escape Oracle: UU available and 3 other graveyard cards.

Win checks:

11. Oracle win: library size 0 (or devotion >= library size) when Oracle's
    trigger resolves; this wins that turn [S7][S12].
12. Mill win: every opponent's library is at zero before their next draw, and
    they have no draw skip or shuffle effect [S7]. This counts as a win on
    their draw step, not the combo turn. Use only if the Oracle is unavailable.

Setups that count as "natural" with a one-turn delay:

13. A top-of-library tutor (Vampiric Tutor, Imperial Seal, Mystical Tutor) that
    puts Brain Freeze, LED or Breach on top counts only if the card is drawn
    next draw step and no shuffle occurs in between [derived]. Mystical Tutor
    can only fetch Brain Freeze, not Breach or LED.

Things that block the win in the simulator:

14. An opponent permanent with graveyard hate (Rest in Peace, Grafdigger's Cage,
    Dauthi Voidwalker [derived]) before Breach resolves, a counterspell on Breach,
    or Necropotence on your own side [S7].

Not modelled by the sources (decide separately): exact graveyard order after
mill, probability the milled cards contain Oracle, and the Lotus Petal / Wheel
lines in section 5, which have less source support.

## Sources

Reading note: pages were read through a fetch tool that summarises the page. I
could not check wording against raw pages, and I did not quote more than short
phrases.

- S1. "Building RogSi (Rograkh and Silas Renn) for cEDH", EDHREC.
  https://edhrec.com/articles/building-rogsi-rograkh-and-silas-renn-for-cedh
  Used for: the core line, Oracle finish, backup mill, tutor list, restock cards.
- S2. "EDHREC Guide to Combos in cEDH", EDHREC.
  https://edhrec.com/guides/edhrec-guide-to-combos-in-cedh
  (also read as https://edhrec.com/articles/edhrec-guide-to-combos-in-cedh)
  Used for: modular Breach package, Petal swap, Wheel as alternate mill.
- S3. "A cEDH Guide to Rograkh, Son of Rohgahh", EDHREC.
  https://cloudflare.edhrec.com/articles/a-cedh-guide-to-rograkh-son-of-rohgahh
  Used for: free creature uses.
- S4. "Underworld Breach + Lion's Eye Diamond + Brain Freeze", Commander Spellbook.
  https://commanderspellbook.com/combo/1368-3518-4856
  Used for: steps, six-card prerequisite.
- S5. Same combo on EDHREC. https://edhrec.com/combos/izzet/1368-3518-4856
  Used for: prerequisites (six), bracket note.
- S6. "Underworld Breach + Lion's Eye Diamond + Wheel of Fortune", Commander Spellbook.
  https://commanderspellbook.com/combo/1368-2706-3518/
  Used for: Wheel loop.
- S7. "Terra", Learn cEDH (written by Evan Pierce).
  https://learncedh.com/decklists/terra
  Used for: the most detailed Breach/LED/Brain Freeze sequence, fuel counts,
  Oracle finish, hate cards, protection. Note: this is a primer for a different
  commander (Terra), not RogSi.
- S8. "Underworld Breach : regles, fonctionnement et interactions", Manacount.
  https://manacount.ca/regles/underworld-breach
  Used for: escape rulings, Petal and Wheel lines. The page itself says it was
  written with AI help, so treat its combo claims as lower confidence.
- S9. "Breaking Theros Beyond Death: Underworld Breach", MTGGoldfish.
  https://www.mtggoldfish.com/articles/breaking-theros-beyond-death-underworld-breach
  The page returned 403. Only a search-engine summary was available, quoted as
  "S9, excerpt": Gamble acts like Entomb after LED, Mastermind's Acquisition as
  backup, "explosive on turn 1 but inconsistent". Not read directly.
- S9b. SCG, "Underworld Breach Is The Weirdest Essential Modern Magic Card".
  https://articles.starcitygames.com/magic-the-gathering/underworld-breach-is-the-weirdest-essential-modern-magic-card/
  Read, but thin: Vintage Breach plus Black Lotus plus Brain Freeze; graveyard hate
  nullifies Breach (Endurance example); Oracle and Grapeshot appear in Modern lists.
- S10. SCG article about a Jeskai Breach Legacy list (title not shown by the
  fetch tool). https://articles.starcitygames.com/?p=37807
  Used for: Intuition, LED vs Daze/Spell Pierce, Silence and Orim's Chant, hate cards.
- S11. Same SCG article as S9b, Modern Grinding Breach lists for Grapeshot.
- S12. Scryfall card Oracle text, fetched through the Scryfall API for
  Underworld Breach, Lion's Eye Diamond, Brain Freeze, Mystical Tutor, Vampiric
  Tutor, Imperial Seal, Demonic Tutor, Diabolic Intent, Gamble, Entomb, Intuition,
  Wishclaw Talisman, Thassa's Oracle, Lotus Petal, Demonic Consultation, Tainted
  Pact, Culling the Weak, Mox Amber, Springleaf Drum, Wheel of Fortune,
  Infernal Plunge, Necropotence, Dauthi Voidwalker, Rest in Peace, Timetwister,
  Beseech the Mirror, Mastermind's Acquisition, Grapeshot, Rograkh.
  https://scryfall.com

Also opened but not useful: "Legacy Underworld Breach", Draftsim,
https://draftsim.com/?p=70218 (deck list only); cEDH Decklist Database front page,
https://cedh-decklist-database.com/ (lists three Rograkh/Silas decks on Moxfield,
no primer text).

### Sources I could not open

- Moxfield RogSi decks and Breach package primers (403): including
  https://www.moxfield.com/decks/79hYZQUBdUaA9xD8zLX4vQ ("Rograkh Silas Storm Combo")
  and https://moxfield.com/decks/SCWbKT3VKEGh3wH03Vg0pw/primer (cEDH combo Underworld Breach line).
- TappedOut primers (403): "[cEDH Primer] To Infinity & Beyond", "competitive breya 4",
  "opus thief cedh primer".
- MTGGoldfish archetype page for Rograkh/Silas (403), MTGGoldfish Breach article (403).
- thefaction.gg "Everything I know about Zoo Breach" (DNS error).
- Star City Games tournament decklists (page content did not load).
- Scribd copy of the "Blue Farm" primer (primer text truncated).

### Claims I could not verify

- Any primer sequencing for Mystical Tutor, Vampiric Tutor or Imperial Seal in a
  Breach line.
- Whether RogSi lists run Gamble, Entomb, Intuition, Wishclaw Talisman, or
  Grapeshot.
- Whether three fuel cards (not six) is enough.
- The "6 mana on your turn" Intuition note and the False Memories / Laquatus
  variants: seen only in search-result excerpts.
- Dauthi Voidwalker as a Breach hate card: derived from card text only.

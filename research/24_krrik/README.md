# research/24_krrik: K'rrik, Son of Yawgmoth tournament lists (mono-black), mined for the Poly Rog list

Fetched 2026-12-18 from EDHTop16 (`https://edhtop16.com/commander/K'rrik%2C%20Son%20of%20Yawgmoth`), User-Agent `rog-simulator/1.0`; only the public page and decklist URLs were requested. No simulation was run. Nothing here is tested.

## Files
- `lists/k01..k48_*.txt`: the 48 decklists on the commander page (top finishes 2nd to 19th, events of 50 to 429 players, 2025-12 to 2026-11). Format `1 Card`, first line `# source:` URL, second line event/date/standing. Each file lists 99 cards: K'rrik plus 98 (the files include K'rrik itself; the counts below leave it out). `lists/index_k.json` has the metadata.
- `freq.json`, `types.json`: per-card list counts and types (types from `data/cards.json`, else Scryfall by card name).
- `scripts/`: `fetch_lists.py` and `parse_entries.py` are copies of the 19_web scripts; `freq.py`, `scry_k.py`, `groups.py`, `table.py`, `report_data.py` do the counting.
- No site blocked us. Raw HTML was kept in the scratch folder, not here.

## What the field looks like
These are one deck, not a family. Of the 98 non-commander cards, most are shared by almost all 48 lists: the same 20 creatures (avg 19.9 creature cards per list), the same tutor/entomb/reanimate package and the same fast mana. It is a mono-black Aristocrats-reanimator: put Sheoldred / Gray Merchant / Balthor / Asmodeus etc. in the yard, return them, and drain or loop with Vilis, Razaketh, Blood Celebrant, Skirge Familiar, Fleshwrither, Hoarding Broodlord, Chainer, Necrotic Ooze, Saw in Half, Sacrifice, Jet Medallion and Nykthos.

**Creature package (excluded from the tables):** about 20 creatures per list, 48/48 for Sheoldred the Apocalypse, Asmodeus the Archfiend, Gray Merchant, Balthor the Defiled, Blood Celebrant, Blood Pet, Skirge Familiar, Necrotic Ooze; 43-47 for Vilis, Fleshwrither, Hoarding Broodlord, Orcish Bowmasters, Vile Entomber, Razaketh, Chainer; Dauthi Voidwalker 34, Sidisi 29. The tutors Razaketh / Vilis / Fleshwrither / Broodlord / Vile Entomber are creatures, so we cannot use them.

## 1. Card frequency: non-creature cards we do not play (lists out of 48, 5 or more)
Cards we already play and how K'rrik uses them: Entomb 48, Reanimate 48, Animate Dead 48, Demonic Tutor 48, Dark Ritual 48, Cabal Ritual 48, Lotus Petal 48, Mana Vault 48, Beseech the Mirror 48, Vampiric Tutor 47, Chrome Mox 47, Necropotence 46, Imperial Seal 46, Mox Diamond 46, Grim Monolith 46, Culling the Weak 45, Praetor's Grasp 44, Lion's Eye Diamond 43, Shallow Grave 42, Exhume 17, Demonic Consultation 6, Diabolic Intent 2, Tainted Pact 1. Our core is theirs; the difference is the second half of the table below. Basic Swamps are in every list and not counted.

| Lists | Card | Type | Engine key |
|---|---|---|---|
| 48 | Jet Medallion | Artifact |  |
| 48 | Saw in Half | Instant |  |
| 48 | Buried Alive | Sorcery | BURIED |
| 48 | Necromancy | Enchantment | NECROMANCY |
| 48 | Grim Tutor | Sorcery | GRIMTUT |
| 48 | Final Parting | Sorcery |  |
| 48 | Sacrifice | Instant |  |
| 47 | Nykthos, Shrine to Nyx | Legendary Land |  |
| 47 | Heartless Summoning | Enchantment |  |
| 46 | Corpse Dance | Instant |  |
| 45 | Urza's Saga | Enchantment Land — Urza's Saga | LAND_C |
| 44 | Yawgmoth's Will | Sorcery |  |
| 43 | Lake of the Dead | Land |  |
| 43 | Beseech the Queen | Sorcery |  |
| 42 | Unmarked Grave | Sorcery |  |
| 40 | Emergence Zone | Land | LAND_C |
| 40 | Dance of the Dead | Enchantment — Aura | ANIMATE |
| 38 | Dismember | Instant |  |
| 38 | Talon Gates of Madara | Land — Gate | GATES |
| 38 | Cavern of Souls | Land |  |
| 38 | Peer into the Abyss | Sorcery |  |
| 37 | Urborg, Tomb of Yawgmoth | Legendary Land | LAND_B |
| 37 | Arcane Signet | Artifact | SIGNET |
| 33 | Deadly Rollick | Instant | ROLLICK |
| 30 | Bitter Triumph | Instant |  |
| 28 | Insatiable Avarice | Sorcery |  |
| 26 | Pestilence | Enchantment |  |
| 24 | Diabolic Tutor | Sorcery |  |
| 24 | Dark Petition | Sorcery |  |
| 21 | Fellwar Stone | Artifact | FELLWAR |
| 21 | Manifold Key | Artifact | KEY |
| 21 | Bile Blight | Instant |  |
| 19 | Voltaic Key | Artifact | KEY |
| 19 | Tezzeret, Cruel Captain | Legendary Planeswalker — Tezzeret |  |
| 19 | Bazaar of Baghdad | Land |  |
| 19 | Cut Down | Instant |  |
| 19 | Bolas's Citadel | Legendary Artifact |  |
| 16 | Grasp of Darkness | Instant |  |
| 16 | Vault of Whispers | Artifact Land |  |
| 16 | Sensei's Divining Top | Artifact |  |
| 15 | The One Ring | Legendary Artifact |  |
| 14 | Agatha's Soul Cauldron | Legendary Artifact |  |
| 13 | Vexing Bauble | Artifact | BAUBLE |
| 12 | Snuff Out | Instant |  |
| 11 | Imp's Mischief | Instant |  |
| 11 | Mastermind's Acquisition | Sorcery |  |
| 11 | Aetherflux Reservoir | Artifact |  |
| 10 | Mishra's Factory | Land |  |
| 10 | Mausoleum Secrets | Instant |  |
| 10 | Mutavault | Land |  |
| 9 | Malakir Rebirth // Malakir Mire | Instant // Land |  |
| 9 | Everflowing Chalice | Artifact |  |
| 8 | Takenuma, Abandoned Mire | Legendary Land |  |
| 8 | Chain of Smog | Sorcery |  |
| 8 | Professor Onyx | Legendary Planeswalker — Liliana |  |
| 8 | Ulcerate | Instant |  |
| 8 | Lively Dirge | Sorcery |  |
| 8 | Not Dead After All | Instant |  |
| 8 | Cruelclaw's Heist | Sorcery |  |
| 8 | Goryo's Vengeance | Instant — Arcane | GORYO |
| 8 | The Soul Stone | Legendary Artifact — Infinity Stone |  |
| 7 | Jeweled Amulet | Artifact | AMULET |
| 7 | Homeward Path | Land |  |
| 7 | Prismatic Vista | Land |  |
| 7 | Victim of Night | Instant |  |
| 6 | Toxic Deluge | Sorcery |  |
| 6 | Inkmoth Nexus | Land |  |
| 6 | Persist | Sorcery |  |
| 6 | Funeral Charm | Instant |  |
| 6 | Mind Stone | Artifact |  |
| 6 | Blinkmoth Nexus | Land |  |
| 5 | Fell the Profane // Fell Mire | Instant // Land |  |
| 5 | Shizo, Death's Storehouse | Legendary Land |  |
| 5 | Strip Mine | Land |  |

Not in cards.json (type from Scryfall): Swamp, Saw in Half, Final Parting, Nykthos, Shrine to Nyx, Heartless Summoning, Corpse Dance, Lake of the Dead, Beseech the Queen, Unmarked Grave, Dismember, Cavern of Souls, Bitter Triumph, Insatiable Avarice, Pestilence, Diabolic Tutor, Bile Blight, Bazaar of Baghdad, Cut Down, Grasp of Darkness, Agatha's Soul Cauldron, Snuff Out, Imp's Mischief, Mastermind's Acquisition, Mishra's Factory, Mausoleum Secrets, Mutavault, Malakir Rebirth // Malakir Mire, Takenuma, Abandoned Mire, Chain of Smog, Professor Onyx, Ulcerate, Lively Dirge, Not Dead After All, Cruelclaw's Heist, The Soul Stone, Homeward Path, Prismatic Vista, Victim of Night, Toxic Deluge, Inkmoth Nexus, Persist, Funeral Charm, Blinkmoth Nexus, Fell the Profane // Fell Mire, Shizo, Death's Storehouse, Strip Mine

Lands, removal (Dismember, Bitter Triumph, Snuff Out, Cut Down, Grasp of Darkness, Bile Blight: our deck does not remove creatures), creature-support enchantments (Heartless Summoning, Pestilence) and Aristocrats pieces are in the table for completeness; they are not recommendations. "Engine key" is the `NAME2KEY` entry in `src/sim/tables.rs`; a blank means the simulator does not know the card.

## 2. Reanimation and graveyard package (per list, average / range over the 48)
| Role | K'rrik avg (range) | Cards (lists out of 48) | Ours |
|---|---|---|---|
| Put a creature in the yard from the library | 4.6 (3-6) | Entomb 48, Buried Alive 48, Final Parting 48, Unmarked Grave 42, Lively Dirge 8, Insatiable Avarice 28 (tutors only to top) | Entomb (1); Gamble / Diabolic Intent / LED discard / Lukka also fill it |
| Reanimation spells | 6.7 (4-9) | Reanimate 48, Animate Dead 48, Necromancy 48, Corpse Dance 46, Dance of the Dead 40, Shallow Grave 42, Exhume 17, Goryo's Vengeance 8, Persist 6, Malakir Rebirth 9 | Reanimate, Animate Dead, Exhume, Shallow Grave (4); Goryo's was cut |
| Discard / sacrifice outlets (no creature) | 3.4 (2-4) | Sacrifice 48, Saw in Half 48, Corpse Dance 46, Bazaar of Baghdad 19; plus creature outlets (Vilis, Blood Celebrant, Skirge, Broodlord) | LED (discards the hand), Burnt Offering, Culling the Weak |
| Draw / card advantage | 3.7 (2-5) | Necropotence 46, Yawgmoth's Will 44, Peer into the Abyss 38, Bolas's Citadel 19, Sensei's Top 16, The One Ring 15, Ad Nauseam 1 | Necropotence, Underworld Breach, Mnemonic Betrayal, Praetor's Grasp |
| Tutors | 8.9 (7-11) | Demonic Tutor, Vampiric Tutor, Grim Tutor 48 each, Imperial Seal 46, Beseech the Queen 43, Beseech the Mirror 48, Diabolic Tutor 24, Dark Petition 24, Mastermind's Acquisition 11 | Demonic/Vampiric/Mystical Tutor, Imperial Seal, Scheming Symmetry, Beseech the Mirror, Gamble, Intent, Pact, Consultation, Personal Tutor |

Findings:
- **Slots.** K'rrik spends about 11 slots on enter-the-yard plus reanimation (4.6 + 6.7) and about 9 on tutors (it has 3 tutors we do not: Grim Tutor, Beseech the Queen, plus Final Parting). We spend 5 (Entomb, Reanimate, Animate Dead, Exhume, Shallow Grave). That is because they need to return many different creatures and loop them, while we need one Griselbrand (Griselbrand is the only creature; polymorph supplies the rest).
- **Necropotence** is in 46 of 48, so it is part of their core too; **Ad Nauseam is in 1**. They use Peer into the Abyss (7 mana, 38 lists) as the finisher/draw; that is the same stand-in role Peer already has in our simulator for a held Consultation.
- **Not available to us:** Unmarked Grave (nonlegendary only; Griselbrand is legendary), Buried Alive (creatures only; measured -1.1 in research/18), Goryo's (legendary creature; measured -0.9 and cut), Vile Entomber and all other creature tutors.
- **What they have that we lack:** a second flash/instant way back (Necromancy, Corpse Dance), a lot of tutors-that-also-fill-the-yard (Final Parting), Yawgmoth's Will (44/48, also in Silas lists 38/48) and the sacrifice-for-mana outlet.
- **Reality check.** Their deck's win needs 3+ creatures in play; ours needs one Griselbrand, so many of their slots (reanimation redundancy, sacrifice fodder) are worth less to us. The cards that survive that filter are the ones in section 3.

## 3. Top 10 candidates for our deck
Non-creature, U/B/R, not in `poly_rog_final.txt`, not Thassa's Oracle combos. "Lists" are out of 48. "Key" is `NAME2KEY`; a key means the simulator can be asked to test the card now (a card that shares a key with another card, such as Dance of the Dead with Animate Dead, is modelled as that card).

| # | Card | Lists | Key | What it would do for us |
|---|---|---|---|---|
| 1 | Necromancy | 48 | NECROMANCY | Three-mana reanimation with flash, in the engine already (own removal class since research/20). A fifth Griselbrand-return that can be cast at instant speed (with flash the creature is sacrificed at the next cleanup step, so that use only suits a draw-seven-and-win turn) and can take a creature from any graveyard; cast at sorcery speed it is a plain Animate Dead-style Aura that is not stopped by removal on Rograkh. Not yet in a final list. Test it as a swap for Exhume (the weakest of the four, 17 K'rrik lists). |
| 2 | Grim Tutor | 48 | GRIMTUT | {1}{B}{B} sorcery tutor for any card, 3 life (fine: mono-black life costs are free to us, and Necropotence pays them anyway). Finds Necropotence, Breach, Brain Freeze, Griselbrand, a polymorph spell or LED. Slow next to Vampiric but mana-cheap enough to hold up Reanimate mana the same turn. In the engine. |
| 3 | Yawgmoth's Will | 44 | none | After a failed or partial attempt: replay LED, rituals, Petal, Entomb, Breach from the yard in one turn. The field plays it in 44 K'rrik lists and 38 Silas lists; 19_web ranked it first and noted that the engine needs a model for after-the-attempt play. Currently a stand-in for held Pact only. |
| 4 | Dance of the Dead | 40 | ANIMATE | Two-mana Aura reanimation (the creature enters tapped, gets +1/+1, is sacrificed if the Aura leaves); a second Animate Dead in effect, cheaper than Necromancy. Shares the ANIMATE key, so the simulator would count it as an Animate Dead clone (it is, apart from entering tapped). Only worth a slot if Exhume/Shallow Grave test worse. |
| 5 | Corpse Dance | 46 | none | Instant, {2}{B}, buyback {2}: returns the top creature of the yard (Griselbrand, the only creature there) with haste, exiled at the next end step. Instant speed and buyback mean a Griselbrand draw-seven turn at the opponent's end step or in response to something, but exiling Griselbrand means it is a one-turn win line only (the same as Goryo's). Needs a new model line; ranked low because of Goryo's -0.9. |
| 6 | Insatiable Avarice | 28 | none | {B} spree: +{2} tutor to the top of the library (3 mana total, like a Vampiric that costs 2 more), +{B}{B} draw three and lose 3 life (3 mana), or both for 6. A flexible tutor/draw that the engine does not model; 28 of 48 lists. |
| 7 | Sacrifice | 48 | none | Instant, {B}: sacrifice a creature, add B equal to its mana value. Reanimate then Sacrifice Griselbrand yields BBBBBBBB: it pays for Brain Freeze or Underworld Breach follow-ups in the same turn. But sacrificing Griselbrand loses the draw-seven engine (we win with Griselbrand in play), so this is a niche rescue / Plan B outlet and a possible discard-outlet for polymorph fodder. Unlikely to beat the baseline; list so it is considered. |
| 8 | Final Parting | 48 | none | {3}{B}{B} sorcery (5 mana): tutor two cards, one to hand and one to the yard: Griselbrand to the yard and Reanimate to the hand in one card. Too expensive for the 2-3 mana line; only a candidate if we want a second entomb effect. |
| 9 | Imp's Mischief | 11 | none | Two-mana instant: change the target of a spell with a single target, losing life equal to its MV. Our redirect pieces (Swat, Misdirection, Redirect Lightning, Ricochet Trap) count as counters per the owner's ruling; this would be another black one. Lowest priority; only 11 lists. |
| 10 | Lively Dirge | 8 | none | {B} spree: +{1} search the library for any card and put it in the yard (an Entomb for any card at 2 mana, so it also entombs Breach or Brain Freeze), +{2} return up to two creatures with total mana value 4 or less (cannot return Griselbrand). Only 8 lists; included as a second entomb effect. |

Also seen but not recommended: Peer into the Abyss (38, 7 mana, already a stand-in), Jet Medallion (48, black spells cost 1 less: a 2-mana artifact that helps only the sorcery-speed tutors; poor), Beseech the Queen (43, worse than Beseech the Mirror for our MV curve), Unmarked Grave (42, nonlegendary only), Buried Alive and Goryo's (measured negative), Heartless Summoning (creature cost reduction), Bolas's Citadel (19), Sensei's Top (16), Dark Petition and Diabolic Tutor (24 each, 4-5 mana), Talon Gates (38), Urza's Saga (45), Emergence Zone (40; already in the 19_web notes), Manifold/Voltaic Key (19/21; the engine has KEY, already tested).

Not recommended on purpose: Pestilence, Saw in Half, removal spells, and all the creature tutors; none helps a Griselbrand reanimation with a Brain Freeze finish.

## Short read
1. The **same core** is shared: Entomb, Reanimate, Animate Dead, Necropotence, Demonic/Vampiric Tutor, Dark Ritual, Cabal Ritual, LED, Imperial Seal. Nothing here says our reanimation count is wrong.
2. The two **cards worth a test first** are Necromancy and Grim Tutor (both in 48 of 48 lists and both already in the simulator), then Yawgmoth's Will (needs the post-attempt model).
3. The package differences are structural: K'rrik runs about 20 creatures and 11 reanimation/entomb slots because it needs many bodies; we run 5.

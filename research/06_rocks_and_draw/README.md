# Mana rocks and draw engines in the weakest land slot

`extras.py` puts each candidate in the slot of the weakest land (Glimmervoid), once with the tapped two-mana lands in
the list and once without them, and tests Mystic Remora and Rhystic Study with the `remoraDraws` / `rhysticDraws`
what-if settings (the cards they would have drawn by turn 2). `report.txt` has every row.

Result: no rock earns the slot. Jeweled Amulet -0.04 (+0.07 without the tapped lands), Arcane Signet and Fellwar Stone
-0.06, Curse of Opulence -0.09, the Talismans -0.10 to -0.22, Guild Artisan -0.23. The four tapped two-mana lands
beat four of the rocks together by 0.93. Mystic Remora and Rhystic Study cost 0.35 points of score and 0.54 of "by
turn 2" each: a hand that is kept already has its line, so the extra cards rarely change the turn.

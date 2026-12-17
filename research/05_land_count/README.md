# How many lands?

`lands.py` walks from the 37-land list down to 28: at each step the weakest land goes out and the best protection
card not yet in the list comes in (`sN_*` files), and every list on the path then plays the same 200,000 games
(`eN_*`, `report.txt`). `lands_NN.txt` are the lists.

Result: turn 1 does not move (8.2 to 8.4%). "By turn 2" falls by about 0.6 points per land. Backup peaks at 32 lands
(31.1% of attempts by turn 2). On the main score 36 lands is the top (+0.12), 35 is level, and it is downhill from 34.
If an attempt without protection is worth only a third, 33 to 36 lands are equal; if it is worth three quarters, 37 is
best.

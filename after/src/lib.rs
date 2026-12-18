//! Rust port of research/15_review/convert_review.py (+ conv.py), research/14_card_scan/necro_model.py and the
//! win-rate combination (research/13_win_rate/winrate.py, research/15_review/rate.py, final.py, sens.py).
//! `rules` holds the pure functions (mana, ways, wins, sample_core) with no I/O, so the simulator can call them directly.
pub mod rng;
pub mod rules;
pub mod trace;
pub mod convert;
pub mod necro;
pub mod winrate;
pub mod rate;
pub mod pod;
pub mod verify;
pub mod adn;

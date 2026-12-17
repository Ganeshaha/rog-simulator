//! Rograkh / Silas goldfish simulators (Rust port of the original JavaScript engine).
//!
//! * [`sim`]  — the Rograkh/Silas engine (Ad Nauseam, Necropotence, polymorph lists and imported tournament lists)
//! * [`dack`] — the Dack Fayden, Helping Hand engine
//! * [`pool`] — running many games on every core
//! * [`util`] — the random number generator and the JavaScript number formatting the reports use
pub mod util;
pub mod sim;
pub mod dack;
pub mod pool;

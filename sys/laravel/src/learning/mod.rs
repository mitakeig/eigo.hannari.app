//! The learning core (spec §6): spaced review, mastery, streak, round selection, weekly trend, the weekend boss round.
//!
//! This module is this project's own code, not part of Laravel Rust's layout. It is pure:
//! no `laravel::` imports, no database, no clock and no randomness of its own. Time and the random
//! seed are arguments, so every rule can be tested with fixed values and survives framework changes.
//! `crate::actions` (Step 07) does the database reading and writing and calls into here.

pub mod boss;
pub mod day;
pub mod mastery;
pub mod review;
pub mod rng;
pub mod selection;
pub mod streak;
pub mod summary;
pub mod trend;

pub use day::Day;

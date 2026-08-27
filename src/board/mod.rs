//! Bare `chop` — the day, at a glance.
//!
//! The board is the reason the binary is worth installing for someone who
//! never runs another subcommand: it answers "what is open, how long has it
//! been open, and who am I waiting on" without opening an editor.

pub mod render;

pub use render::run;

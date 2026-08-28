//! The chop: one day's work record, as data.
//!
//! Three properties this module exists to guarantee, because everything else
//! in the crate rests on them:
//!
//! - **Order is the signal.** Blocks are numbered by priority, and nothing
//!   here reorders them. A reorder is an act of the author's judgment, never
//!   a side effect of parsing or rendering.
//! - **The head is the identity.** An item is `<head> — <today's state>`, and
//!   it is tracked across days by its head alone (`key`). Rename a head and
//!   you have retired one item and created another; the linter says so.
//! - **Rendering reads no clock and loses no bytes.** `render(parse(x)) == x`
//!   for any chop this crate wrote. Timestamps are stamped by `take` and
//!   `roll`, never by `render`, precisely so that invariant holds.

pub mod id;
pub mod key;
pub mod name;
pub mod model;
pub mod parse;
pub mod render;
pub mod walk;

pub use model::{Block, Chop, Section};

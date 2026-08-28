//! ChopBlock — a daily work record with a grammar.
//!
//! The model is the interface, the file is the state, and this crate is the
//! round-trip between them. The library half exists so the integration tests
//! can reach the parser and the renderer directly: the invariant that
//! `render(parse(x)) == x` is the foundation everything else rests on, and it
//! deserves to be tested against the real example files rather than through a
//! subprocess.

pub mod board;
pub mod block;
pub mod history;
pub mod lint;
pub mod pack;
pub mod packet;
pub mod pending;
pub mod roll;
pub mod stats;
pub mod ui;

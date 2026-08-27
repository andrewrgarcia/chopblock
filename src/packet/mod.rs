//! The round-trip: what travels to a model, and what comes back.
//!
//! `print` wraps a chop in instructions a chat model can act on; `take`
//! unwraps the reply and refuses to write it unless nothing was lost. The two
//! halves share one rule: the model may rewrite the record, but it may not
//! silently shrink it.

pub mod print;
pub mod protocol;
pub mod take;

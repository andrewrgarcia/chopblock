//! Terminal presentation: colour policy, heat scale, humanizers.
//!
//! Nothing here knows what a chop is. Colour is decided once, here, so no
//! other module has to ask whether it is talking to a terminal.

pub mod heat;
pub mod style;

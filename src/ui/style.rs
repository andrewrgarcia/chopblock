//! Colour policy and the shared header/footer furniture.
//!
//! Colour is decided once, at the boundary: if stdout is not a terminal, or
//! NO_COLOR is set, every helper here degrades to plain text. Callers never
//! branch on it — a redirected `chop stats` is diffable without a filter.
//!
//! The decision itself is a pure function of two inputs, kept separate from
//! the ambient lookup that supplies them. That split is deliberate: a test
//! that asks the *process* whether it has a terminal answers differently under
//! `cargo test` (stdout is the developer's terminal) than under `cargo test |
//! cat` (stdout is a pipe), which makes it a test of the invocation rather
//! than of the code. `decide` can be checked exhaustively; `color_enabled`
//! only wires it to the environment.

use std::io::IsTerminal;
use std::sync::OnceLock;

static COLOR: OnceLock<bool> = OnceLock::new();

/// The policy, as a pure function. NO_COLOR wins over everything — that is the
/// point of the convention (https://no-color.org): a user who sets it should
/// never have to also redirect.
pub fn decide(no_color: bool, is_tty: bool) -> bool {
    !no_color && is_tty
}

/// Whether this process should emit colour. Resolved once, then cached.
pub fn color_enabled() -> bool {
    *COLOR.get_or_init(|| {
        decide(
            std::env::var_os("NO_COLOR").is_some(),
            std::io::stdout().is_terminal(),
        )
    })
}

/// A heavy rule, the ygg sniff-header separator.
pub fn rule(width: usize) -> String {
    "━".repeat(width)
}

/// A light rule, for inside a block.
pub fn thin_rule(width: usize) -> String {
    "─".repeat(width)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_are_the_width_asked_for() {
        assert_eq!(rule(3).chars().count(), 3);
        assert_eq!(thin_rule(10).chars().count(), 10);
    }

    #[test]
    fn colour_needs_a_terminal_and_no_veto() {
        assert!(decide(false, true), "a plain terminal run is coloured");
        assert!(!decide(false, false), "a pipe is never coloured");
    }

    #[test]
    fn no_color_wins_even_on_a_terminal() {
        assert!(!decide(true, true));
        assert!(!decide(true, false));
    }

    /// Whatever the environment, asking twice gives the same answer — nothing
    /// downstream should see colour appear halfway through a run.
    #[test]
    fn the_decision_is_stable_within_a_process() {
        assert_eq!(color_enabled(), color_enabled());
    }
}
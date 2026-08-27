//! Colour policy and the shared header/footer furniture.
//!
//! Colour is decided once, at the boundary: if stdout is not a terminal, or
//! NO_COLOR is set, every helper here degrades to plain text. Callers never
//! branch on it — a redirected `chop stats` is diffable without a filter.

use std::io::IsTerminal;
use std::sync::OnceLock;

static COLOR: OnceLock<bool> = OnceLock::new();

/// Whether this process should emit colour. Resolved once, then cached.
pub fn color_enabled() -> bool {
    *COLOR.get_or_init(|| {
        if std::env::var_os("NO_COLOR").is_some() {
            return false;
        }
        std::io::stdout().is_terminal()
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
    fn a_redirected_run_is_plain() {
        // The test harness captures stdout, so this process is never a tty.
        assert!(!color_enabled());
    }
}

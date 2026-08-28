//! The versioned instruction block every chop carries.
//!
//! It lives inside the file rather than in the tool because Mode A has to work
//! with nothing installed: paste a chop into any chat window and the rules
//! come with it. That is the whole zero-install claim, and it is why the block
//! is duplicated into every file instead of being referenced by URL.

/// The token that identifies the block. Tools locate it by this prefix and
/// read the version that follows, so the text may change without breaking
/// detection.
pub const MARKER: &str = "<!-- chopblock:protocol ";

/// Version this build writes.
pub const VERSION: &str = "0.2";

/// The block `chop new` and `chop roll` write.
pub const BLOCK: &str = include_str!("protocol_0_2.txt");

/// The version declared by a chop's preamble, if it has a protocol block.
pub fn version_of(preamble: &[String]) -> Option<String> {
    preamble
        .iter()
        .find_map(|l| l.strip_prefix(MARKER))
        .map(|rest| rest.trim().to_string())
}

pub fn is_current(preamble: &[String]) -> bool {
    version_of(preamble).as_deref() == Some(VERSION)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_block_declares_the_version_this_build_writes() {
        assert!(BLOCK.starts_with(MARKER));
        let preamble: Vec<String> = BLOCK.lines().map(String::from).collect();
        assert_eq!(version_of(&preamble).as_deref(), Some(VERSION));
        assert!(is_current(&preamble));
    }

    #[test]
    fn a_chop_without_the_block_reports_no_version() {
        let preamble = vec!["# Block — 2026-03-09".to_string()];
        assert_eq!(version_of(&preamble), None);
        assert!(!is_current(&preamble));
    }

    #[test]
    fn the_examples_carry_a_current_block() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
        for chop in crate::block::walk::blocks_in(&dir) {
            assert!(
                is_current(&chop.preamble),
                "{:?} is missing a current protocol block",
                chop.path
            );
        }
    }
}

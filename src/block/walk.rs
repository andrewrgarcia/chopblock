//! Finding chops on disk.
//!
//! A block is any directory holding `YYYY-MM-DD.md` files. There is no config
//! file and no init step: the naming convention *is* the registry, which is
//! what lets someone drop a folder on a USB stick and have it still be a block
//! on the other machine.

use std::path::{Path, PathBuf};

use super::model::Block;
use super::parse::parse;

/// Is this file stem a block? See `name::parse` for the shapes accepted.
pub fn is_block_name(stem: &str) -> bool {
    super::name::parse(stem).is_some()
}

/// Every chop file in a block, oldest first. Lexical order is chronological
/// because the names are ISO dates — that is why the format insists on them.
pub fn block_paths(board: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(board) else {
        return Vec::new();
    };

    let mut named: Vec<(super::name::BlockName, PathBuf)> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("md"))
        .filter_map(|p| {
            let stem = p.file_stem()?.to_str()?;
            Some((super::name::parse(stem)?, p))
        })
        .collect();

    // By anchor date, then by id — so two blocks sharing a date have a stable
    // order rather than whatever the filesystem happened to return.
    named.sort_by_key(|(n, _)| super::name::sort_key(n));
    named.into_iter().map(|(_, p)| p).collect()
}

/// Read and parse every chop in a block, oldest first. Unreadable files are
/// skipped rather than fatal: one bad file costs that file, not the block.
pub fn blocks_in(board: &Path) -> Vec<Block> {
    block_paths(board)
        .into_iter()
        .filter_map(|p| {
            let text = std::fs::read_to_string(&p).ok()?;
            Some(parse(&text, Some(p)))
        })
        .collect()
}

/// The chop for a given date, or the most recent one when `date` is None.
pub fn find(board: &Path, date: Option<&str>) -> Option<Block> {
    match date {
        // Resolve by anchor date rather than by filename: the caller knows the
        // day, not the id, and a legacy name answers to the same date.
        Some(d) => blocks_in(board)
            .into_iter()
            .find(|b| b.date() == Some(d)),
        None => blocks_in(board).pop(),
    }
}

/// The chop immediately before `date` in the block, for `prev`-aware linting.
pub fn previous(board: &Path, date: &str) -> Option<Block> {
    blocks_in(board)
        .into_iter()
        .filter(|c| c.date().map_or(false, |d| d < date))
        .next_back()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_block_named_files_count() {
        assert!(is_block_name("BLOCK-20260309-7c1e9a04"));
        assert!(is_block_name("BLOCK-20260309"));
        assert!(is_block_name("2026-03-09"), "v0.1 names are still read");
        assert!(!is_block_name("README"));
        assert!(!is_block_name("2026-3-9"));
        assert!(!is_block_name("20260309"));
    }

    #[test]
    fn the_examples_directory_is_a_board() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
        let paths = block_paths(&dir);
        assert_eq!(paths.len(), 2, "expected two example chops");
        // README.md must not be mistaken for a chop.
        assert!(paths.iter().all(|p| p.file_stem().unwrap() != "README"));
    }

    #[test]
    fn chops_come_back_in_date_order() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
        let chops = blocks_in(&dir);
        assert_eq!(chops[0].date(), Some("2026-03-09"));
        assert_eq!(chops[1].date(), Some("2026-03-10"));
    }

    #[test]
    fn previous_finds_yesterday_and_nothing_before_the_first() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
        assert_eq!(
            previous(&dir, "2026-03-10").and_then(|c| c.date().map(String::from)),
            Some("2026-03-09".into())
        );
        assert!(previous(&dir, "2026-03-09").is_none());
    }
}

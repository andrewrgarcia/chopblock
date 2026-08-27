//! Finding chops on disk.
//!
//! A block is any directory holding `YYYY-MM-DD.md` files. There is no config
//! file and no init step: the naming convention *is* the registry, which is
//! what lets someone drop a folder on a USB stick and have it still be a block
//! on the other machine.

use std::path::{Path, PathBuf};

use super::model::Chop;
use super::parse::parse;

/// `2026-03-09` — the only filename shape a chop may have.
pub fn is_chop_name(stem: &str) -> bool {
    let b = stem.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

/// Every chop file in a block, oldest first. Lexical order is chronological
/// because the names are ISO dates — that is why the format insists on them.
pub fn chop_paths(block: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(block) else {
        return Vec::new();
    };

    let mut out: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("md"))
        .filter(|p| {
            p.file_stem()
                .and_then(|s| s.to_str())
                .map_or(false, is_chop_name)
        })
        .collect();

    out.sort();
    out
}

/// Read and parse every chop in a block, oldest first. Unreadable files are
/// skipped rather than fatal: one bad file costs that file, not the block.
pub fn chops_in(block: &Path) -> Vec<Chop> {
    chop_paths(block)
        .into_iter()
        .filter_map(|p| {
            let text = std::fs::read_to_string(&p).ok()?;
            Some(parse(&text, Some(p)))
        })
        .collect()
}

/// The chop for a given date, or the most recent one when `date` is None.
pub fn find(block: &Path, date: Option<&str>) -> Option<Chop> {
    match date {
        Some(d) => {
            let p = block.join(format!("{d}.md"));
            let text = std::fs::read_to_string(&p).ok()?;
            Some(parse(&text, Some(p)))
        }
        None => chops_in(block).pop(),
    }
}

/// The chop immediately before `date` in the block, for `prev`-aware linting.
pub fn previous(block: &Path, date: &str) -> Option<Chop> {
    chops_in(block)
        .into_iter()
        .filter(|c| c.date().map_or(false, |d| d < date))
        .next_back()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_iso_dated_files_are_chops() {
        assert!(is_chop_name("2026-03-09"));
        assert!(!is_chop_name("2026-3-9"));
        assert!(!is_chop_name("README"));
        assert!(!is_chop_name("2026-03-09-notes"));
        assert!(!is_chop_name("20260309"));
    }

    #[test]
    fn the_examples_directory_is_a_block() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
        let paths = chop_paths(&dir);
        assert_eq!(paths.len(), 2, "expected two example chops");
        // README.md must not be mistaken for a chop.
        assert!(paths.iter().all(|p| p.file_stem().unwrap() != "README"));
    }

    #[test]
    fn chops_come_back_in_date_order() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
        let chops = chops_in(&dir);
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

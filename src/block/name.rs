//! Block filenames.
//!
//! Canonical form is `BLOCK-YYYYMMDD-<shortid>.md`, following the same shape
//! FUR uses for its long-form files. Three things it buys:
//!
//! - **Identity without opening the file.** `ls` answers which block is which,
//!   and a block pasted into a chat or attached to a mail keeps its name.
//! - **Room for more than one block on a date.** Spans and a second block for
//!   the same day would collide under a bare date; the short id separates them.
//! - **Chronological sort for free**, because `YYYYMMDD` sorts as text.
//!
//! The id stays optional. A block typed by hand has no id yet, so
//! `BLOCK-20260827.md` is legal, and so is the plain `2026-08-27.md` that
//! format v0.1 used. Both are read without complaint; `chop lint` hints that a
//! rename is available, and the first write that mints an id renames the file.
//! A format that cannot read what it wrote last month is not a durable format.

/// What a block filename tells us: the anchor date, and the short id if the
/// name carries one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockName {
    /// `2026-08-27` — normalized to ISO regardless of the filename's shape.
    pub date: String,
    pub short_id: Option<String>,
    /// True when the name is not the canonical `BLOCK-…` form.
    pub legacy: bool,
}

const PREFIX: &str = "BLOCK-";

/// Parse a file stem. `None` means "not a block", which is how `README.md` and
/// `evidence/` survive living in the same directory.
pub fn parse(stem: &str) -> Option<BlockName> {
    if let Some(rest) = stem.strip_prefix(PREFIX) {
        let (compact, short_id) = match rest.split_once('-') {
            Some((d, id)) => (d, Some(id)),
            None => (rest, None),
        };

        if compact.len() != 8 || !compact.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        if let Some(id) = short_id {
            if id.is_empty() || !id.bytes().all(|c| c.is_ascii_hexdigit()) {
                return None;
            }
        }

        return Some(BlockName {
            date: format!("{}-{}-{}", &compact[0..4], &compact[4..6], &compact[6..8]),
            short_id: short_id.map(str::to_string),
            legacy: false,
        });
    }

    // Format v0.1 wrote a bare ISO date. Still read, never written.
    let b = stem.as_bytes();
    let iso = b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit());

    iso.then(|| BlockName {
        date: stem.to_string(),
        short_id: None,
        legacy: true,
    })
}

/// The canonical filename for a block.
pub fn canonical(date: &str, short_id: Option<&str>) -> String {
    let compact: String = date.chars().filter(|c| c.is_ascii_digit()).collect();
    match short_id {
        Some(id) => format!("{PREFIX}{compact}-{id}.md"),
        None => format!("{PREFIX}{compact}.md"),
    }
}

/// Sort key: the compact date first so blocks order chronologically, then the
/// id so two blocks sharing a date have a stable order rather than whatever
/// the filesystem returns.
pub fn sort_key(name: &BlockName) -> (String, String) {
    (
        name.date.clone(),
        name.short_id.clone().unwrap_or_default(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_canonical_name_carries_date_and_id() {
        let got = parse("BLOCK-20260827-95b3d845").expect("parses");
        assert_eq!(got.date, "2026-08-27");
        assert_eq!(got.short_id.as_deref(), Some("95b3d845"));
        assert!(!got.legacy);
    }

    #[test]
    fn a_block_without_an_id_yet_is_still_a_block() {
        let got = parse("BLOCK-20260827").expect("parses");
        assert_eq!(got.date, "2026-08-27");
        assert_eq!(got.short_id, None);
        assert!(!got.legacy);
    }

    #[test]
    fn version_one_names_are_still_read() {
        let got = parse("2026-08-27").expect("parses");
        assert_eq!(got.date, "2026-08-27");
        assert!(got.legacy, "so lint can offer the rename");
    }

    #[test]
    fn everything_else_is_not_a_block() {
        for stem in [
            "README",
            "BLOCK-2026-08-27",  // not compact
            "BLOCK-202608",      // too short
            "BLOCK-20260827-",   // empty id
            "BLOCK-20260827-zz", // not hex
            "block-20260827",    // case matters
            "2026-8-27",
            "notes-20260827",
        ] {
            assert!(parse(stem).is_none(), "{stem} should not parse");
        }
    }

    #[test]
    fn round_trip_through_the_canonical_name() {
        let name = canonical("2026-08-27", Some("95b3d845"));
        assert_eq!(name, "BLOCK-20260827-95b3d845.md");
        let back = parse(name.trim_end_matches(".md")).expect("parses");
        assert_eq!(back.date, "2026-08-27");
        assert_eq!(back.short_id.as_deref(), Some("95b3d845"));
    }

    #[test]
    fn names_sort_chronologically_then_by_id() {
        let mut names: Vec<BlockName> = [
            "BLOCK-20260310-4d0f8b27",
            "BLOCK-20260309-7c1e9a04",
            "BLOCK-20260310-0a0a0a0a",
        ]
        .iter()
        .map(|s| parse(s).unwrap())
        .collect();

        names.sort_by_key(sort_key);

        let dates: Vec<&str> = names.iter().map(|n| n.date.as_str()).collect();
        assert_eq!(dates, vec!["2026-03-09", "2026-03-10", "2026-03-10"]);
        assert_eq!(names[1].short_id.as_deref(), Some("0a0a0a0a"));
    }

    #[test]
    fn a_legacy_name_and_a_canonical_one_agree_on_the_date() {
        assert_eq!(parse("2026-08-27").unwrap().date, parse("BLOCK-20260827").unwrap().date);
    }
}

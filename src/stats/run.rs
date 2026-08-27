//! `chop stats` — built in M4 (DESIGN.md §7).

pub fn run(_block: &str) -> i32 {
    crate::pending::pending("stats", "M4")
}

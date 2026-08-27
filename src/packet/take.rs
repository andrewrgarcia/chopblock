//! `chop take` — accept, verify, write. Built in M2 (DESIGN.md §7).

pub fn run(
    _block: &str,
    _file: Option<&str>,
    _stdin: bool,
    _stamp: bool,
    _diff: bool,
    _force: bool,
) -> i32 {
    crate::pending::pending("take", "M2")
}

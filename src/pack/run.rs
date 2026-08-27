//! `chop pack` / `chop prompt` — built in M4 (DESIGN.md §7).

pub fn run(
    _block: &str,
    _days: Option<usize>,
    _since: Option<&str>,
    _out: Option<&str>,
    _copy: bool,
    _prompt: Option<&str>,
) -> i32 {
    crate::pending::pending("pack", "M4")
}

pub fn prompt(_name: &str) -> i32 {
    crate::pending::pending("prompt", "M4")
}

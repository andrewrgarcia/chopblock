//! `chop print` — the front door. Built in M2 (DESIGN.md §7).

pub fn run(
    _block: &str,
    _date: Option<&str>,
    _copy: bool,
    _context: Option<usize>,
    _mode: &str,
    _bare: bool,
) -> i32 {
    crate::pending::pending("print", "M2")
}

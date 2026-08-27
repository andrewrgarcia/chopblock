//! `chop new` / `chop roll` — built in M3 (DESIGN.md §7).

pub fn new(_block: &str, _date: Option<&str>) -> i32 {
    crate::pending::pending("new", "M3")
}

pub fn roll(_block: &str, _date: Option<&str>, _no_detail: bool, _stdout: bool, _force: bool) -> i32 {
    crate::pending::pending("roll", "M3")
}

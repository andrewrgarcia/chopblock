//! `.chop/history/` — the take trail. Built in M2 (DESIGN.md §7).
//!
//! Disposable by design: it holds a snapshot per `take` so `undo` is possible
//! and so `log` can answer "when did I close that", but deleting it costs
//! nothing except undo. The chops are the record.

pub fn log(_block: &str, _date: Option<&str>) -> i32 {
    crate::pending::pending("log", "M2")
}

pub fn undo(_block: &str, _date: Option<&str>) -> i32 {
    crate::pending::pending("undo", "M2")
}

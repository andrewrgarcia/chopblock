//! Not yet built — see DESIGN.md §7.
//!
//! The command exists in the CLI so the surface is fixed and the milestone
//! that fills it cannot quietly change the contract.

pub fn pending(name: &str, milestone: &str) -> i32 {
    eprintln!("⚠️  `chop {name}` is not built yet (DESIGN.md §7, {milestone}).");
    2
}


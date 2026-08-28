//! Drawing the board.
//!
//! Ages are computed from the whole block, not from the single file, because
//! "days open" is a property of the record rather than of the day — an item
//! carried for a week says something the week's last file cannot.

use std::collections::HashMap;
use std::path::Path;

use colored::Colorize;

use crate::block::{walk, Block};
use crate::ui::heat;
use crate::ui::style::color_enabled;

/// First appearance of every item key in the block, as a date string.
fn first_seen(chops: &[Block]) -> HashMap<String, String> {
    let mut out: HashMap<String, String> = HashMap::new();
    for chop in chops {
        let Some(date) = chop.date() else { continue };
        for (_, item) in chop.chops() {
            out.entry(item.key()).or_insert_with(|| date.to_string());
        }
    }
    out
}

/// Whole days between two ISO dates. Returns 0 rather than failing on a
/// malformed date — the linter is what complains about those.
fn days_between(from: &str, to: &str) -> i64 {
    use chrono::NaiveDate;
    let (Ok(a), Ok(b)) = (
        NaiveDate::parse_from_str(from, "%Y-%m-%d"),
        NaiveDate::parse_from_str(to, "%Y-%m-%d"),
    ) else {
        return 0;
    };
    (b - a).num_days().max(0)
}

fn flags(item: &crate::block::Chop) -> String {
    format!(
        "{}{}{}{}{}",
        if item.urgent { "!" } else { " " },
        if item.has_tag("#slipped") { "S" } else { " " },
        if item.waits().is_empty() { " " } else { "@" },
        if item.has_tag("#policy") { "P" } else { " " },
        if item.has_tag("#blocked") { "B" } else { " " },
    )
}

/// Markdown emphasis is for the file, not the terminal. Stripping it here
/// keeps the board readable without touching a byte of the record.
fn plain(s: &str) -> String {
    s.replace("**", "").replace('`', "")
}

fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        return s.to_string();
    }
    let kept: String = s.chars().take(n.saturating_sub(1)).collect();
    format!("{kept}…")
}

pub fn run(block: &str, date: Option<&str>) -> i32 {
    let dir = Path::new(block);
    let chops = walk::blocks_in(dir);

    if chops.is_empty() {
        eprintln!("⚠️  no blocks in '{}' — run `chop new` to start one", block);
        return 1;
    }

    let today = match date {
        Some(d) => match chops.iter().find(|c| c.date() == Some(d)) {
            Some(c) => c.clone(),
            None => {
                eprintln!("⚠️  no block for {d} in '{block}'");
                return 1;
            }
        },
        None => chops.last().cloned().unwrap(),
    };

    let today_date = today.date().unwrap_or("????-??-??").to_string();
    let seen = first_seen(&chops);

    let open: Vec<_> = today.chops().filter(|(_, i)| !i.closed).collect();
    let closed = today.chops().filter(|(_, i)| i.closed).count();
    let slipped = open.iter().filter(|(_, i)| i.has_tag("#slipped")).count();

    let mut waits: Vec<(String, usize)> = Vec::new();
    for (_, item) in &open {
        for w in item.waits() {
            match waits.iter_mut().find(|(k, _)| *k == w) {
                Some(slot) => slot.1 += 1,
                None => waits.push((w, 1)),
            }
        }
    }
    waits.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));

    // ── header ────────────────────────────────────────────────────────
    let name = dir
        .canonicalize()
        .ok()
        .and_then(|p| p.file_name().map(|f| f.to_string_lossy().to_string()))
        .unwrap_or_else(|| block.to_string());

    let waiting = if waits.is_empty() {
        String::new()
    } else {
        let list: Vec<String> = waits.iter().map(|(w, n)| format!("{w}({n})")).collect();
        format!(" · waiting on {}", list.join(" "))
    };

    let latest = date.is_none() && chops.last().and_then(|c| c.date()) == Some(&today_date);
    let stale = if latest { "" } else { " (not the latest)" };

    let id = today
        .short_id()
        .map(|i| format!(" #{i}"))
        .unwrap_or_default();
    let span = match today.until() {
        Some(u) => format!("{today_date} → {u}"),
        None => today_date.clone(),
    };

    if color_enabled() {
        println!(
            "{}  {}  {} · {} open · {} slipped{}{}",
            "🔪 chop".magenta().bold(),
            format!("{name}/").cyan().bold(),
            format!("{span}{id}"),
            open.len(),
            slipped,
            waiting,
            stale
        );
    } else {
        println!(
            "🔪 chop  {name}/  {span}{id} · {} open · {slipped} slipped{waiting}{stale}",
            open.len()
        );
    }
    println!();

    // ── blocks ────────────────────────────────────────────────────────
    for b in &today.sections {
        let heading = format!("{} · {}", b.num, b.name);
        if color_enabled() {
            println!("{}", heading.cyan().bold());
        } else {
            println!("{heading}");
        }

        for item in &b.chops {
            let mark = if item.closed { "[x]" } else { "[ ]" };
            let f = flags(item);
            let age = if item.closed {
                "    ".to_string()
            } else {
                let from = seen.get(&item.key()).map(String::as_str).unwrap_or(&today_date);
                format!("{:>2}d ", days_between(from, &today_date))
            };
            let text = truncate(&plain(&item.text), 62);

            if color_enabled() {
                let days = seen
                    .get(&item.key())
                    .map(|from| days_between(from, &today_date))
                    .unwrap_or(0);
                let aged = if item.closed {
                    age.normal()
                } else {
                    age.color(heat::age_color(days))
                };
                let body = if item.closed {
                    text.color(heat::DIM)
                } else {
                    text.normal()
                };
                let marked = if item.closed {
                    mark.color(heat::GREEN)
                } else if item.urgent {
                    mark.color(heat::RED)
                } else {
                    mark.color(heat::GREY)
                };
                println!("  {marked} {f} {aged} {body}");
            } else {
                println!("  {mark} {f} {age} {text}");
            }
        }
        println!();
    }

    // ── footer ────────────────────────────────────────────────────────
    let budget = today.budget();
    let over = if open.len() > budget {
        format!(" · over budget ({budget})")
    } else {
        String::new()
    };
    let footer = format!(
        "🪵 {closed} closed · {} open · {slipped} slipped{over}",
        open.len()
    );
    println!("{}", crate::ui::style::thin_rule(72));
    if color_enabled() {
        println!(
            "{}  {}",
            footer.bold(),
            "flags: ! urgent  S slipped  @ waiting  P policy  B blocked".color(heat::GREY)
        );
    } else {
        println!("{footer}  flags: ! urgent  S slipped  @ waiting  P policy  B blocked");
    }

    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_between_counts_forward_only() {
        assert_eq!(days_between("2026-03-09", "2026-03-10"), 1);
        assert_eq!(days_between("2026-03-09", "2026-03-09"), 0);
        // A date after "today" is a broken record, not a negative age.
        assert_eq!(days_between("2026-03-11", "2026-03-09"), 0);
        assert_eq!(days_between("nonsense", "2026-03-09"), 0);
    }

    #[test]
    fn first_seen_remembers_the_earliest_day_an_item_appeared() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
        let chops = walk::blocks_in(&dir);
        let seen = first_seen(&chops);
        // The costing item is present on both example days.
        let key = crate::block::key::key("Cost the spring menu — first pass done on 14 of 19 dishes");
        assert_eq!(seen.get(&key).map(String::as_str), Some("2026-03-09"));
    }

    #[test]
    fn emphasis_is_stripped_for_display_only() {
        assert_eq!(plain("**Decide the gate** — `ESTADOREC`"), "Decide the gate — ESTADOREC");
    }

    #[test]
    fn truncation_never_exceeds_the_budget() {
        assert_eq!(truncate("short", 10), "short");
        assert_eq!(truncate("abcdefghij", 5).chars().count(), 5);
    }
}

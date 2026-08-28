//! `Block` → canonical text.
//!
//! Two rules make this module load-bearing:
//!
//! - **It reads no clock.** No timestamp, no `updated_at`, nothing derived
//!   from the environment. `take` and `roll` stamp; rendering only writes what
//!   is already in the struct. Without that rule, re-rendering an untouched
//!   chop would change it, and every diff would carry noise.
//! - **It is idempotent.** `render(parse(render(c))) == render(c)`. Blank runs
//!   are collapsed on the way out, so the second pass has nothing left to do.

use super::model::{Block, Chop, Section};

impl Chop {
    pub fn full(&self) -> String {
        let mut out = self.text.clone();
        for c in &self.cont {
            out.push(' ');
            out.push_str(c.trim());
        }
        out
    }

    pub fn key(&self) -> String {
        super::key::key(&self.full())
    }

    pub fn tags(&self) -> Vec<String> {
        self.full()
            .split_whitespace()
            .filter(|w| w.starts_with('#') && w.len() > 1)
            .map(|w| w.trim_end_matches(['.', ',', ')']).to_string())
            .collect()
    }

    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags().iter().any(|t| t == tag)
    }

    pub fn waits(&self) -> Vec<String> {
        self.full()
            .split_whitespace()
            .filter(|w| w.starts_with('@') && w.len() > 1)
            .map(|w| w.trim_end_matches(['.', ',', ')']).to_string())
            .collect()
    }

    pub fn has_evidence(&self) -> bool {
        let f = self.full();
        f.contains('→') || f.contains("->")
    }

    /// A dropped item: closed, with a stated reason.
    pub fn is_drop(&self) -> bool {
        self.text.trim_start().to_lowercase().starts_with("drop:")
    }

    pub fn render(&self) -> String {
        let mut out = format!(
            "- [{}] {}{}",
            if self.closed { "x" } else { " " },
            if self.urgent { "! " } else { "" },
            self.text
        );
        for c in &self.cont {
            out.push('\n');
            out.push_str(c);
        }
        out
    }
}

impl Section {
    pub fn render(&self) -> String {
        let mut out = format!("### {} · {}", self.num, self.name);
        for item in &self.chops {
            out.push('\n');
            out.push_str(&item.render());
        }
        out
    }

    /// The leading integer, for ordering and for matching Detail headings.
    pub fn number(&self) -> Option<usize> {
        let digits: String = self.num.chars().take_while(|c| c.is_ascii_digit()).collect();
        digits.parse().ok()
    }
}

pub fn render(chop: &Block) -> String {
    let mut lines: Vec<String> = Vec::new();

    lines.push("---".into());
    for (k, v) in &chop.front {
        lines.push(format!("{k}: {v}"));
    }
    lines.push("---".into());
    lines.push(String::new());

    lines.extend(chop.preamble.iter().cloned());
    if chop.preamble.last().map_or(true, |l| !l.trim().is_empty()) {
        lines.push(String::new());
    }

    lines.push("## Index".into());
    lines.push(String::new());

    for extra in &chop.index_extra {
        lines.push(extra.clone());
    }
    if !chop.index_extra.is_empty() {
        lines.push(String::new());
    }

    for block in &chop.sections {
        lines.push(block.render());
        lines.push(String::new());
    }

    lines.push("---".into());
    lines.push(String::new());
    lines.push("## Detail".into());
    lines.push(String::new());
    lines.extend(chop.detail.iter().cloned());

    collapse_blank_runs(&lines.join("\n"))
}

/// Two blank lines is the most this format ever needs; anything more is an
/// artifact of assembly. Collapsing here is what makes rendering idempotent.
fn collapse_blank_runs(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 1);
    let mut newlines = 0usize;

    for c in text.chars() {
        if c == '\n' {
            newlines += 1;
            if newlines <= 2 {
                out.push(c);
            }
        } else {
            newlines = 0;
            out.push(c);
        }
    }

    format!("{}\n", out.trim_end_matches('\n'))
}

#[cfg(test)]
mod tests {
    use super::super::parse::parse;
    use super::*;

    const MINIMAL: &str = "---\ndate: 2026-03-09\nauthor: J. Okafor\n---\n\n# Block — 2026-03-09\n\n## Index\n\n### 1 · dispatch-board\n- [ ] ! Cap the leak — today #slipped\n- [x] Sent the email → evidence/mail.txt\n\n---\n\n## Detail\n\n### 1 · dispatch-board\n\nSomething worth acting on.\n";

    #[test]
    fn round_trip_is_byte_stable() {
        let once = render(&parse(MINIMAL, None));
        assert_eq!(once, MINIMAL);
        let twice = render(&parse(&once, None));
        assert_eq!(once, twice, "rendering is not idempotent");
    }

    #[test]
    fn rendering_reads_no_clock() {
        let chop = parse(MINIMAL, None);
        let a = render(&chop);
        std::thread::sleep(std::time::Duration::from_millis(1100));
        let b = render(&chop);
        assert_eq!(a, b, "render must not depend on the clock");
    }

    #[test]
    fn blank_runs_collapse_so_a_second_pass_is_a_no_op() {
        let messy = MINIMAL.replace("## Index\n", "## Index\n\n\n\n");
        let once = render(&parse(&messy, None));
        assert_eq!(once, render(&parse(&once, None)));
        assert!(!once.contains("\n\n\n"));
    }

    #[test]
    fn item_accessors_read_the_grammar() {
        let chop = parse(MINIMAL, None);
        let (_, urgent) = chop.chops().next().unwrap();
        assert!(urgent.urgent && !urgent.closed);
        assert!(urgent.has_tag("#slipped"));
        assert!(!urgent.has_evidence());

        let (_, done) = chop.chops().nth(1).unwrap();
        assert!(done.closed);
        assert!(done.has_evidence());
    }

    #[test]
    fn waits_are_read_off_the_item() {
        let chop = parse(
            "---\ndate: 2026-03-09\n---\n\n## Index\n\n### 1 · a\n- [ ] Ask the DBA — before cutover @dba #blocked\n",
            None,
        );
        let (_, item) = chop.chops().next().unwrap();
        assert_eq!(item.waits(), vec!["@dba"]);
        assert!(item.has_tag("#blocked"));
    }
}

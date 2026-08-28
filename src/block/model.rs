//! Pure data. No I/O, no clock, no colour.

use std::path::PathBuf;

/// One line of the Index.
///
/// `text` is everything after the checkbox and the optional `!`, first line
/// only; `cont` holds continuation lines verbatim, including their indent, so
/// a round trip returns them unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chop {
    pub closed: bool,
    pub urgent: bool,
    pub text: String,
    pub cont: Vec<String>,
    /// 1-based line in the source file; 0 when synthesized (by `roll`).
    pub line: usize,
}

/// A priority block: `### 2 · yard-kiosk` and the items under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    /// "1", "2", "1b" — kept as written; ordering uses the numeric prefix.
    pub num: String,
    pub name: String,
    pub chops: Vec<Chop>,
    pub line: usize,
}

/// One day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub path: Option<PathBuf>,
    /// Flat `key: value` pairs, in source order. Unknown keys are preserved:
    /// this crate is not the only thing that may write here.
    pub front: Vec<(String, String)>,
    /// Lines between the front matter and `## Index` — the protocol block and
    /// the title, in whatever order the file has them.
    pub preamble: Vec<String>,
    /// Non-item lines inside Index, such as the order-carried marker.
    pub index_extra: Vec<String>,
    pub sections: Vec<Section>,
    /// Raw lines after `## Detail`. Never interpreted, only counted.
    pub detail: Vec<String>,
}

/// How many open chops a block is meant to hold before it stops being a
/// day's work and starts being a backlog wearing a day's clothes.
///
/// A default rather than a rule: the number is a Warn, never an Error, and a
/// block may set its own with `budget:` in the front matter.
pub const DEFAULT_BUDGET: usize = 20;

impl Block {
    /// The anchor date. A block always has one, even when it spans a week:
    /// sorting, aging and rolling all key off it.
    pub fn date(&self) -> Option<&str> {
        self.front_get("date")
    }

    /// The last day a block covers, when it spans more than one.
    ///
    /// Spans are allowed because the period is the worker's call, not the
    /// format's — but nothing here encourages them. Everything sharp about a
    /// block (the slip tag, the aging column, the roll) is sharpened by a
    /// short period. A month cannot slip; it only sags.
    pub fn until(&self) -> Option<&str> {
        self.front_get("until")
    }

    /// Full identifier. Optional by design: Mode A's claim is that a person
    /// with nothing installed can keep a block in a bare editor, and nobody
    /// mints a UUID by hand. The tool adopts an id on the first write.
    pub fn id(&self) -> Option<&str> {
        self.front_get("id")
    }

    /// First eight characters of the id — what a person reads and types.
    /// Same split as a git hash or a FUR conversation: the long form is for
    /// the machine, the short form is for the eye.
    pub fn short_id(&self) -> Option<&str> {
        self.id().map(|s| if s.len() >= 8 { &s[..8] } else { s })
    }

    pub fn budget(&self) -> usize {
        self.front_get("budget")
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(DEFAULT_BUDGET)
    }

    /// Open chops, closed chops.
    ///
    /// The pair is what the balance rule reads. Adding is cheap for a model
    /// and carrying is automatic, so without something watching this ratio a
    /// block only ever grows.
    pub fn tally(&self) -> (usize, usize) {
        let closed = self.chops().filter(|(_, c)| c.closed).count();
        let open = self.chops().count() - closed;
        (open, closed)
    }

    /// The title line this block should carry, by convention.
    pub fn title(&self) -> String {
        let span = match (self.date(), self.until()) {
            (Some(d), Some(u)) => format!("{d} → {u}"),
            (Some(d), None) => d.to_string(),
            _ => "?".to_string(),
        };
        match self.short_id() {
            Some(id) => format!("# Block — {span} #{id}"),
            None => format!("# Block — {span}"),
        }
    }

    pub fn front_get(&self, key: &str) -> Option<&str> {
        self.front
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    pub fn front_set(&mut self, key: &str, value: &str) {
        if let Some(slot) = self.front.iter_mut().find(|(k, _)| k == key) {
            slot.1 = value.to_string();
        } else {
            self.front.push((key.to_string(), value.to_string()));
        }
    }

    /// Every item in the chop, with the block it belongs to, in document order.
    pub fn chops(&self) -> impl Iterator<Item = (&Section, &Chop)> {
        self.sections.iter().flat_map(|b| b.chops.iter().map(move |i| (b, i)))
    }
}

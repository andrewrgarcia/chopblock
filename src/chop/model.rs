//! Pure data. No I/O, no clock, no colour.

use std::path::PathBuf;

/// One line of the Index.
///
/// `text` is everything after the checkbox and the optional `!`, first line
/// only; `cont` holds continuation lines verbatim, including their indent, so
/// a round trip returns them unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub closed: bool,
    pub urgent: bool,
    pub text: String,
    pub cont: Vec<String>,
    /// 1-based line in the source file; 0 when synthesized (by `roll`).
    pub line: usize,
}

/// A priority block: `### 2 · yard-kiosk` and the items under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    /// "1", "2", "1b" — kept as written; ordering uses the numeric prefix.
    pub num: String,
    pub name: String,
    pub items: Vec<Item>,
    pub line: usize,
}

/// One day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chop {
    pub path: Option<PathBuf>,
    /// Flat `key: value` pairs, in source order. Unknown keys are preserved:
    /// this crate is not the only thing that may write here.
    pub front: Vec<(String, String)>,
    /// Lines between the front matter and `## Index` — the protocol block and
    /// the title, in whatever order the file has them.
    pub preamble: Vec<String>,
    /// Non-item lines inside Index, such as the order-carried marker.
    pub index_extra: Vec<String>,
    pub blocks: Vec<Block>,
    /// Raw lines after `## Detail`. Never interpreted, only counted.
    pub detail: Vec<String>,
}

impl Chop {
    pub fn date(&self) -> Option<&str> {
        self.front_get("date")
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
    pub fn items(&self) -> impl Iterator<Item = (&Block, &Item)> {
        self.blocks.iter().flat_map(|b| b.items.iter().map(move |i| (b, i)))
    }
}

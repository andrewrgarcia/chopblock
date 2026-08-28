//! Text → `Block`.
//!
//! The parser is deliberately forgiving about everything it does not own. It
//! reads the front matter, the Index, and the *shape* of the Detail section,
//! and it keeps every other line verbatim in the bucket it found it in. That
//! is what lets a person hand-edit a chop, or a model rewrite one, without the
//! tool quietly reformatting their work on the next read.

use std::path::PathBuf;

use super::model::{Block, Chop, Section};

/// `### 2 · yard-kiosk` — the separator may be `·`, `.`, `:` or `-`.
fn parse_section_heading(line: &str) -> Option<(String, String)> {
    let rest = line.strip_prefix("###")?;
    let rest = rest.strip_prefix(' ')?.trim_start();

    let mut num = String::new();
    let mut chars = rest.char_indices().peekable();
    while let Some(&(_, c)) = chars.peek() {
        if c.is_ascii_digit() {
            num.push(c);
            chars.next();
        } else {
            break;
        }
    }
    if num.is_empty() {
        return None;
    }
    // An optional letter suffix: `1b`, for a sub-block of one item.
    if let Some(&(_, c)) = chars.peek() {
        if c.is_ascii_lowercase() {
            num.push(c);
            chars.next();
        }
    }

    let idx = chars.peek().map(|&(i, _)| i).unwrap_or(rest.len());
    let after = rest[idx..].trim_start();
    let sep_len = ['·', '.', ':', '-']
        .iter()
        .find_map(|s| after.starts_with(*s).then(|| s.len_utf8()))?;

    let name = after[sep_len..].trim();
    if name.is_empty() {
        return None;
    }
    Some((num, name.to_string()))
}

/// `- [ ] ! text` → (closed, urgent, text).
fn parse_chop_line(line: &str) -> Option<(bool, bool, String)> {
    let rest = line.strip_prefix("- [")?;
    let (mark, rest) = rest.split_at(rest.char_indices().nth(1)?.0);
    let rest = rest.strip_prefix(']')?;

    let closed = match mark {
        " " => false,
        "x" | "X" => true,
        _ => return None,
    };

    let rest = rest.trim_start();
    let (urgent, rest) = match rest.strip_prefix('!') {
        Some(r) => (true, r.trim_start()),
        None => (false, rest),
    };

    Some((closed, urgent, rest.trim().to_string()))
}

/// Front matter is flat `key: value`. Anything else in the block is skipped
/// rather than rejected — a stray comment should not cost someone their day.
fn parse_front(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|line| {
            let (k, v) = line.split_once(':')?;
            Some((k.trim().to_string(), v.trim().to_string()))
        })
        .collect()
}

/// Split off the front matter, returning it and the byte offset of the body.
fn split_front(raw: &str) -> Option<(&str, usize, usize)> {
    let rest = raw.strip_prefix("---\n").or_else(|| raw.strip_prefix("---\r\n"))?;
    let start = raw.len() - rest.len();

    let mut offset = start;
    for line in rest.split_inclusive('\n') {
        if line.trim_end() == "---" {
            let body = offset + line.len();
            let lines_consumed = raw[..body].matches('\n').count();
            return Some((&raw[start..offset], body, lines_consumed));
        }
        offset += line.len();
    }
    None
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Zone {
    Preamble,
    Index,
    Detail,
}

pub fn parse(raw: &str, path: Option<PathBuf>) -> Block {
    let (front, body_at, line_offset) = match split_front(raw) {
        Some((f, at, n)) => (parse_front(f), at, n),
        None => (Vec::new(), 0, 0),
    };

    let mut preamble: Vec<String> = Vec::new();
    let mut index_extra: Vec<String> = Vec::new();
    let mut sections: Vec<Section> = Vec::new();
    let mut detail: Vec<String> = Vec::new();

    let mut zone = Zone::Preamble;
    let mut cur_section: Option<usize> = None;
    let mut cur_item: Option<(usize, usize)> = None;

    for (n, line) in raw[body_at..].lines().enumerate() {
        let lineno = n + 1 + line_offset;
        let line = line.trim_end_matches(['\r', '\n']);
        let trimmed = line.trim_end();

        match zone {
            Zone::Preamble => {
                if trimmed.starts_with("## Index") {
                    zone = Zone::Index;
                    continue;
                }
                preamble.push(trimmed.to_string());
            }

            Zone::Index => {
                if trimmed.starts_with("## Detail") {
                    zone = Zone::Detail;
                    continue;
                }

                if let Some((num, name)) = parse_section_heading(trimmed) {
                    sections.push(Section {
                        num,
                        name,
                        chops: Vec::new(),
                        line: lineno,
                    });
                    cur_section = Some(sections.len() - 1);
                    cur_item = None;
                    continue;
                }

                if let (Some(bi), Some((closed, urgent, text))) =
                    (cur_section, parse_chop_line(trimmed))
                {
                    sections[bi].chops.push(Chop {
                        closed,
                        urgent,
                        text,
                        cont: Vec::new(),
                        line: lineno,
                    });
                    cur_item = Some((bi, sections[bi].chops.len() - 1));
                    continue;
                }

                // A continuation line: indented, non-empty, under an item.
                if let Some((bi, ii)) = cur_item {
                    if trimmed.starts_with("  ") && !trimmed.trim().is_empty() {
                        sections[bi].chops[ii].cont.push(trimmed.to_string());
                        continue;
                    }
                }

                if !trimmed.trim().is_empty() && trimmed.trim() != "---" {
                    index_extra.push(trimmed.to_string());
                }
            }

            Zone::Detail => detail.push(trimmed.to_string()),
        }
    }

    trim_blank_edges(&mut preamble);
    trim_blank_edges(&mut detail);

    Block {
        path,
        front,
        preamble,
        index_extra,
        sections,
        detail,
    }
}

fn trim_blank_edges(lines: &mut Vec<String>) {
    while lines.first().map_or(false, |l| l.trim().is_empty()) {
        lines.remove(0);
    }
    while lines.last().map_or(false, |l| l.trim().is_empty()) {
        lines.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_headings_accept_every_separator() {
        for sep in ["·", ".", ":", "-"] {
            let got = parse_section_heading(&format!("### 2 {sep} yard-kiosk"));
            assert_eq!(got, Some(("2".into(), "yard-kiosk".into())), "sep {sep}");
        }
    }

    #[test]
    fn a_lettered_sub_block_keeps_its_letter() {
        assert_eq!(
            parse_section_heading("### 1b · Contador — the extra feature"),
            Some(("1b".into(), "Contador — the extra feature".into()))
        );
    }

    #[test]
    fn a_plain_heading_is_not_a_block() {
        assert_eq!(parse_section_heading("### Detail notes"), None);
        assert_eq!(parse_section_heading("## 1 · not-a-block"), None);
    }

    #[test]
    fn item_lines_carry_state_and_urgency() {
        assert_eq!(
            parse_chop_line("- [ ] ! Cap the leak — today"),
            Some((false, true, "Cap the leak — today".into()))
        );
        assert_eq!(
            parse_chop_line("- [x] Sent the email"),
            Some((true, false, "Sent the email".into()))
        );
        assert_eq!(parse_chop_line("- [?] nonsense"), None);
        assert_eq!(parse_chop_line("just prose"), None);
    }

    #[test]
    fn front_matter_keeps_unknown_keys_in_order() {
        let chop = parse(
            "---\ndate: 2026-03-09\nauthor: J. Okafor\nweather: rain\n---\n\n# Block — 2026-03-09\n\n## Index\n\n### 1 · a\n- [ ] x\n",
            None,
        );
        let keys: Vec<&str> = chop.front.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(keys, vec!["date", "author", "weather"]);
        assert_eq!(chop.date(), Some("2026-03-09"));
    }

    #[test]
    fn continuation_lines_belong_to_their_item() {
        let chop = parse(
            "---\ndate: 2026-03-09\n---\n\n## Index\n\n### 1 · a\n- [ ] head — one\n      wrapped here\n- [ ] second\n",
            None,
        );
        assert_eq!(chop.sections[0].chops.len(), 2);
        assert_eq!(chop.sections[0].chops[0].cont, vec!["      wrapped here"]);
        assert!(chop.sections[0].chops[1].cont.is_empty());
    }

    #[test]
    fn detail_is_kept_verbatim_including_code_fences() {
        let chop = parse(
            "---\ndate: 2026-03-09\n---\n\n## Index\n\n### 1 · a\n- [ ] x\n\n---\n\n## Detail\n\n### 1 · a\n\n```\nsome --code\n```\n",
            None,
        );
        assert!(chop.detail.contains(&"```".to_string()));
        assert!(chop.detail.contains(&"some --code".to_string()));
    }

    #[test]
    fn the_protocol_block_lands_in_the_preamble() {
        let chop = parse(
            "---\ndate: 2026-03-09\n---\n\n<!-- chopblock:protocol 0.1\nrules\n-->\n\n# Block — 2026-03-09\n\n## Index\n\n### 1 · a\n- [ ] x\n",
            None,
        );
        assert!(chop.preamble.iter().any(|l| l.starts_with("<!-- chopblock:protocol")));
        assert!(chop.preamble.iter().any(|l| l.starts_with("# Block")));
    }
}

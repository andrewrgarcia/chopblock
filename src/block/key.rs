//! Chop identity, and how a rename is spotted.
//!
//! The head — the text before the first em-dash — is what an item *is*; the
//! part after the dash is what happened to it today. That split is why a chop
//! can be rewritten wholesale by a model every day and still be tracked: the
//! head is expected to survive verbatim, and `verify` compares by it.
//!
//! Keys are file-scoped, not block-scoped. Moving an item to a different block
//! is ordinary reprioritization; under block scoping every move would look
//! like a drop plus an add, which is exactly the false alarm that would teach
//! someone to ignore the linter.

/// Normalize an item's full text down to its identity.
pub fn key(full: &str) -> String {
    let mut s = full.to_string();

    // Order matters: strip markers before splitting on the dash, because a
    // tag or an evidence pointer can itself contain one.
    s = strip_tokens(&s, '#');
    s = strip_tokens(&s, '@');
    s = strip_evidence(&s);
    s = strip_stamp(&s);
    s = s.replace("**", "").replace('`', "");
    s = strip_ci(&s, "(see detail)");
    let lower = s.trim_start().to_lowercase();
    if let Some(rest) = lower.strip_prefix("drop:") {
        s = s.trim_start()[s.trim_start().len() - rest.len()..].to_string();
    }

    s = head_of(&s);

    // Two kinds of punctuation, two treatments, and the difference matters
    // because a model retyping a head will normalize both.
    //
    // An apostrophe is an *elision*: "supplier's" and "suppliers" are the same
    // word, so it vanishes. Everything else is a *joiner*: "byte-diff" and
    // "byte diff" are the same phrase, so it becomes a space. Treating them
    // alike either fuses two words that were never one, or splits one word
    // that always was — and both show up as a dropped item plus a new one.
    let mut out = String::with_capacity(s.len());
    let mut space = true; // suppress a leading space
    for c in s.chars() {
        if c.is_alphanumeric() {
            for lc in c.to_lowercase() {
                out.push(lc);
            }
            space = false;
        } else if c == '\'' || c == '\u{2019}' {
            // elision: join the halves, leave `space` as it was
        } else if !space {
            out.push(' ');
            space = true;
        }
    }
    out.trim_end().to_string()
}

/// Everything before the first dash-with-spaces separator.
fn head_of(s: &str) -> String {
    const SEPS: [&str; 4] = [" — ", " – ", " -- ", " - "];
    let mut cut = s.len();
    for sep in SEPS {
        if let Some(i) = s.find(sep) {
            cut = cut.min(i);
        }
    }
    s[..cut].to_string()
}

/// Remove whitespace-delimited words starting with `lead` (`#tag`, `@who`).
fn strip_tokens(s: &str, lead: char) -> String {
    s.split_whitespace()
        .filter(|w| !w.starts_with(lead))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Remove `→ path` / `-> path` and everything after it on the line.
fn strip_evidence(s: &str) -> String {
    let mut cut = s.len();
    for marker in ["→", "->"] {
        if let Some(i) = s.find(marker) {
            cut = cut.min(i);
        }
    }
    s[..cut].trim_end().to_string()
}

/// Remove a `~HH:MM` closure stamp. Only the tool writes these, but a model
/// may echo one back, and identity must not depend on it either way.
fn strip_stamp(s: &str) -> String {
    s.split_whitespace()
        .filter(|w| !is_stamp(w))
        .collect::<Vec<_>>()
        .join(" ")
}

/// `~HH:MM`, exactly.
pub fn is_stamp(word: &str) -> bool {
    let Some(rest) = word.strip_prefix('~') else {
        return false;
    };
    let b = rest.as_bytes();
    b.len() == 5
        && b[0].is_ascii_digit()
        && b[1].is_ascii_digit()
        && b[2] == b':'
        && b[3].is_ascii_digit()
        && b[4].is_ascii_digit()
}

fn strip_ci(s: &str, needle: &str) -> String {
    let lower = s.to_lowercase();
    match lower.find(&needle.to_lowercase()) {
        Some(i) => format!("{}{}", &s[..i], &s[i + needle.len()..]),
        None => s.to_string(),
    }
}

/// Edit distance. Hand-rolled: two short strings, not worth a dependency.
pub fn levenshtein(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();

    if a.is_empty() {
        return b.len();
    }
    if b.is_empty() {
        return a.len();
    }

    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut cur = vec![0usize; b.len() + 1];

    for (i, ca) in a.iter().enumerate() {
        cur[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cost = if ca == cb { 0 } else { 1 };
            cur[j + 1] = (prev[j] + cost).min(prev[j + 1] + 1).min(cur[j] + 1);
        }
        std::mem::swap(&mut prev, &mut cur);
    }

    prev[b.len()]
}

/// 1.0 identical, 0.0 nothing in common. `take` calls a vanished key and a new
/// key at or above 0.80 a probable rename — loud enough to catch a model
/// rewording a head, quiet enough not to fire on two unrelated items.
pub fn similarity(a: &str, b: &str) -> f64 {
    let longest = a.chars().count().max(b.chars().count());
    if longest == 0 {
        return 1.0;
    }
    1.0 - (levenshtein(a, b) as f64 / longest as f64)
}

/// The threshold `take` uses to report a rename.
pub const RENAME_SIMILARITY: f64 = 0.80;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_head_is_what_survives_the_dash() {
        assert_eq!(
            key("Cost the spring menu — chef asked for it directly"),
            "cost the spring menu"
        );
        // Same item, a day later, with the outcome written in.
        assert_eq!(
            key("Cost the spring menu — first pass done on 14 of 19 dishes"),
            "cost the spring menu"
        );
    }

    /// A model that tidies punctuation out of a head must not make the record
    /// look like one item was dropped and another appeared. This is the reason
    /// punctuation normalizes to a space rather than to nothing.
    #[test]
    fn punctuation_never_splits_an_item_in_two() {
        assert_eq!(key("Byte-diff the output"), key("Byte diff the output"));
        assert_eq!(key("ETA-to-dock counter"), key("ETA to dock counter"));
        assert_eq!(key("Re-theme the examples"), key("Re theme the examples"));
        assert_eq!(key("the POS/till export"), key("the POS till export"));
    }

    /// But it must not fuse two words that were never one, or every item
    /// beginning with the same verb would collide.
    /// An apostrophe is an elision, not a joiner: a model that drops one must
    /// not thereby split the item in two.
    #[test]
    fn apostrophes_close_up_rather_than_splitting() {
        assert_eq!(key("the supplier's butter"), key("the suppliers butter"));
        assert_eq!(key("chef\u{2019}s card"), key("chefs card"));
    }

    #[test]
    fn normalizing_punctuation_does_not_fuse_neighbours() {
        assert_ne!(key("Cost the menu"), key("Costthe menu"));
        assert_eq!(key("a—b"), "a b");
    }

    #[test]
    fn markers_never_reach_the_key() {
        assert_eq!(
            key("**Decide the gate** — 11 of 38 pass #policy @ops → evidence/x.txt ~14:32 (see detail)"),
            "decide the gate"
        );
    }

    #[test]
    fn a_dropped_item_keeps_the_key_it_is_dropping() {
        assert_eq!(
            key("DROP: Instructions de bobina — superseded by the new screen"),
            "instructions de bobina"
        );
    }

    #[test]
    fn every_dash_flavour_cuts() {
        for sep in [" — ", " – ", " -- ", " - "] {
            assert_eq!(key(&format!("Uptime monitor{sep}on 5055")), "uptime monitor");
        }
    }

    #[test]
    fn a_head_with_no_dash_is_the_whole_item() {
        assert_eq!(
            key("Side-by-side the new supplier butter against ours"),
            "side by side the new supplier butter against ours"
        );
    }

    #[test]
    fn stamps_are_recognised_strictly() {
        assert!(is_stamp("~14:32"));
        assert!(!is_stamp("~4:32"));
        assert!(!is_stamp("14:32"));
        assert!(!is_stamp("~aa:bb"));
    }

    #[test]
    fn similarity_matches_the_documented_vectors() {
        let close = similarity("cap the routing api leak", "cap the routing api leak today");
        assert!(close >= RENAME_SIMILARITY, "got {close}");

        let far = similarity("cap the routing api leak", "cap the leak");
        assert!(far < RENAME_SIMILARITY, "got {far}");

        assert_eq!(similarity("same", "same"), 1.0);
    }

    #[test]
    fn levenshtein_is_symmetric_and_zero_on_equality() {
        assert_eq!(levenshtein("kitten", "sitting"), 3);
        assert_eq!(levenshtein("sitting", "kitten"), 3);
        assert_eq!(levenshtein("", "abc"), 3);
        assert_eq!(levenshtein("abc", "abc"), 0);
    }
}

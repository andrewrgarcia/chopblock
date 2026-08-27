//! Cost, as a colour.
//!
//! The scale is the one `ygg tree` uses for tokens, but the axis here is days
//! an item has been open — the temporal metric that actually matters in a work
//! record. An item is grey on the day it appears and red once it has outlived
//! a working week.

use colored::Color;

pub const GREY: Color = Color::TrueColor { r: 130, g: 130, b: 130 };
pub const GREEN: Color = Color::TrueColor { r: 120, g: 220, b: 120 };
pub const AMBER: Color = Color::TrueColor { r: 255, g: 200, b: 50 };
pub const RED: Color = Color::TrueColor { r: 255, g: 95, b: 95 };
pub const DIM: Color = Color::TrueColor { r: 90, g: 90, b: 90 };

/// Days open → colour.
pub fn age_color(days: i64) -> Color {
    if days >= 7 {
        RED
    } else if days >= 3 {
        AMBER
    } else if days >= 1 {
        GREEN
    } else {
        GREY
    }
}

/// Token estimate → colour, for pack sizes.
pub fn token_color(tokens: usize) -> Color {
    if tokens >= 4_000 {
        RED
    } else if tokens >= 1_000 {
        AMBER
    } else if tokens >= 200 {
        GREEN
    } else {
        GREY
    }
}

/// 1234 → "1.2k". Same humanizer as ygg.
pub fn human_tokens(n: usize) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}k", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fresh_item_is_grey_and_a_stale_one_is_red() {
        assert_eq!(age_color(0), GREY);
        assert_eq!(age_color(1), GREEN);
        assert_eq!(age_color(3), AMBER);
        assert_eq!(age_color(7), RED);
        assert_eq!(age_color(90), RED);
    }

    #[test]
    fn tokens_humanize_at_the_thousand() {
        assert_eq!(human_tokens(999), "999");
        assert_eq!(human_tokens(1_000), "1.0k");
        assert_eq!(human_tokens(22_100), "22.1k");
        assert_eq!(human_tokens(1_500_000), "1.5M");
    }
}

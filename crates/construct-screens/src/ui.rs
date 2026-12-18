//! Small pieces every screen measures text with.
//!
//! The terminal counts cells, not chars, and a Cyrillic name and an emoji do not agree with
//! `str::len()` about how much room they take. Everything here measures in cells so a bubble,
//! a preview and a footer hint line up in the same column.

use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// How many terminal cells `s` occupies.
pub fn width(s: &str) -> usize {
    UnicodeWidthStr::width(s)
}

/// `s`, cut to at most `max` cells, with an ellipsis when something was dropped. Never wider
/// than `max`.
pub fn truncate(s: &str, max: usize) -> String {
    if max == 0 {
        return String::new();
    }
    if width(s) <= max {
        return s.to_string();
    }
    let mut out = String::new();
    let mut used = 0;
    for ch in s.chars() {
        let w = ch.width().unwrap_or(0);
        if used + w > max.saturating_sub(1) {
            break;
        }
        out.push(ch);
        used += w;
    }
    out.push('…');
    out
}

/// Greedy word wrap at `cells`, keeping explicit newlines. A word longer than the line is
/// broken rather than allowed to overflow.
pub fn wrap(text: &str, cells: usize) -> Vec<String> {
    let cells = cells.max(1);
    let mut out = Vec::new();
    for paragraph in text.split('\n') {
        if paragraph.is_empty() {
            out.push(String::new());
            continue;
        }
        let mut line = String::new();
        let mut line_w = 0usize;
        for word in paragraph.split(' ') {
            let word_w = width(word);
            let space = usize::from(line_w > 0);
            if line_w + space + word_w <= cells {
                if space == 1 {
                    line.push(' ');
                    line_w += 1;
                }
                line.push_str(word);
                line_w += word_w;
                continue;
            }
            if line_w > 0 {
                out.push(std::mem::take(&mut line));
            }
            if word_w <= cells {
                line.push_str(word);
                line_w = word_w;
                continue;
            }
            // A single word wider than the line: break it by cells. A glyph wider than the
            // whole line cannot fit at all (a 2-cell CJK glyph in a 1-cell pane); drop it
            // rather than hand back a line that overflows.
            let mut chunk = String::new();
            let mut chunk_w = 0;
            for ch in word.chars() {
                let w = ch.width().unwrap_or(0);
                if w > cells {
                    continue;
                }
                if chunk_w + w > cells {
                    out.push(std::mem::take(&mut chunk));
                    chunk_w = 0;
                }
                chunk.push(ch);
                chunk_w += w;
            }
            line = chunk;
            line_w = chunk_w;
        }
        out.push(line);
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

/// The first letter of a name, upper-cased — what an avatar shows when there is no picture.
pub fn initial(name: &str) -> char {
    name.chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().next().unwrap_or(c))
        .unwrap_or('?')
}

// ── Time ──────────────────────────────────────────────────────────────────────
//
// The transcript's clock is UTC, as it was before this module existed: the history and the
// live path both stamp messages from `SystemTime`, and there is no local-offset source here
// that does not add a dependency. A person east of Greenwich sees their own messages an hour
// or two early — a real defect, and a separate one from layout.

pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// `14:32`.
pub fn clock(ms: i64) -> String {
    let secs = ms.div_euclid(1000);
    format!(
        "{:02}:{:02}",
        secs.div_euclid(3600).rem_euclid(24),
        secs.div_euclid(60).rem_euclid(60)
    )
}

/// Which day a timestamp falls on, counting from the epoch.
fn day_index(ms: i64) -> i64 {
    ms.div_euclid(86_400_000)
}

/// "Today", "Yesterday", or "12 Dec" — the separator above a run of messages.
pub fn day_label(ms: i64, now_ms: i64) -> String {
    match day_index(now_ms) - day_index(ms) {
        0 => "Today".to_string(),
        1 => "Yesterday".to_string(),
        _ => {
            let (year, month, day) = civil_from_days(day_index(ms));
            const MONTHS: [&str; 12] = [
                "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
            ];
            let label = format!("{} {}", day, MONTHS[(month - 1) as usize]);
            // A different year is worth the four columns.
            if year == civil_from_days(day_index(now_ms)).0 {
                label
            } else {
                format!("{label} {year}")
            }
        }
    }
}

/// Days since 1970-01-01 → (year, month, day). Howard Hinnant's `civil_from_days`.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A bubble is drawn by cells, so a name that is wider than its column must be cut by
    /// cells — not by chars, which would leave a Cyrillic or CJK row wider than the box.
    #[test]
    fn truncation_measures_cells_not_chars() {
        // Three wide glyphs are six cells; asking for five must give two glyphs and a dot.
        assert_eq!(width(&truncate("日本語", 5)), 5);
        assert_eq!(truncate("日本語", 5), "日本…");
        assert_eq!(truncate("abcdef", 3), "ab…");
        // Nothing to cut: no ellipsis.
        assert_eq!(truncate("abc", 3), "abc");
        // Zero cells is a real request (a pane can be narrower than its contents).
        assert_eq!(truncate("abc", 0), "");
    }

    /// Wrapping must never hand a line back that is wider than the width it was given: that
    /// is the line that pushes a bubble past its own border.
    #[test]
    fn wrapping_never_exceeds_the_width() {
        for width_limit in 1..12usize {
            for text in [
                "hello there friend",
                "日本語 日本語",
                "supercalifragilistic",
                "a  b   c",
                "line\nbreak\n\nend",
            ] {
                for line in wrap(text, width_limit) {
                    assert!(
                        super::width(&line) <= width_limit,
                        "{line:?} is wider than {width_limit} cells"
                    );
                }
            }
        }
    }

    /// Explicit newlines survive, and an empty paragraph is a line rather than a lost one.
    #[test]
    fn wrapping_keeps_paragraphs() {
        assert_eq!(wrap("a\n\nb", 10), vec!["a", "", "b"]);
        assert_eq!(wrap("", 10), vec![""]);
    }

    #[test]
    fn days_are_labelled_relative_to_now() {
        let now = 1_700_000_000_000; // 2023-11-14 22:13 UTC
        assert_eq!(day_label(now, now), "Today");
        assert_eq!(day_label(now - 86_400_000, now), "Yesterday");
        assert_eq!(day_label(now - 7 * 86_400_000, now), "7 Nov");
        assert_eq!(clock(now), "22:13");
    }

    #[test]
    fn initials_skip_punctuation() {
        assert_eq!(initial("_anna"), 'A');
        assert_eq!(initial(""), '?');
    }
}

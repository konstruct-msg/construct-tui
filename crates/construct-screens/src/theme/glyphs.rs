//! Glyphs and motion. No screen writes a `▌` of its own: what a mark means is named here once,
//! so a finish that must carry state by shape (Mono) can swap the mark without touching a
//! screen.
//!
//! Every glyph here is one cell wide in a monospace font. Emoji are not: they take two cells
//! and break the column a bubble or a badge is measured against.

use ratatui::widgets::BorderType;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Glyphs {
    pub panel_border: BorderType,
    pub bubble_border: BorderType,
    pub dialog_border: BorderType,

    /// Horizontal rule: dividers, date separators, empty list fill.
    pub rule: &'static str,
    /// Left bar: a selection marker, a quote, a block.
    pub bar: &'static str,
    /// Text caret at the end of an input.
    pub caret: &'static str,
    /// "goes to" mark before a name or a crumb.
    pub chevron: &'static str,
    pub ellipsis: &'static str,
    /// The mark before a selected list row.
    pub selection: &'static str,

    pub dot_on: &'static str,
    pub dot_off: &'static str,

    /// Message delivery: queued, acknowledged, acknowledged by the other device.
    pub pending: &'static str,
    pub sent: &'static str,
    pub delivered: &'static str,

    /// State marks. In Mono these are the only difference between nominal and failing.
    pub check: &'static str,
    pub cross: &'static str,
    pub warn: &'static str,
    pub info: &'static str,
    pub bullet: &'static str,

    pub arrow_up: &'static str,
    pub arrow_down: &'static str,
    /// A connection retrying after a drop.
    pub retry: &'static str,
    /// An active call.
    pub call: &'static str,

    /// The frame used by every spinner (braille, one cell each).
    pub spinner: &'static [&'static str],

    /// Scrollbar track and thumb.
    pub scroll_track: &'static str,
    pub scroll_thumb: &'static str,

    /// The four cells a QR code is drawn with (half-block pixel pairs).
    pub pixel_full: char,
    pub pixel_upper: char,
    pub pixel_lower: char,
    /// Masking character for a passphrase field.
    pub mask: &'static str,
}

impl Glyphs {
    pub const DEFAULT: Self = Self {
        panel_border: BorderType::Plain,
        bubble_border: BorderType::Plain,
        dialog_border: BorderType::Plain,
        rule: "─",
        bar: "▌",
        caret: "▏",
        chevron: "›",
        ellipsis: "…",
        selection: "▸",
        dot_on: "●",
        dot_off: "○",
        pending: "◌",
        sent: "✓",
        delivered: "✓✓",
        check: "✓",
        cross: "✗",
        warn: "!",
        info: "i",
        bullet: "·",
        arrow_up: "↑",
        arrow_down: "↓",
        retry: "↺",
        call: "☎",
        spinner: &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"],
        scroll_track: "│",
        scroll_thumb: "█",
        pixel_full: '█',
        pixel_upper: '▀',
        pixel_lower: '▄',
        mask: "•",
    };

    /// The spinner frame for a tick counter.
    pub fn spinner_frame(&self, tick: usize) -> &'static str {
        self.spinner[tick % self.spinner.len()]
    }
}

/// One clock for the whole interface, as EVA-UI's 500 ms beat: nothing animates faster than it
/// can be read. `tick_ms` is the spinner's frame; `beat_ms` is a pulse or blink period.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Motion {
    pub tick_ms: u64,
    pub beat_ms: u64,
}

impl Motion {
    pub const DEFAULT: Self = Self {
        tick_ms: 80,
        beat_ms: 500,
    };
}

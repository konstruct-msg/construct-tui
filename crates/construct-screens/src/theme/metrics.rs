//! Geometry tokens, in terminal cells. A screen that writes a bare `3` where a height belongs
//! is the one that breaks when the density token changes; it reads `t.metrics.…` instead.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Metrics {
    // ── Spacing scale ─────────────────────────────────────────────────────────
    pub gap_xs: u16,
    pub gap_sm: u16,
    pub gap_md: u16,
    pub gap_lg: u16,

    // ── Chrome ────────────────────────────────────────────────────────────────
    pub header_height: u16,
    pub rule_height: u16,
    pub footer_height: u16,
    /// Horizontal padding inside a panel, between the border and its content.
    pub panel_pad_x: u16,

    // ── Lists ─────────────────────────────────────────────────────────────────
    /// One row per person: a chat with an avatar and a preview.
    pub chat_row_height: u16,
    /// One row per entry: settings, search results.
    pub list_row_height: u16,
    pub avatar_cells: u16,
    /// Width of the chat list pane on a wide terminal, clamped to min..=max.
    pub list_pane_min: u16,
    pub list_pane_max: u16,
    pub list_pane_percent: u16,

    // ── Composer ──────────────────────────────────────────────────────────────
    pub composer_min_lines: u16,
    pub composer_max_lines: u16,

    // ── Bubbles ───────────────────────────────────────────────────────────────
    /// Incoming and outgoing share one budget: this share of the conversation pane.
    pub bubble_max_percent: u16,
    pub bubble_min_cells: u16,
    pub bubble_pad_x: u16,

    /// Width of the label column in a "label  value" list (settings).
    pub label_column: u16,
    /// Longest rule drawn across a list.
    pub rule_width_max: u16,

    // ── Forms and overlays ────────────────────────────────────────────────────
    pub form_width: u16,
    pub form_width_wide: u16,
    /// A single-line input: top border, one text row, bottom border.
    pub field_height: u16,
    pub dialog_max_width: u16,
    pub dialog_height: u16,
    pub dialog_pad_x: u16,

    // ── Side panes ────────────────────────────────────────────────────────────
    /// Width of the secondary column (the device QR in settings).
    pub side_pane_width: u16,
    /// Minimum width left for the main column beside a side pane.
    pub side_pane_min_main: u16,

    // ── Breakpoints (terminal columns) ────────────────────────────────────────
    /// Below this the list and the conversation take turns instead of sharing the screen.
    pub breakpoint_two_pane: u16,
    /// Above this a second column fits beside a form: a QR, a preview.
    pub breakpoint_side: u16,
    /// Above this the onboarding logo uses the full-width banner.
    pub breakpoint_banner: u16,

    // ── QR ────────────────────────────────────────────────────────────────────
    pub qr_quiet: u16,
}

impl Metrics {
    pub const DEFAULT: Self = Self {
        gap_xs: 0,
        gap_sm: 1,
        gap_md: 2,
        gap_lg: 3,

        header_height: 1,
        rule_height: 1,
        footer_height: 1,
        panel_pad_x: 1,

        chat_row_height: 2,
        list_row_height: 1,
        avatar_cells: 2,
        list_pane_min: 26,
        list_pane_max: 44,
        list_pane_percent: 32,

        composer_min_lines: 1,
        composer_max_lines: 4,

        bubble_max_percent: 72,
        bubble_min_cells: 14,
        bubble_pad_x: 1,

        label_column: 16,
        rule_width_max: 48,

        form_width: 42,
        form_width_wide: 50,
        field_height: 3,
        dialog_max_width: 54,
        dialog_height: 5,
        dialog_pad_x: 2,

        side_pane_width: 36,
        side_pane_min_main: 50,

        breakpoint_two_pane: 96,
        breakpoint_side: 100,
        breakpoint_banner: 80,

        qr_quiet: 2,
    };
}

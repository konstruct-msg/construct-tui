//! A centered overlay dialog.

use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Rect},
    style::Style,
    text::Line,
    widgets::{Clear, Paragraph, Widget},
};

use crate::theme::{ThemeMode, Tone};

pub struct Dialog<'a> {
    pub title: &'a str,
    pub lines: Vec<Line<'a>>,
    /// Maximum width; clamped to the terminal.
    pub width: u16,
    /// Optional semantic tone for the border and title.
    pub tone: Option<Tone>,
    pub theme: ThemeMode,
}

impl Widget for Dialog<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        let t = self.theme.tokens();
        let m = t.metrics;
        let width = self.width.min(area.width).max(1);
        let height = (self.lines.len() as u16 + 2).min(area.height).max(1);
        let rect = Rect {
            x: area.x + area.width.saturating_sub(width) / 2,
            y: area.y + area.height.saturating_sub(height) / 2,
            width,
            height,
        };

        Clear.render(rect, buf);
        let mut block = t.dialog(format!(" {} ", self.title));
        if let Some(tone) = self.tone {
            let color = t.tone_color(tone);
            block = block
                .border_style(Style::default().fg(color).bg(t.colors.surface_raised))
                .title_style(t.tone(tone));
        }
        let inner = block.inner(rect);
        block.render(rect, buf);

        let pad = m.dialog_pad_x.min(inner.width / 2);
        let content = Rect {
            x: inner.x + pad,
            width: inner.width.saturating_sub(pad * 2),
            ..inner
        };
        Paragraph::new(self.lines)
            .style(t.overlay())
            .alignment(Alignment::Left)
            .render(content, buf);
    }
}

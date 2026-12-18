//! A dated rule between runs of messages.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::{Paragraph, Widget},
};

use crate::{theme::ThemeMode, ui};

pub struct DayDivider<'a> {
    pub label: &'a str,
    pub theme: ThemeMode,
}

impl Widget for DayDivider<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        let t = self.theme.tokens();
        let g = t.glyphs;
        let bg = Style::default().bg(t.colors.bg);

        let label = format!(" {} ", self.label);
        let label_w = ui::width(&label) as u16;
        if label_w >= area.width {
            let cut = ui::truncate(&label, area.width as usize);
            buf.set_stringn(area.x, area.y, cut, area.width as usize, t.label());
            return;
        }
        let side = (area.width - label_w) / 2;
        let right = area.width - label_w - side;
        let line = Line::from(vec![
            Span::styled(g.rule.repeat(side as usize), t.faint().patch(bg)),
            Span::styled(label, t.label().patch(bg)),
            Span::styled(g.rule.repeat(right as usize), t.faint().patch(bg)),
        ]);
        Paragraph::new(line).style(bg).render(area, buf);
    }
}

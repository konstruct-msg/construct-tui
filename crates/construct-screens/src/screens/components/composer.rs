//! The message composer box.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    text::{Line, Span},
    widgets::{Paragraph, Widget},
};

use crate::{theme::ThemeMode, ui};

pub struct Composer<'a> {
    pub title: &'a str,
    pub text: &'a str,
    pub placeholder: &'a str,
    pub focused: bool,
    pub theme: ThemeMode,
}

impl Widget for Composer<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        let t = self.theme.tokens();
        let g = t.glyphs;
        let m = t.metrics;
        let block = t.panel(format!(" {} ", self.title), self.focused);
        let inner = block.inner(area);
        block.render(area, buf);

        let prompt = Span::styled(format!("{} ", g.chevron), t.emphasis());
        let line = if self.text.is_empty() && !self.focused {
            Line::from(vec![
                prompt,
                Span::styled(self.placeholder.to_string(), t.placeholder()),
            ])
        } else {
            Line::from(vec![
                prompt,
                Span::styled(self.text.to_string(), t.text()),
                Span::styled(g.caret, t.cursor()),
            ])
        };

        let pad = m.panel_pad_x.min(inner.width);
        let inner = Rect {
            x: inner.x + pad,
            width: inner.width.saturating_sub(pad * 2),
            ..inner
        };
        let line_width = line
            .spans
            .iter()
            .map(|span| ui::width(&span.content))
            .sum::<usize>();
        let scroll = line_width
            .saturating_sub(inner.width as usize)
            .min(u16::MAX as usize) as u16;
        Paragraph::new(line)
            .style(t.surface())
            .scroll((0, scroll))
            .render(inner, buf);
    }
}

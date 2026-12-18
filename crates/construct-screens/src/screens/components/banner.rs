//! A single-line notice: a tone border, a tone glyph and the words.
//!
//! The glyph matters in Mono, where all tones paint the same: `!` is not `✗`.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Widget},
};

use crate::{
    theme::{ThemeMode, Tone},
    ui,
};

pub struct Banner<'a> {
    pub tone: Tone,
    pub text: &'a str,
    pub theme: ThemeMode,
}

impl Widget for Banner<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        let t = self.theme.tokens();
        let g = t.glyphs;
        let m = t.metrics;
        let style = t.banner(self.tone);
        let bg = Style::default().bg(style.bg);

        // A banner too short for a frame still says what happened.
        if area.height < 3 {
            let text = format!("{} {}", t.tone_glyph(self.tone), self.text);
            let text = ui::truncate(&text, area.width as usize);
            buf.set_stringn(area.x, area.y, text, area.width as usize, t.tone(self.tone));
            return;
        }

        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(g.panel_border)
            .border_style(Style::default().fg(style.border).bg(style.bg))
            .style(bg);
        let inner = block.inner(area);
        block.render(area, buf);

        let pad = m.panel_pad_x.min(inner.width);
        let content = Rect {
            x: inner.x + pad,
            width: inner.width.saturating_sub(pad * 2),
            height: 1,
            ..inner
        };
        let mark = format!("{} ", t.tone_glyph(self.tone));
        let mark_w = ui::width(&mark) as u16;
        let text_room = content.width.saturating_sub(mark_w) as usize;
        let text = ui::truncate(self.text, text_room);
        let line = Line::from(vec![
            Span::styled(mark, t.tone(self.tone).patch(bg)),
            Span::styled(
                text,
                Style::default()
                    .fg(style.fg)
                    .bg(style.bg)
                    .add_modifier(Modifier::BOLD),
            ),
        ]);
        Paragraph::new(line).style(bg).render(content, buf);
    }
}

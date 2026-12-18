//! The two rows every authenticated screen shares: the bar that says where you are and the
//! bar that says what you can press.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::Widget,
};

use crate::{
    screens::connection_status::ConnectionState,
    theme::{ChipKind, ThemeMode},
    ui,
};

/// Top bar: the mark, where you are, and whether the stream is up.
pub struct HeaderBar<'a> {
    pub title: &'a str,
    pub connection: &'a ConnectionState,
    pub unread: usize,
    pub pq_active: bool,
    pub theme: ThemeMode,
}

impl Widget for HeaderBar<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        let t = self.theme.tokens();
        let g = t.glyphs;
        let bar = Style::default().bg(t.colors.surface);
        buf.set_style(area, bar);

        let mark = format!(" {}{} ", g.bar, g.bar);
        let sep = format!(" {} ", g.chevron);
        let left = Line::from(vec![
            Span::styled(mark, t.emphasis().patch(bar)),
            Span::styled("KONSTRUCT", t.title().patch(bar)),
            Span::styled(sep, t.faint().patch(bar)),
            Span::styled(self.title.to_string(), t.muted().patch(bar)),
        ]);

        let mut right_spans = vec![Span::styled(
            self.connection.label(&g),
            t.tone_plain(self.connection.tone()).patch(bar),
        )];
        if self.unread > 0 {
            right_spans.push(Span::styled(" ", bar));
            right_spans.push(Span::styled(
                format!(" {} unread ", self.unread),
                t.chip(ChipKind::Warn),
            ));
        }
        if self.pq_active {
            right_spans.push(Span::styled(" ", bar));
            right_spans.push(Span::styled(" PQ ", t.chip(ChipKind::Quiet)));
        }
        let right = Line::from(right_spans);
        let right_w: u16 = right
            .spans
            .iter()
            .map(|span| ui::width(&span.content))
            .sum::<usize>()
            .min(u16::MAX as usize) as u16;

        let gap = 2u16;
        let show_right = right_w.saturating_add(gap) < area.width;
        let left_w = if show_right {
            area.width.saturating_sub(right_w.saturating_add(gap))
        } else {
            area.width
        };
        buf.set_line(area.x, area.y, &left, left_w);
        if show_right {
            buf.set_line(area.right() - right_w, area.y, &right, right_w);
        }
    }
}

/// One row of keys and what they do.
pub type Hint<'a> = (&'a str, &'a str);

/// Bottom bar: what just happened on the left, what can be pressed on the right.
pub struct FooterBar<'a> {
    pub status: &'a str,
    pub hints: &'a [Hint<'a>],
    pub theme: ThemeMode,
}

impl Widget for FooterBar<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        let t = self.theme.tokens();
        let bar = Style::default().bg(t.colors.bg);
        buf.set_style(area, bar);

        // Lay the hints out from the right edge backwards, so the keys closest to the edge
        // survive a narrow terminal instead of being the first to go.
        let mut hint_spans: Vec<Span> = Vec::new();
        let mut used = 0usize;
        for (key, label) in self.hints.iter().rev() {
            let key_w = ui::width(key) + 2;
            let label_w = ui::width(label) + 1;
            if used + key_w + label_w + 1 > area.width as usize {
                break;
            }
            used += key_w + label_w + 1;
            hint_spans.push(Span::styled(format!(" {label} "), t.keycap_label()));
            hint_spans.push(Span::styled(format!(" {key} "), t.keycap()));
        }
        hint_spans.reverse();

        let status_room = (area.width as usize).saturating_sub(used + 2);
        if status_room > 3 {
            let status = ui::truncate(self.status, status_room);
            buf.set_stringn(area.x + 1, area.y, status, status_room, t.faint());
        }

        if used > 0 {
            let line = Line::from(hint_spans);
            let x = area.right().saturating_sub(used as u16);
            buf.set_line(x, area.y, &line, used as u16);
        }
    }
}

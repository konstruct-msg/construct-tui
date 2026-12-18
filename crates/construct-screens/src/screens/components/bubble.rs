//! A message bubble: a bordered box sized to its text, with delivery metadata inside.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    widgets::{Block, Borders, Widget},
};

use crate::{
    theme::{Glyphs, ThemeMode},
    ui,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    Pending,
    Sent,
    Delivered,
}

impl Delivery {
    /// The mark that lets Mono and colour-blind readers tell the three states apart.
    pub fn glyph(self, g: &Glyphs) -> &'static str {
        match self {
            Self::Pending => g.pending,
            Self::Sent => g.sent,
            Self::Delivered => g.delivered,
        }
    }
}

pub struct Bubble<'a> {
    pub text: &'a str,
    /// Unix milliseconds; the bubble formats its own clock from the transcript's clock.
    pub timestamp_ms: i64,
    pub outgoing: bool,
    /// Only meaningful on outgoing messages; incoming bubbles show just the time.
    pub delivery: Option<Delivery>,
    pub theme: ThemeMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BubbleSize {
    pub width: u16,
    pub height: usize,
}

struct BubbleContent {
    lines: Vec<String>,
    meta: String,
    width: u16,
    height: usize,
}

impl Bubble<'_> {
    fn content(&self, max_width: u16) -> BubbleContent {
        let t = self.theme.tokens();
        let g = t.glyphs;
        let m = t.metrics;
        let max_width = max_width.max(1);
        let frame = 2u16.saturating_add(m.bubble_pad_x.saturating_mul(2));
        let content_max = max_width.saturating_sub(frame).max(1) as usize;

        let first_pass = ui::wrap(self.text, content_max);
        let text_w = first_pass
            .iter()
            .map(|line| ui::width(line))
            .max()
            .unwrap_or(0) as u16;

        let mut meta = ui::clock(self.timestamp_ms);
        if self.outgoing
            && let Some(delivery) = self.delivery
        {
            meta.push(' ');
            meta.push_str(delivery.glyph(&g));
        }
        let meta_w = ui::width(&meta) as u16;

        let min_inner = m.bubble_min_cells.saturating_sub(frame).max(1);
        let inner_w = text_w.max(meta_w).max(min_inner).min(content_max as u16);
        let lines = if inner_w as usize == content_max {
            first_pass
        } else {
            ui::wrap(self.text, inner_w as usize)
        };
        let width = (inner_w + frame).min(max_width);
        let height = lines.len().saturating_add(3); // borders + meta row
        BubbleContent {
            lines,
            meta,
            width,
            height,
        }
    }

    /// The box the bubble needs, so the transcript can stack bubbles without guessing.
    pub fn measure(&self, max_width: u16) -> BubbleSize {
        let content = self.content(max_width);
        BubbleSize {
            width: content.width,
            height: content.height,
        }
    }

    /// Draw only the rows of this bubble that intersect the transcript viewport.
    pub fn render_window(&self, area: Rect, buf: &mut Buffer, offset: usize) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        let t = self.theme.tokens();
        let m = t.metrics;
        let bs = t.bubble(self.outgoing);
        let content = self.content(area.width);
        let bg = Style::default().bg(bs.bg);

        let mut borders = Borders::LEFT | Borders::RIGHT;
        if offset == 0 {
            borders |= Borders::TOP;
        }
        if offset.saturating_add(area.height as usize) >= content.height {
            borders |= Borders::BOTTOM;
        }
        let block = Block::default()
            .borders(borders)
            .border_type(t.glyphs.bubble_border)
            .border_style(Style::default().fg(bs.border).bg(bs.bg))
            .style(bg);
        let inner = block.inner(area);
        block.render(area, buf);
        if inner.width == 0 || inner.height == 0 {
            return;
        }
        buf.set_style(inner, bg);

        let pad = m.bubble_pad_x.min(inner.width);
        let text_x = inner.x + pad;
        let text_w = inner.width.saturating_sub(pad.saturating_mul(2));
        for row in 0..inner.height as usize {
            let virtual_row = offset + usize::from(borders.contains(Borders::TOP)) + row;
            if let Some(line) = virtual_row
                .checked_sub(1)
                .and_then(|i| content.lines.get(i))
            {
                buf.set_stringn(text_x, inner.y + row as u16, line, text_w as usize, bs.text);
            }
        }

        let meta_row = content.lines.len() + 1;
        let first_inner_row = offset + usize::from(borders.contains(Borders::TOP));
        if let Some(row) = meta_row.checked_sub(first_inner_row)
            && row < inner.height as usize
        {
            let meta = ui::truncate(&content.meta, text_w as usize);
            let meta_w = ui::width(&meta) as u16;
            let meta_x = inner.right().saturating_sub(pad + meta_w);
            buf.set_stringn(meta_x, inner.y + row as u16, meta, meta_w as usize, bs.meta);
        }
    }
}

impl Widget for Bubble<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        self.render_window(area, buf, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::ThemeMode;

    #[test]
    fn bubble_never_exceeds_its_budget() {
        let theme = ThemeMode::Phosphor;
        for max_width in 4..60u16 {
            for text in [
                "hi",
                "a fairly long message that must wrap over several rows",
            ] {
                let bubble = Bubble {
                    text,
                    timestamp_ms: 1_700_000_000_000,
                    outgoing: true,
                    delivery: Some(Delivery::Delivered),
                    theme,
                };
                let size = bubble.measure(max_width);
                assert!(size.width <= max_width, "{size:?} wider than {max_width}");
                assert!(size.height >= 4);
            }
        }
    }

    #[test]
    fn longer_text_is_taller_and_delivery_glyphs_differ() {
        let theme = ThemeMode::Phosphor;
        let short = Bubble {
            text: "hi",
            timestamp_ms: 0,
            outgoing: true,
            delivery: Some(Delivery::Pending),
            theme,
        };
        let long = Bubble {
            text: "one two three four five six seven eight nine ten",
            timestamp_ms: 0,
            outgoing: true,
            delivery: Some(Delivery::Delivered),
            theme,
        };
        assert!(long.measure(24).height > short.measure(24).height);
        let g = theme.tokens().glyphs;
        assert_ne!(Delivery::Pending.glyph(&g), Delivery::Sent.glyph(&g));
        assert_ne!(Delivery::Sent.glyph(&g), Delivery::Delivered.glyph(&g));
    }

    #[test]
    fn a_bubble_can_render_rows_beyond_u16_height() {
        let text = format!("{}last-line", "a\n".repeat(65_540));
        let bubble = Bubble {
            text: &text,
            timestamp_ms: 0,
            outgoing: false,
            delivery: None,
            theme: ThemeMode::Mono,
        };
        let size = bubble.measure(30);
        assert!(size.height > u16::MAX as usize);
        let area = Rect::new(0, 0, size.width, 8);
        let mut buf = Buffer::empty(area);
        bubble.render_window(area, &mut buf, size.height - area.height as usize);
        let shown = buf
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(shown.contains("last-line"));
    }

    #[test]
    fn clipped_rows_match_the_same_rows_of_the_full_bubble() {
        let bubble = Bubble {
            text: "first\nsecond\nthird\nfourth\nfifth\nsixth",
            timestamp_ms: 0,
            outgoing: true,
            delivery: Some(Delivery::Delivered),
            theme: ThemeMode::Phosphor,
        };
        let size = bubble.measure(30);
        let full_area = Rect::new(0, 0, size.width, size.height as u16);
        let mut full = Buffer::empty(full_area);
        bubble.render_window(full_area, &mut full, 0);
        for offset in [0, 2, size.height - 4] {
            let area = Rect::new(0, 0, size.width, 4);
            let mut clipped = Buffer::empty(area);
            bubble.render_window(area, &mut clipped, offset);
            for y in 0..area.height {
                for x in 0..area.width {
                    assert_eq!(
                        clipped[(x, y)],
                        full[(x, y + offset as u16)],
                        "offset {offset}, {x},{y}"
                    );
                }
            }
        }
    }
}

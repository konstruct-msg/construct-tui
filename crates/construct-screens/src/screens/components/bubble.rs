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
    pub height: u16,
}

struct BubbleContent {
    lines: Vec<String>,
    meta: String,
    width: u16,
    height: u16,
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
        let height = (lines.len() as u16).saturating_add(3); // borders + meta row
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
}

impl Widget for Bubble<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        let t = self.theme.tokens();
        let m = t.metrics;
        let bs = t.bubble(self.outgoing);
        let content = self.content(area.width);
        let bg = Style::default().bg(bs.bg);

        let block = Block::default()
            .borders(Borders::ALL)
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
        let text_rows = inner.height.saturating_sub(1);

        for (i, line) in content.lines.iter().enumerate() {
            if i as u16 >= text_rows {
                break;
            }
            buf.set_stringn(text_x, inner.y + i as u16, line, text_w as usize, bs.text);
        }

        let meta = ui::truncate(&content.meta, text_w as usize);
        let meta_w = ui::width(&meta) as u16;
        let meta_y = inner.y + inner.height.saturating_sub(1);
        let meta_x = inner.right().saturating_sub(pad + meta_w);
        buf.set_stringn(meta_x, meta_y, meta, meta_w as usize, bs.meta);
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
}

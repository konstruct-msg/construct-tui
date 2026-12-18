//! A 1-column vertical scrollbar for a message transcript.

use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};

use crate::theme::ThemeMode;

pub struct Scrollbar {
    /// Index of the first visible unit, counted from the top.
    pub position: usize,
    pub content_len: usize,
    pub viewport_len: usize,
    pub theme: ThemeMode,
}

impl Widget for Scrollbar {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        let Some((start, len)) = thumb_span(
            self.content_len,
            self.viewport_len,
            self.position,
            area.height as usize,
        ) else {
            return;
        };
        let t = self.theme.tokens();
        let g = t.glyphs;
        let style = t.scrollbar();
        for row in 0..area.height as usize {
            let (ch, cell_style) = if row >= start && row < start + len {
                (g.scroll_thumb, style.thumb)
            } else {
                (g.scroll_track, style.track)
            };
            buf.set_stringn(area.x, area.y + row as u16, ch, 1, cell_style);
        }
    }
}

/// The (start, length) of the thumb inside a track of `height` rows. `None` when all
/// content fits and there is nothing to scroll.
fn thumb_span(
    content_len: usize,
    viewport_len: usize,
    position: usize,
    height: usize,
) -> Option<(usize, usize)> {
    if height == 0 || content_len <= viewport_len || content_len == 0 {
        return None;
    }
    let len = (viewport_len.saturating_mul(height) / content_len).clamp(1, height);
    let max_pos = content_len - viewport_len;
    let pos = position.min(max_pos);
    let start = pos * (height - len) / max_pos;
    Some((start, len))
}

#[cfg(test)]
mod tests {
    use super::thumb_span;

    #[test]
    fn thumb_span_stays_inside_the_track() {
        assert_eq!(thumb_span(10, 10, 0, 5), None);
        for height in 1..24usize {
            for position in 0..=100usize {
                let (start, len) = thumb_span(120, 30, position, height).unwrap();
                assert!(len >= 1);
                assert!(start + len <= height, "start={start} len={len} h={height}");
            }
        }
        // At the top and at the bottom the thumb touches the ends.
        let (top, _) = thumb_span(100, 20, 0, 10).unwrap();
        assert_eq!(top, 0);
        let (bottom, len) = thumb_span(100, 20, 80, 10).unwrap();
        assert_eq!(bottom + len, 10);
    }
}

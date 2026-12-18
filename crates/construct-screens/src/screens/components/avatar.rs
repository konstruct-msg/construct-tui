//! An initials avatar: a coloured block whose hue is stable for a person.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Modifier, Style},
    widgets::Widget,
};

use crate::{theme::ThemeMode, ui};

/// Draws a person's initial on a block whose colour is derived from `id`.
pub struct Avatar<'a> {
    /// Stable identity used to pick the colour; not shown.
    pub id: &'a str,
    /// Name whose first letter is shown.
    pub name: &'a str,
    pub theme: ThemeMode,
}

impl Widget for Avatar<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        let t = self.theme.tokens();
        let style = t.avatar(self.id);
        buf.set_style(area, Style::default().bg(style.bg));

        let initial = ui::initial(self.name).to_string();
        let x = area.x + area.width.saturating_sub(1) / 2;
        let y = area.y + area.height.saturating_sub(1) / 2;
        let ink = Style::default()
            .fg(style.fg)
            .bg(style.bg)
            .add_modifier(Modifier::BOLD);
        buf.set_stringn(x, y, initial, area.width as usize, ink);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::ThemeMode;
    use ratatui::{buffer::Buffer, layout::Rect, style::Color};

    #[test]
    fn avatar_keeps_its_colour_and_initial_in_every_finish() {
        for theme in [ThemeMode::Phosphor, ThemeMode::Paper, ThemeMode::Mono] {
            let t = theme.tokens();
            let mut buf = Buffer::empty(Rect::new(0, 0, 2, 2));
            Avatar {
                id: "user-123",
                name: "_anna",
                theme,
            }
            .render(buf.area, &mut buf);

            let expected = t.avatar("user-123");
            assert!(buf.content.iter().all(|c| c.bg == expected.bg));
            let symbol = buf
                .content
                .iter()
                .find(|c| c.symbol() == "A")
                .expect("initial is drawn");
            assert_eq!(symbol.fg, expected.fg);
            assert_ne!(expected.bg, Color::Reset);
        }
    }
}

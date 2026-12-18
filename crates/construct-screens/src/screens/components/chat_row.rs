//! One person in the chat list: selection bar, avatar, name, preview and unread count.

use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};

use crate::{
    screens::components::Avatar,
    theme::{ChipKind, ThemeMode},
    ui,
};

pub struct ContactRow<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub preview: Option<&'a str>,
    pub unread: usize,
    pub selected: bool,
    pub theme: ThemeMode,
}

impl Widget for ContactRow<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        let t = self.theme.tokens();
        let g = t.glyphs;
        let m = t.metrics;

        let row_style = if self.selected {
            t.selected()
        } else {
            t.surface()
        };
        buf.set_style(area, row_style);

        // Selection block on the left, spanning the whole row.
        if self.selected {
            for y in area.y..area.bottom() {
                buf.set_stringn(area.x, y, g.bar, 1, t.selected_title());
            }
        }

        let gap = m.gap_sm;
        let avatar_x = area.x.saturating_add(1).saturating_add(gap);
        let avatar_w = m
            .avatar_cells
            .min(area.width.saturating_sub(avatar_x - area.x));
        if avatar_w > 0 {
            Avatar {
                id: self.id,
                name: self.name,
                theme: self.theme,
            }
            .render(
                Rect {
                    x: avatar_x,
                    y: area.y,
                    width: avatar_w,
                    height: area.height.min(m.chat_row_height),
                },
                buf,
            );
        }

        let text_x = avatar_x.saturating_add(avatar_w).saturating_add(gap);
        if text_x >= area.right() {
            return;
        }
        let right_pad = gap.min(area.width.saturating_sub(text_x));
        let right_edge = area.right().saturating_sub(right_pad);

        let chip = (self.unread > 0).then(|| format!(" {} ", self.unread));
        let chip_w = chip.as_deref().map(|c| ui::width(c) as u16).unwrap_or(0);
        let chip_x = right_edge.saturating_sub(chip_w);
        let show_chip = chip.is_some() && chip_x > text_x.saturating_add(4);
        let name_edge = if show_chip {
            chip_x.saturating_sub(1)
        } else {
            right_edge
        };
        let name_room = name_edge.saturating_sub(text_x) as usize;
        if name_room > 0 {
            let name = ui::truncate(self.name, name_room);
            let style = if self.selected {
                t.selected_title()
            } else {
                t.title()
            };
            buf.set_stringn(text_x, area.y, name, name_room, style);
        }
        if show_chip && let Some(chip) = chip {
            buf.set_stringn(
                chip_x,
                area.y,
                &chip,
                chip_w as usize,
                t.chip(ChipKind::Warn),
            );
        }

        if area.height < 2 {
            return;
        }
        let preview_room = right_edge.saturating_sub(text_x) as usize;
        if preview_room == 0 {
            return;
        }
        let (preview, style) = match self.preview {
            Some(text) if !text.is_empty() => {
                let style = if self.selected {
                    t.selected_muted()
                } else {
                    t.muted()
                };
                (text, style)
            }
            _ => (
                "No messages yet",
                if self.selected {
                    t.selected_muted()
                } else {
                    t.faint()
                },
            ),
        };
        let preview = ui::truncate(preview, preview_room);
        buf.set_stringn(text_x, area.y + 1, preview, preview_room, style);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::ThemeMode;
    use ratatui::{buffer::Buffer, layout::Rect};

    #[test]
    fn selected_row_keeps_avatar_colour_and_unread_chip() {
        let theme = ThemeMode::Phosphor;
        let t = theme.tokens();
        let area = Rect::new(0, 0, 32, 2);
        let mut buf = Buffer::empty(area);
        ContactRow {
            id: "peer-1",
            name: "Anna",
            preview: Some("see you soon"),
            unread: 3,
            selected: true,
            theme,
        }
        .render(area, &mut buf);

        let avatar = t.avatar("peer-1");
        // Avatar is drawn after the selected row style, so it keeps its own colour.
        let avatar_cell = &buf[(3, 0)];
        assert_eq!(avatar_cell.bg, avatar.bg);

        // The unread chip keeps the warn fill even on the selected background.
        let chip_bg = t.tone_color(crate::theme::Tone::Warn);
        assert!(buf.content.iter().any(|c| c.bg == chip_bg));
        assert!(buf.content.iter().any(|c| c.symbol() == "3"));
    }
}

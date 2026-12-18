use crate::{screens::components::ContactRow, theme::ThemeMode};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    text::{Line, Span},
    widgets::{ListState, Paragraph, StatefulWidget, Widget},
};

#[derive(Debug, Clone)]
pub struct Contact {
    pub id: String,
    pub display_name: String,
    pub unread: usize,
    pub last_message: Option<String>,
}

pub struct ChatListPane {
    pub contacts: Vec<Contact>,
    pub state: ListState,
    pub focused: bool,
    pub theme: ThemeMode,
}

impl ChatListPane {
    pub fn new() -> Self {
        let mut state = ListState::default();
        state.select(None);
        Self {
            contacts: Vec::new(),
            state,
            focused: true,
            theme: ThemeMode::default(),
        }
    }

    /// Replace the full contacts list (called after loading from DB on login).
    pub fn set_contacts(&mut self, contacts: Vec<Contact>) {
        self.contacts = contacts;
        if !self.contacts.is_empty() {
            self.state.select(Some(0));
        } else {
            self.state.select(None);
        }
    }

    /// Append a single newly-added contact.
    pub fn add_contact(&mut self, contact: Contact) {
        self.contacts.push(contact);
        if self.state.selected().is_none() {
            self.state.select(Some(0));
        }
    }

    pub fn next(&mut self) {
        let i = self
            .state
            .selected()
            .map(|i| (i + 1).min(self.contacts.len().saturating_sub(1)));
        self.state.select(i);
    }

    pub fn prev(&mut self) {
        let i = self.state.selected().map(|i| i.saturating_sub(1));
        self.state.select(i);
    }

    pub fn selected_contact(&self) -> Option<&Contact> {
        self.state.selected().and_then(|i| self.contacts.get(i))
    }

    /// Remove the contact at `index`. Adjusts selection so it stays in-bounds.
    pub fn remove_at(&mut self, index: usize) {
        if index >= self.contacts.len() {
            return;
        }
        self.contacts.remove(index);
        let new_sel = if self.contacts.is_empty() {
            None
        } else {
            Some(index.min(self.contacts.len() - 1))
        };
        self.state.select(new_sel);
    }
}

impl StatefulWidget for &mut ChatListPane {
    type State = ListState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut ListState) {
        let t = self.theme.tokens();
        let m = t.metrics;
        let block = t.panel(" Chats ", self.focused);
        let inner = block.inner(area);
        block.render(area, buf);

        if inner.width == 0 || inner.height == 0 {
            return;
        }

        if self.contacts.is_empty() {
            let empty = vec![
                Line::from(Span::styled("No people yet", t.title())),
                Line::from(Span::styled("Press a to add someone", t.muted())),
            ];
            let y = inner.y + inner.height.saturating_sub(empty.len() as u16) / 2;
            Paragraph::new(empty).render(
                Rect {
                    x: inner.x + m.gap_md.min(inner.width),
                    y,
                    width: inner.width.saturating_sub(m.gap_md * 2),
                    height: inner.height.saturating_sub(y.saturating_sub(inner.y)),
                },
                buf,
            );
            return;
        }

        let row_h = m.chat_row_height.max(1);
        let visible = (inner.height / row_h).max(1) as usize;
        let selected = state.selected();

        // Keep the selection inside the window; the list scrolls with it.
        let mut offset = state.offset();
        if let Some(sel) = selected {
            if sel < offset {
                offset = sel;
            } else if sel >= offset + visible {
                offset = sel + 1 - visible;
            }
        }
        let max_offset = self.contacts.len().saturating_sub(visible);
        offset = offset.min(max_offset);
        *state.offset_mut() = offset;

        for (screen_row, index) in (offset..self.contacts.len()).take(visible).enumerate() {
            let contact = &self.contacts[index];
            let row_area = Rect {
                x: inner.x,
                y: inner.y + screen_row as u16 * row_h,
                width: inner.width,
                height: row_h.min(
                    inner
                        .bottom()
                        .saturating_sub(inner.y + screen_row as u16 * row_h),
                ),
            };
            ContactRow {
                id: &contact.id,
                name: &contact.display_name,
                preview: contact.last_message.as_deref(),
                unread: contact.unread,
                selected: selected == Some(index),
                theme: self.theme,
            }
            .render(row_area, buf);
        }
    }
}

impl Widget for &mut ChatListPane {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let mut state = self.state;
        StatefulWidget::render(&mut *self, area, buf, &mut state);
        self.state = state;
    }
}

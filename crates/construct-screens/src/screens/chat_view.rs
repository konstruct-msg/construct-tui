use crate::{
    screens::components::{Bubble, BubbleSize, Composer, DayDivider, Delivery, Scrollbar},
    theme::{Metrics, ThemeMode, Tone},
    ui,
};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Direction, Layout, Rect},
    text::{Line, Span},
    widgets::{Paragraph, Widget},
};

#[derive(Debug, Clone, PartialEq)]
pub enum MessageKind {
    Sent,
    Received,
}

#[derive(Debug, Clone)]
pub struct ChatMessage {
    pub id: String,
    pub kind: MessageKind,
    pub text: String,
    pub timestamp_ms: i64,
    pub delivery: Delivery,
}

pub struct ChatViewPane {
    pub contact_name: String,
    pub messages: Vec<ChatMessage>,
    pub compose: String,
    pub focused: bool,
    pub compose_focused: bool,
    pub theme: ThemeMode,
    /// How many messages to skip from the bottom (0 = show latest).
    scroll_offset: usize,
}

impl ChatViewPane {
    pub fn new(contact_name: impl Into<String>) -> Self {
        Self {
            contact_name: contact_name.into(),
            messages: Vec::new(),
            compose: String::new(),
            focused: false,
            compose_focused: false,
            theme: ThemeMode::default(),
            scroll_offset: 0,
        }
    }

    pub fn push_char(&mut self, c: char) {
        self.compose.push(c);
    }

    pub fn pop_char(&mut self) {
        self.compose.pop();
    }

    pub fn take_compose(&mut self) -> String {
        std::mem::take(&mut self.compose)
    }

    /// Scroll up by `n` messages (older messages).
    pub fn scroll_up(&mut self, n: usize) {
        let max_offset = self.messages.len().saturating_sub(1);
        self.scroll_offset = (self.scroll_offset + n).min(max_offset);
    }

    /// Scroll down by `n` messages (newer messages).
    pub fn scroll_down(&mut self, n: usize) {
        self.scroll_offset = self.scroll_offset.saturating_sub(n);
    }

    /// Jump to the oldest message.
    pub fn scroll_to_top(&mut self) {
        self.scroll_offset = self.messages.len().saturating_sub(1);
    }

    /// Jump to the latest message (default view).
    pub fn scroll_to_bottom(&mut self) {
        self.scroll_offset = 0;
    }

    /// Reset scroll when a new message arrives (auto-scroll to bottom, unless the user scrolled up).
    pub fn on_new_message(&mut self) {
        if self.scroll_offset == 0 {
            // Already at bottom — keep it that way.
        } else {
            // User is reading history — don't auto-scroll, just bump offset so they stay in place.
            self.scroll_offset += 1;
        }
    }
}

enum TranscriptEntry<'a> {
    Day(String),
    Message(&'a ChatMessage),
}

fn transcript_entries<'a>(messages: &'a [ChatMessage], now_ms: i64) -> Vec<TranscriptEntry<'a>> {
    let mut out = Vec::with_capacity(messages.len() + 1);
    let mut last_day: Option<String> = None;
    for message in messages {
        let day = ui::day_label(message.timestamp_ms, now_ms);
        if last_day.as_deref() != Some(day.as_str()) {
            out.push(TranscriptEntry::Day(day.clone()));
            last_day = Some(day);
        }
        out.push(TranscriptEntry::Message(message));
    }
    out
}

fn bubble_for<'a>(message: &'a ChatMessage, theme: ThemeMode) -> Bubble<'a> {
    let outgoing = message.kind == MessageKind::Sent;
    Bubble {
        text: &message.text,
        timestamp_ms: message.timestamp_ms,
        outgoing,
        delivery: outgoing.then_some(message.delivery),
        theme,
    }
}

fn bubble_budget(content_width: u16, metrics: &Metrics) -> u16 {
    let share = (u32::from(content_width) * u32::from(metrics.bubble_max_percent) / 100) as u16;
    share.max(metrics.bubble_min_cells).min(content_width)
}

impl Widget for &mut ChatViewPane {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let t = self.theme.tokens();
        let g = t.glyphs;
        let m = t.metrics;
        let outer = t.panel(
            format!(" {} ", self.contact_name),
            self.focused || self.compose_focused,
        );

        let inner = outer.inner(area);
        outer.render(area, buf);

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(1), Constraint::Length(m.field_height)])
            .split(inner);
        let msg_area = chunks[0];

        let scrollbar_w = u16::from(msg_area.width > 2);
        let content_x = msg_area.x + m.panel_pad_x.min(msg_area.width);
        let content_w = msg_area
            .width
            .saturating_sub(m.panel_pad_x.saturating_mul(2) + scrollbar_w);

        let (viewport_y, viewport_h) = if self.scroll_offset > 0 && msg_area.height > m.rule_height
        {
            let hint = format!(
                "{} {} older  PgUp/PgDn  End=latest",
                g.arrow_up, self.scroll_offset
            );
            let hint = ui::truncate(&hint, content_w as usize);
            Paragraph::new(Line::from(Span::styled(hint, t.tone(Tone::Warn)))).render(
                Rect {
                    x: content_x,
                    y: msg_area.y,
                    width: content_w,
                    height: m.rule_height,
                },
                buf,
            );
            (
                msg_area.y + m.rule_height,
                msg_area.height.saturating_sub(m.rule_height),
            )
        } else {
            (msg_area.y, msg_area.height)
        };

        if self.messages.is_empty() && viewport_h > 0 {
            let placeholder = format!("No messages yet{}", g.ellipsis);
            let line = Line::from(Span::styled(placeholder, t.faint()));
            Paragraph::new(line).render(
                Rect {
                    x: content_x,
                    y: viewport_y + viewport_h / 2,
                    width: content_w,
                    height: 1,
                },
                buf,
            );
        } else if content_w > 0 && viewport_h > 0 {
            let total = self.messages.len();
            let end = total.saturating_sub(self.scroll_offset);
            let entries = transcript_entries(&self.messages[..end], ui::now_ms());
            let max_bubble = bubble_budget(content_w, &m);

            let heights: Vec<u16> = entries
                .iter()
                .map(|entry| match entry {
                    TranscriptEntry::Day(_) => m.rule_height.max(1),
                    TranscriptEntry::Message(message) => {
                        bubble_for(message, self.theme).measure(max_bubble).height
                    }
                })
                .collect();

            // Lay the transcript out from the bottom up so the newest message is always the
            // one that stays visible.
            let mut used = 0u16;
            let mut first = entries.len();
            for index in (0..entries.len()).rev() {
                let h = heights[index];
                let needed = if used == 0 {
                    h
                } else {
                    h.saturating_add(m.gap_sm)
                };
                if used.saturating_add(needed) > viewport_h && used > 0 {
                    break;
                }
                used = used.saturating_add(needed);
                first = index;
            }

            let mut y = viewport_y + viewport_h.saturating_sub(used);
            for (index, entry) in entries.iter().enumerate().skip(first) {
                if y >= viewport_y + viewport_h {
                    break;
                }
                let h = heights[index];
                match entry {
                    TranscriptEntry::Day(label) => {
                        DayDivider {
                            label,
                            theme: self.theme,
                        }
                        .render(
                            Rect {
                                x: content_x,
                                y,
                                width: content_w,
                                height: m.rule_height.max(1).min(viewport_y + viewport_h - y),
                            },
                            buf,
                        );
                    }
                    TranscriptEntry::Message(message) => {
                        let bubble = bubble_for(message, self.theme);
                        let BubbleSize { width, height } = bubble.measure(max_bubble);
                        let x = if message.kind == MessageKind::Sent {
                            content_x + content_w.saturating_sub(width)
                        } else {
                            content_x
                        };
                        bubble.render(
                            Rect {
                                x,
                                y,
                                width,
                                height: height.min(viewport_y + viewport_h - y),
                            },
                            buf,
                        );
                    }
                }
                y = y.saturating_add(h).saturating_add(m.gap_sm);
            }

            let visible_entries = entries.len().saturating_sub(first);
            if entries.len() > visible_entries && scrollbar_w > 0 {
                Scrollbar {
                    position: first,
                    content_len: entries.len(),
                    viewport_len: visible_entries,
                    theme: self.theme,
                }
                .render(
                    Rect {
                        x: msg_area.right().saturating_sub(scrollbar_w),
                        y: viewport_y,
                        width: scrollbar_w,
                        height: viewport_h,
                    },
                    buf,
                );
            }
        }

        let placeholder = format!("Write a message{}", g.ellipsis);
        Composer {
            title: "Message",
            text: &self.compose,
            placeholder: &placeholder,
            focused: self.compose_focused,
            theme: self.theme,
        }
        .render(chunks[1], buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Metrics;

    fn message(id: &str, timestamp_ms: i64) -> ChatMessage {
        ChatMessage {
            id: id.to_string(),
            kind: MessageKind::Received,
            text: id.to_string(),
            timestamp_ms,
            delivery: Delivery::Sent,
        }
    }

    #[test]
    fn days_split_the_transcript() {
        let now = 1_700_000_000_000;
        let messages = vec![
            message("a", now - 10),
            message("b", now - 5),
            message("c", now - 86_400_000),
        ];
        let entries = transcript_entries(&messages, now);
        let kinds: Vec<&str> = entries
            .iter()
            .map(|entry| match entry {
                TranscriptEntry::Day(label) => label.as_str(),
                TranscriptEntry::Message(message) => message.id.as_str(),
            })
            .collect();
        assert_eq!(kinds, vec!["Today", "a", "b", "Yesterday", "c"]);
    }

    #[test]
    fn bubble_budget_respects_percent_and_minimum() {
        let m = Metrics::DEFAULT;
        assert_eq!(bubble_budget(100, &m), 72);
        assert_eq!(bubble_budget(15, &m), 14);
        assert_eq!(bubble_budget(8, &m), 8);
    }
}

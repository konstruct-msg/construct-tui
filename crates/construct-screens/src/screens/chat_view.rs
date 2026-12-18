use crate::{
    screens::components::{Bubble, Composer, DayDivider, Delivery, Scrollbar},
    theme::{Metrics, ThemeMode},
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
    /// Rows below the viewport, counted from the bottom of the transcript.
    scroll_offset: usize,
    max_scroll: usize,
    viewport_height: usize,
    pending_messages: usize,
    last_size: Option<(u16, u16)>,
    anchor: Option<ScrollAnchor>,
}

struct ScrollAnchor {
    message_id: String,
    row: usize,
    height: usize,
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
            max_scroll: 0,
            viewport_height: 1,
            pending_messages: 0,
            last_size: None,
            anchor: None,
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

    /// Scroll toward older rows.
    pub fn scroll_up(&mut self, n: usize) {
        self.scroll_offset = self.scroll_offset.saturating_add(n).min(self.max_scroll);
    }

    /// Scroll toward newer rows.
    pub fn scroll_down(&mut self, n: usize) {
        self.scroll_offset = self.scroll_offset.saturating_sub(n);
    }

    pub fn page_up(&mut self) {
        self.scroll_up(self.viewport_height.saturating_sub(1).max(1));
    }

    pub fn page_down(&mut self) {
        self.scroll_down(self.viewport_height.saturating_sub(1).max(1));
    }

    pub fn scroll_to_top(&mut self) {
        self.scroll_offset = self.max_scroll;
    }

    pub fn scroll_to_bottom(&mut self) {
        self.scroll_offset = 0;
        self.pending_messages = 0;
        self.anchor = None;
    }

    /// Keep the visible rows in place when messages arrive while reading history.
    pub fn on_new_message(&mut self) {
        if self.scroll_offset > 0 {
            self.pending_messages = self.pending_messages.saturating_add(1);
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

        let viewport_y = msg_area.y;
        let viewport_h = msg_area.height;
        self.viewport_height = usize::from(viewport_h).max(1);

        if self.messages.is_empty() && viewport_h > 0 {
            self.scroll_offset = 0;
            self.max_scroll = 0;
            self.pending_messages = 0;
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
            let now = ui::now_ms();
            let entries = transcript_entries(&self.messages, now);
            let max_bubble = bubble_budget(content_w, &m);
            let heights: Vec<usize> = entries
                .iter()
                .map(|entry| match entry {
                    TranscriptEntry::Day(_) => usize::from(m.rule_height.max(1)),
                    TranscriptEntry::Message(message) => {
                        bubble_for(message, self.theme).measure(max_bubble).height
                    }
                })
                .collect();
            let gap = usize::from(m.gap_sm);
            let total = heights
                .iter()
                .sum::<usize>()
                .saturating_add(gap.saturating_mul(heights.len().saturating_sub(1)));
            if self.pending_messages > 0 && self.scroll_offset > 0 {
                let old_count = self.messages.len().saturating_sub(self.pending_messages);
                let old_entries = transcript_entries(&self.messages[..old_count], now);
                let old_heights = old_entries
                    .iter()
                    .map(|entry| match entry {
                        TranscriptEntry::Day(_) => usize::from(m.rule_height.max(1)),
                        TranscriptEntry::Message(message) => {
                            bubble_for(message, self.theme).measure(max_bubble).height
                        }
                    })
                    .sum::<usize>();
                let old_total = old_heights
                    .saturating_add(gap.saturating_mul(old_entries.len().saturating_sub(1)));
                self.scroll_offset = self
                    .scroll_offset
                    .saturating_add(total.saturating_sub(old_total));
            }
            self.pending_messages = 0;
            self.max_scroll = total.saturating_sub(viewport_h as usize);
            self.scroll_offset = self.scroll_offset.min(self.max_scroll);
            let size = (content_w, viewport_h);
            if self.scroll_offset > 0
                && self.last_size.is_some_and(|old| old != size)
                && let Some(anchor) = &self.anchor
            {
                let mut start = 0usize;
                for (entry, &height) in entries.iter().zip(&heights) {
                    if let TranscriptEntry::Message(message) = entry
                        && message.id == anchor.message_id
                    {
                        let row = anchor.row.saturating_mul(height) / anchor.height.max(1);
                        let top = start.saturating_add(row.min(height.saturating_sub(1)));
                        self.scroll_offset = self.max_scroll.saturating_sub(top);
                        break;
                    }
                    start = start.saturating_add(height).saturating_add(gap);
                }
            }
            self.last_size = Some(size);
            let top = self.max_scroll - self.scroll_offset;
            let bottom = top.saturating_add(viewport_h as usize);
            let padding = (viewport_h as usize).saturating_sub(total);
            let mut start = 0usize;
            self.anchor = None;
            for (entry, &height) in entries.iter().zip(&heights) {
                let end = start.saturating_add(height);
                let visible_start = start.max(top);
                let visible_end = end.min(bottom);
                if visible_start < visible_end {
                    let y = viewport_y + (padding + visible_start - top) as u16;
                    let visible_height = (visible_end - visible_start) as u16;
                    match entry {
                        TranscriptEntry::Day(label) => DayDivider {
                            label,
                            theme: self.theme,
                        }
                        .render(
                            Rect {
                                x: content_x,
                                y,
                                width: content_w,
                                height: visible_height,
                            },
                            buf,
                        ),
                        TranscriptEntry::Message(message) => {
                            if self.anchor.is_none() {
                                self.anchor = Some(ScrollAnchor {
                                    message_id: message.id.clone(),
                                    row: visible_start - start,
                                    height,
                                });
                            }
                            let bubble = bubble_for(message, self.theme);
                            let width = bubble.measure(max_bubble).width;
                            let x = if message.kind == MessageKind::Sent {
                                content_x + content_w.saturating_sub(width)
                            } else {
                                content_x
                            };
                            bubble.render_window(
                                Rect {
                                    x,
                                    y,
                                    width,
                                    height: visible_height,
                                },
                                buf,
                                visible_start - start,
                            );
                        }
                    }
                }
                if start >= bottom {
                    break;
                }
                start = end.saturating_add(gap);
            }
            if scrollbar_w > 0 {
                Scrollbar {
                    position: top,
                    content_len: total,
                    viewport_len: viewport_h as usize,
                    theme: self.theme,
                }
                .render(
                    Rect {
                        x: msg_area.right() - scrollbar_w,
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

    #[test]
    fn a_message_taller_than_the_terminal_can_be_read_from_start_to_end() {
        let mut pane = ChatViewPane::new("Alice");
        let mut long = message("long", ui::now_ms());
        long.text = (0..80).map(|i| format!("line-{i:02}\n")).collect();
        pane.messages.push(long);
        let area = Rect::new(0, 0, 80, 20);
        let render = |pane: &mut ChatViewPane| {
            let mut buffer = Buffer::empty(area);
            Widget::render(pane, area, &mut buffer);
            buffer
                .content()
                .iter()
                .map(|cell| cell.symbol())
                .collect::<String>()
        };

        assert!(render(&mut pane).contains("line-79"));
        pane.scroll_to_top();
        assert!(render(&mut pane).contains("line-00"));
        pane.scroll_down(30);
        let middle = render(&mut pane);
        assert!(middle.contains("line-30"), "{middle}");
        pane.scroll_to_bottom();
        assert!(render(&mut pane).contains("line-79"));
    }

    #[test]
    fn incoming_messages_keep_the_history_at_the_same_rows() {
        for width in [80, 120] {
            let mut pane = ChatViewPane::new("Alice");
            let mut long = message("long", ui::now_ms());
            long.text = (0..80).map(|i| format!("line-{i:02}\n")).collect();
            pane.messages.push(long);
            let area = Rect::new(0, 0, width, 20);
            let render = |pane: &mut ChatViewPane| {
                let mut buffer = Buffer::empty(area);
                Widget::render(pane, area, &mut buffer);
                buffer
                    .content()
                    .iter()
                    .map(|cell| cell.symbol())
                    .collect::<String>()
            };
            render(&mut pane);
            pane.scroll_to_top();
            pane.scroll_down(30);
            assert!(render(&mut pane).contains("line-30"));

            let mut new = message("new", ui::now_ms());
            new.text = "new message\n".repeat(30);
            pane.messages.push(new);
            pane.on_new_message();
            assert!(render(&mut pane).contains("line-30"));
            pane.scroll_to_bottom();
            assert!(render(&mut pane).contains("new message"));
        }
    }

    #[test]
    fn resizing_keeps_the_reader_in_the_same_long_message() {
        let mut pane = ChatViewPane::new("Alice");
        let mut long = message("long", ui::now_ms());
        long.text = (0..80).map(|i| format!("line-{i:02}\n")).collect();
        pane.messages.push(long);
        let render = |pane: &mut ChatViewPane, width| {
            let area = Rect::new(0, 0, width, 20);
            let mut buffer = Buffer::empty(area);
            Widget::render(pane, area, &mut buffer);
            buffer
                .content()
                .iter()
                .map(|cell| cell.symbol())
                .collect::<String>()
        };
        render(&mut pane, 80);
        pane.scroll_to_top();
        pane.scroll_down(30);
        assert!(render(&mut pane, 80).contains("line-30"));
        assert!(render(&mut pane, 120).contains("line-30"));
    }

    #[test]
    fn resizing_reflows_the_message_without_jumping_to_its_end() {
        let mut pane = ChatViewPane::new("Alice");
        let mut long = message("long", ui::now_ms());
        long.text = (0..100)
            .map(|i| format!("line-{i:02} {}\n", "word ".repeat(12)))
            .collect();
        pane.messages.push(long);
        let render = |pane: &mut ChatViewPane, width| {
            let area = Rect::new(0, 0, width, 20);
            let mut buffer = Buffer::empty(area);
            Widget::render(pane, area, &mut buffer);
            buffer
                .content()
                .iter()
                .map(|cell| cell.symbol())
                .collect::<String>()
        };
        render(&mut pane, 80);
        pane.scroll_to_top();
        pane.scroll_down(80);
        let before = render(&mut pane, 80);
        let first = (0usize..100)
            .find(|i| before.contains(&format!("line-{i:02}")))
            .unwrap();
        let after = render(&mut pane, 120);
        assert!(
            (first.saturating_sub(2)..=(first + 2).min(99))
                .any(|i| after.contains(&format!("line-{i:02}")))
        );
        assert!(!after.contains("line-99"));
    }
}

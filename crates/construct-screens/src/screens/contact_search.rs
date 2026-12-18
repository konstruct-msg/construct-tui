//! Contact search screen.
//!
//! Lets the user search for other nodes by username and send a contact request.
//! When connected, this triggers gRPC SearchUsers + AddContact RPCs.

use crate::theme::{ThemeMode, Tone};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    text::{Line, Span},
    widgets::{List, ListItem, ListState, Paragraph, StatefulWidget, Widget},
};

pub(crate) use construct_client::SearchResult;

/// State for the contact search / add screen.
pub struct ContactSearchScreen {
    pub theme: ThemeMode,
    /// Current text in the search box.
    pub query: String,
    /// Results from the last search RPC (empty until user searches).
    pub results: Vec<SearchResult>,
    /// Status / error message.
    pub status: Option<String>,
    pub is_error: bool,
    /// Whether a search RPC is in flight.
    pub searching: bool,
    state: ListState,
}

impl ContactSearchScreen {
    pub fn new() -> Self {
        Self {
            theme: ThemeMode::default(),
            query: String::new(),
            results: Vec::new(),
            status: None,
            is_error: false,
            searching: false,
            state: ListState::default(),
        }
    }

    pub fn push_char(&mut self, c: char) {
        self.query.push(c);
        self.results.clear();
        self.state.select(None);
        self.status = None;
    }

    pub fn pop_char(&mut self) {
        self.query.pop();
        self.results.clear();
        self.state.select(None);
        self.status = None;
    }

    pub fn next(&mut self) {
        if self.results.is_empty() {
            return;
        }
        let max = self.results.len() - 1;
        let i = self.state.selected().map(|i| (i + 1).min(max)).unwrap_or(0);
        self.state.select(Some(i));
    }

    pub fn prev(&mut self) {
        let i = self
            .state
            .selected()
            .map(|i| i.saturating_sub(1))
            .unwrap_or(0);
        self.state.select(Some(i));
    }

    pub fn set_results(&mut self, results: Vec<SearchResult>) {
        self.results = results;
        if self.results.is_empty() {
            self.state.select(None);
            self.status = Some("No results".into());
            self.is_error = false;
        } else {
            self.state.select(Some(0));
            self.status = Some("Enter = add to chats".into());
            self.is_error = false;
        }
        self.searching = false;
    }

    pub fn set_error(&mut self, msg: impl Into<String>) {
        self.status = Some(msg.into());
        self.is_error = true;
        self.searching = false;
    }

    pub fn selected(&self) -> Option<&SearchResult> {
        self.state.selected().and_then(|i| self.results.get(i))
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }
}

impl Widget for &mut ContactSearchScreen {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let t = self.theme.tokens();
        let g = t.glyphs;
        let m = t.metrics;
        let outer = t.panel(" Add a person ", true);

        let inner = outer.inner(area);
        outer.render(area, buf);

        let chunks = Layout::vertical([
            Constraint::Length(m.list_row_height), // hint
            Constraint::Length(m.field_height),    // search box
            Constraint::Length(m.list_row_height), // status
            Constraint::Min(1),                    // results list
        ])
        .split(inner);

        // Hint
        Paragraph::new(Line::from(Span::styled(
            "  name or paste invite link  Enter  Esc=back",
            t.muted(),
        )))
        .render(chunks[0], buf);

        // Search input
        let input_line = if self.searching {
            Line::from(vec![
                Span::styled(format!("  {}  ", self.query), t.text()),
                Span::styled(g.spinner_frame(0), t.emphasis()),
            ])
        } else {
            Line::from(vec![
                Span::styled(format!("  {}", self.query), t.text()),
                Span::styled(g.caret, t.cursor()),
            ])
        };
        Paragraph::new(input_line)
            .style(t.surface())
            .block(t.panel(" Search ", true))
            .render(chunks[1], buf);

        // Status
        if let Some(ref msg) = self.status {
            let tone = if self.is_error {
                Tone::Danger
            } else {
                Tone::Ok
            };
            let text = format!("  {} {}", t.tone_glyph(tone), msg);
            Paragraph::new(Line::from(Span::styled(text, t.tone(tone)))).render(chunks[2], buf);
        }

        // Results
        let items: Vec<ListItem> = self
            .results
            .iter()
            .map(|r| {
                let name = Span::styled(format!("  @{}", r.username), t.title());
                let uid = Span::styled(
                    format!("  {}", &r.user_id[..8.min(r.user_id.len())]),
                    t.muted(),
                );
                ListItem::new(vec![Line::from(vec![name, uid])])
            })
            .collect();

        let list = List::new(items)
            .style(t.surface())
            .highlight_style(t.selected_bold())
            .highlight_symbol(format!("{} ", g.selection));

        let mut state = self.state;
        StatefulWidget::render(list, chunks[3], buf, &mut state);
        self.state = state;
    }
}

//! Tokens assembled into the styles of interface elements.
//!
//! A screen asks for `t.panel(title, focused)` or `t.tone(Tone::Danger)`; it never composes
//! `Style::default().fg(Color::Rgb(…))`. That is what lets a finish change without a screen
//! knowing, and what makes "did anyone hardcode a colour here" answerable by reading this file.

use ratatui::{
    style::{Color, Modifier, Style},
    widgets::{Block, BorderType, Borders},
};

use super::{
    colors::Colors,
    glyphs::{Glyphs, Motion},
    metrics::Metrics,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Ok,
    Warn,
    Danger,
    Info,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChipKind {
    /// Live or selected: accent fill, accent ink.
    Accent,
    /// A quiet label: counted, not news.
    Quiet,
    /// Needs attention.
    Warn,
    /// Failed or destructive.
    Danger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Ghost,
    Danger,
}

/// Everything a message bubble draws with.
#[derive(Debug, Clone, Copy)]
pub struct BubbleStyle {
    pub bg: Color,
    pub border: Color,
    pub text: Style,
    /// Time, delivery ticks, "edited" — the small print inside the bubble.
    pub meta: Style,
}

#[derive(Debug, Clone, Copy)]
pub struct AvatarStyle {
    pub bg: Color,
    pub fg: Color,
}

#[derive(Debug, Clone, Copy)]
pub struct ScrollbarStyle {
    pub track: Style,
    pub thumb: Style,
}

#[derive(Debug, Clone, Copy)]
pub struct BannerStyle {
    pub bg: Color,
    pub fg: Color,
    pub border: Color,
}

/// The full token set for one finish.
#[derive(Debug, Clone, Copy)]
pub struct Tokens {
    pub colors: Colors,
    pub metrics: Metrics,
    pub glyphs: Glyphs,
    pub motion: Motion,
}

impl Tokens {
    // ── Surfaces ─────────────────────────────────────────────────────────────

    pub fn canvas(&self) -> Style {
        Style::default().fg(self.colors.ink).bg(self.colors.bg)
    }

    pub fn surface(&self) -> Style {
        Style::default().fg(self.colors.ink).bg(self.colors.surface)
    }

    pub fn raised(&self) -> Style {
        Style::default()
            .fg(self.colors.ink)
            .bg(self.colors.surface_raised)
    }

    pub fn overlay(&self) -> Style {
        Style::default()
            .fg(self.colors.ink)
            .bg(self.colors.surface_raised)
    }

    // ── Text ─────────────────────────────────────────────────────────────────

    pub fn text(&self) -> Style {
        Style::default().fg(self.colors.ink)
    }

    pub fn muted(&self) -> Style {
        Style::default().fg(self.colors.muted)
    }

    pub fn faint(&self) -> Style {
        Style::default().fg(self.colors.faint)
    }

    pub fn title(&self) -> Style {
        Style::default()
            .fg(self.colors.ink)
            .add_modifier(Modifier::BOLD)
    }

    /// A tracked label or a section heading (screens uppercase the copy themselves).
    pub fn label(&self) -> Style {
        Style::default()
            .fg(self.colors.muted)
            .add_modifier(Modifier::BOLD)
    }

    pub fn emphasis(&self) -> Style {
        Style::default()
            .fg(self.colors.accent_text)
            .add_modifier(Modifier::BOLD)
    }

    /// A live value: a clock, a counter, a safety number to compare.
    pub fn readout(&self) -> Style {
        Style::default().fg(self.colors.accent_text)
    }

    pub fn placeholder(&self) -> Style {
        Style::default().fg(self.colors.faint)
    }

    pub fn dim(&self) -> Style {
        self.muted().add_modifier(Modifier::DIM)
    }

    pub fn link(&self) -> Style {
        Style::default()
            .fg(self.colors.accent_text)
            .add_modifier(Modifier::UNDERLINED)
    }

    // ── State ────────────────────────────────────────────────────────────────

    pub fn tone_color(&self, tone: Tone) -> Color {
        match tone {
            Tone::Ok => self.colors.ok,
            Tone::Warn => self.colors.warn,
            Tone::Danger => self.colors.danger,
            Tone::Info => self.colors.info,
        }
    }

    pub fn tone(&self, tone: Tone) -> Style {
        Style::default()
            .fg(self.tone_color(tone))
            .add_modifier(Modifier::BOLD)
    }

    pub fn tone_plain(&self, tone: Tone) -> Style {
        Style::default().fg(self.tone_color(tone))
    }

    /// The mark that carries a tone's meaning without its colour (Mono relies on this).
    pub fn tone_glyph(&self, tone: Tone) -> &'static str {
        match tone {
            Tone::Ok => self.glyphs.check,
            Tone::Warn => self.glyphs.warn,
            Tone::Danger => self.glyphs.cross,
            Tone::Info => self.glyphs.info,
        }
    }

    /// The old two-way status style: nominal or failing.
    pub fn state(&self, error: bool) -> Style {
        self.tone(if error { Tone::Danger } else { Tone::Ok })
    }

    // ── Frames and rules ─────────────────────────────────────────────────────

    /// The edge of a thing, accented when it has focus.
    pub fn border(&self, focused: bool) -> Style {
        Style::default()
            .fg(if focused {
                self.colors.border_strong
            } else {
                self.colors.border
            })
            .bg(self.colors.surface)
    }

    pub fn panel(&self, title: impl Into<String>, focused: bool) -> Block<'static> {
        let title_style = if focused {
            Style::default()
                .fg(self.colors.accent_text)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
                .fg(self.colors.muted)
                .add_modifier(Modifier::BOLD)
        };
        Block::default()
            .title(title.into())
            .title_style(title_style)
            .borders(Borders::ALL)
            .border_type(self.glyphs.panel_border)
            .border_style(self.border(focused))
            .style(self.surface())
    }

    /// A panel without a title.
    pub fn frame(&self, focused: bool) -> Block<'static> {
        Block::default()
            .borders(Borders::ALL)
            .border_type(self.glyphs.panel_border)
            .border_style(self.border(focused))
            .style(self.surface())
    }

    /// An overlay: dialog, sheet, confirmation.
    pub fn dialog(&self, title: impl Into<String>) -> Block<'static> {
        Block::default()
            .title(title.into())
            .title_style(self.emphasis())
            .borders(Borders::ALL)
            .border_type(self.glyphs.dialog_border)
            .border_style(
                Style::default()
                    .fg(self.colors.border_strong)
                    .bg(self.colors.surface_raised),
            )
            .style(self.overlay())
    }

    pub fn divider(&self) -> Style {
        Style::default()
            .fg(self.colors.border_soft)
            .bg(self.colors.bg)
    }

    // ── Controls ─────────────────────────────────────────────────────────────

    /// An inverse row: the selection in a list, an active tab.
    pub fn selected(&self) -> Style {
        Style::default()
            .fg(self.colors.accent_ink)
            .bg(self.colors.accent)
    }

    /// The selection when it must stand out from an unselected row of the same weight
    /// (list highlight, active tab).
    pub fn selected_bold(&self) -> Style {
        self.selected().add_modifier(Modifier::BOLD)
    }

    /// Primary text on a selected row.
    pub fn selected_title(&self) -> Style {
        self.selected_bold()
    }

    /// Secondary text on a selected row.
    pub fn selected_muted(&self) -> Style {
        self.selected()
    }

    /// A list row at rest or selected; a focused row is the one the cursor is on.
    pub fn row(&self, selected: bool, focused: bool) -> Style {
        if selected {
            let mut s = self.selected();
            if focused {
                s = s.add_modifier(Modifier::BOLD);
            }
            s
        } else {
            self.canvas()
        }
    }

    pub fn keycap(&self) -> Style {
        Style::default()
            .fg(self.colors.ink)
            .bg(self.colors.surface_raised)
            .add_modifier(Modifier::BOLD)
    }

    pub fn keycap_label(&self) -> Style {
        Style::default().fg(self.colors.muted).bg(self.colors.bg)
    }

    pub fn chip(&self, kind: ChipKind) -> Style {
        let (fg, bg) = match kind {
            ChipKind::Accent => (self.colors.accent_ink, self.colors.accent),
            ChipKind::Quiet => (self.colors.muted, self.colors.surface_raised),
            ChipKind::Warn => (self.colors.accent_ink, self.colors.warn),
            ChipKind::Danger => (self.colors.accent_ink, self.colors.danger),
        };
        Style::default().fg(fg).bg(bg).add_modifier(Modifier::BOLD)
    }

    pub fn button(&self, kind: ButtonKind) -> Style {
        match kind {
            ButtonKind::Primary => self.selected().add_modifier(Modifier::BOLD),
            ButtonKind::Ghost => Style::default()
                .fg(self.colors.accent_text)
                .bg(self.colors.surface),
            ButtonKind::Danger => Style::default()
                .fg(self.colors.accent_ink)
                .bg(self.colors.danger)
                .add_modifier(Modifier::BOLD),
        }
    }

    pub fn input(&self, focused: bool) -> Style {
        let fg = if focused {
            self.colors.ink
        } else {
            self.colors.muted
        };
        Style::default().fg(fg).bg(self.colors.surface)
    }

    pub fn cursor(&self) -> Style {
        Style::default()
            .fg(self.colors.accent_text)
            .add_modifier(Modifier::BOLD)
    }

    pub fn tab(&self, active: bool) -> Style {
        if active {
            self.selected()
        } else {
            self.muted()
        }
    }

    // ── Messaging ────────────────────────────────────────────────────────────

    pub fn bubble(&self, outgoing: bool) -> BubbleStyle {
        let (bg, border) = if outgoing {
            (self.colors.bubble_out, self.colors.bubble_out_border)
        } else {
            (self.colors.bubble_in, self.colors.bubble_in_border)
        };
        BubbleStyle {
            bg,
            border,
            text: Style::default().fg(self.colors.ink).bg(bg),
            meta: Style::default().fg(self.colors.muted).bg(bg),
        }
    }

    pub fn avatar(&self, id: &str) -> AvatarStyle {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for byte in id.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        AvatarStyle {
            bg: self.colors.avatars[(hash % self.colors.avatars.len() as u64) as usize],
            fg: self.colors.avatar_ink,
        }
    }

    pub fn banner(&self, tone: Tone) -> BannerStyle {
        let color = self.tone_color(tone);
        BannerStyle {
            bg: self.colors.surface,
            fg: color,
            border: color,
        }
    }

    pub fn scrollbar(&self) -> ScrollbarStyle {
        ScrollbarStyle {
            track: Style::default()
                .fg(self.colors.border_soft)
                .bg(self.colors.bg),
            thumb: Style::default().fg(self.colors.accent).bg(self.colors.bg),
        }
    }

    /// (ink, paper) for a QR code. Never themed: a scanner needs true black on true white.
    pub fn qr(&self) -> (Color, Color) {
        (self.colors.qr_ink, self.colors.qr_paper)
    }

    /// The border type a bubble is drawn with.
    pub fn bubble_border_type(&self) -> BorderType {
        self.glyphs.bubble_border
    }
}

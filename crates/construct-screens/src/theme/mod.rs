//! Design tokens: every colour, glyph, size and style in the interface.
//!
//! A screen names a role (`t.muted()`, `t.panel(title, focused)`, `t.bubble(true)`), never a
//! colour or a glyph of its own. The finish is the only thing that differs between themes —
//! `Phosphor`, `Paper`, `Mono` — and a finish changes only tokens (see `colors.rs`).

pub mod colors;
pub mod glyphs;
pub mod metrics;
mod prefs;
pub mod style;

pub use colors::Colors;
pub use glyphs::{Glyphs, Motion};
pub use metrics::Metrics;
pub use prefs::{load_theme, save_theme};
pub use style::{ChipKind, Tokens, Tone};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    /// Dark: near-black ground, brand blue accent, mint nominal, vermilion alarm.
    #[default]
    Phosphor,
    /// Light: the flat paper finish.
    Paper,
    /// No chroma: state is carried by shape and text alone.
    Mono,
}

impl ThemeMode {
    pub fn next(self) -> Self {
        match self {
            Self::Phosphor => Self::Paper,
            Self::Paper => Self::Mono,
            Self::Mono => Self::Phosphor,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Phosphor => "Phosphor",
            Self::Paper => "Paper",
            Self::Mono => "Mono",
        }
    }

    pub fn colors(self) -> Colors {
        match self {
            Self::Phosphor => Colors::DARK,
            Self::Paper => Colors::LIGHT,
            Self::Mono => Colors::MONO,
        }
    }

    /// The full token set for this finish.
    pub fn tokens(self) -> Tokens {
        Tokens {
            colors: self.colors(),
            metrics: Metrics::DEFAULT,
            glyphs: Glyphs::DEFAULT,
            motion: Motion::DEFAULT,
        }
    }
}

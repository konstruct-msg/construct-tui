//! Connection state tracking shown in the header bar.

use std::time::{Duration, Instant};

use crate::theme::{Glyphs, Tone};

/// Live connection state — updated by the streaming worker via InternalEvent.
#[derive(Debug, Clone, Default)]
#[allow(dead_code)]
pub enum ConnectionState {
    /// Not yet connected (startup).
    #[default]
    Disconnected,
    /// Currently establishing the connection.
    Connecting { transport: String },
    /// Fully connected.
    Connected {
        transport: String,
        latency_ms: Option<u32>,
    },
    /// Lost connection, trying to restore.
    Reconnecting {
        attempt: u32,
        next_retry: Instant,
        interval: Duration,
    },
}

impl ConnectionState {
    /// The tone a finish paints this state with. Mono paints all of them alike: the glyph and
    /// the words carry the difference.
    pub fn tone(&self) -> Tone {
        match self {
            Self::Connected { .. } => Tone::Ok,
            Self::Connecting { .. } => Tone::Info,
            Self::Reconnecting { .. } => Tone::Warn,
            Self::Disconnected => Tone::Danger,
        }
    }

    /// Short human-readable label for the header bar.
    pub fn label(&self, g: &Glyphs) -> String {
        match self {
            Self::Disconnected => format!("{} disconnected", g.cross),
            Self::Connecting { transport } => {
                format!(
                    "{} connecting ({transport}){}",
                    g.spinner_frame(0),
                    g.ellipsis
                )
            }
            Self::Connected {
                transport,
                latency_ms: Some(ms),
            } => format!("{} {transport}  {ms}ms", g.dot_on),
            Self::Connected {
                transport,
                latency_ms: None,
            } => format!("{} {transport}", g.dot_on),
            Self::Reconnecting {
                attempt,
                next_retry,
                interval,
            } => {
                let secs_left = next_retry
                    .saturating_duration_since(Instant::now())
                    .as_secs();
                let _ = interval; // used for display elsewhere
                format!(
                    "{} reconnecting (attempt {attempt}, retry in {secs_left}s)",
                    g.retry
                )
            }
        }
    }
}

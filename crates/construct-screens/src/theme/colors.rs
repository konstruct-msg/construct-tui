//! Semantic colour roles. Every screen names a role; only this file names a colour.
//!
//! Three finishes, following the three-theme rule of EVA-UI: a theme restyles, it never forks
//! a screen. Phosphor is the 1995 console look (near-black ground, saturated accents, mint for
//! nominal, vermilion for alarms). Paper is the flat light finish. Mono removes chroma
//! altogether: state must then be carried by shape and text, never by colour alone.

use ratatui::style::Color;

/// Konstruct blue. Fills, focus edges and selected rows use it at full strength.
pub const BRAND_BLUE: Color = Color::Rgb(0, 140, 255); // #008CFF

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Colors {
    /// The terminal's ground: the space between surfaces.
    pub bg: Color,
    /// A raised surface: panel, header, list row at rest.
    pub surface: Color,
    /// One step above `surface`: selected row, keycap, table header.
    pub surface_raised: Color,
    /// Hairline between two things of the same surface.
    pub border_soft: Color,
    /// The edge of a panel at rest.
    pub border: Color,
    /// The edge of a focused thing. Equals `accent` in every finish.
    pub border_strong: Color,
    /// Primary text.
    pub ink: Color,
    /// Secondary text: previews, hints, values that are not live.
    pub muted: Color,
    /// Tertiary: timestamps, rules, placeholders.
    pub faint: Color,
    /// Solid accent: fills, focus rings, selection.
    pub accent: Color,
    /// Accent as text on a dark (or light) ground — the shade that stays legible.
    pub accent_text: Color,
    /// Text drawn on top of an `accent` fill.
    pub accent_ink: Color,
    /// Nominal state.
    pub ok: Color,
    /// A thing to notice, not a failure.
    pub warn: Color,
    /// A failure or an alarm.
    pub danger: Color,
    /// A neutral notice, or a second series.
    pub info: Color,
    pub bubble_in: Color,
    pub bubble_in_border: Color,
    pub bubble_out: Color,
    pub bubble_out_border: Color,
    /// Text on an avatar chip; set per finish so the chip reads in all three.
    pub avatar_ink: Color,
    /// Initials on an avatar chip. The id picks the index: a person keeps their colour.
    pub avatars: [Color; 6],
    /// A QR code is never themed: scanners need true contrast.
    pub qr_ink: Color,
    pub qr_paper: Color,
}

impl Colors {
    pub const DARK: Self = Self {
        bg: Color::Rgb(5, 7, 10),
        surface: Color::Rgb(11, 15, 20),
        surface_raised: Color::Rgb(19, 26, 34),
        border_soft: Color::Rgb(14, 47, 75),
        border: Color::Rgb(29, 90, 148),
        border_strong: BRAND_BLUE,
        ink: Color::Rgb(237, 241, 245),
        muted: Color::Rgb(152, 166, 181),
        faint: Color::Rgb(93, 107, 122),
        accent: BRAND_BLUE,
        accent_text: Color::Rgb(79, 168, 255),
        accent_ink: Color::Rgb(5, 7, 10),
        ok: Color::Rgb(94, 227, 155),
        warn: Color::Rgb(240, 135, 36),
        danger: Color::Rgb(224, 54, 28),
        info: Color::Rgb(76, 150, 255),
        bubble_in: Color::Rgb(14, 20, 27),
        bubble_in_border: Color::Rgb(36, 50, 66),
        bubble_out: Color::Rgb(8, 47, 82),
        bubble_out_border: Color::Rgb(19, 90, 151),
        avatar_ink: Color::Rgb(245, 249, 252),
        avatars: [
            Color::Rgb(47, 111, 235),
            Color::Rgb(137, 87, 229),
            Color::Rgb(31, 157, 139),
            Color::Rgb(194, 106, 31),
            Color::Rgb(179, 58, 100),
            Color::Rgb(90, 138, 42),
        ],
        qr_ink: Color::Rgb(0, 0, 0),
        qr_paper: Color::Rgb(255, 255, 255),
    };

    pub const LIGHT: Self = Self {
        bg: Color::Rgb(241, 242, 244),
        surface: Color::Rgb(255, 255, 255),
        surface_raised: Color::Rgb(230, 233, 238),
        border_soft: Color::Rgb(220, 225, 231),
        border: Color::Rgb(184, 194, 206),
        border_strong: BRAND_BLUE,
        ink: Color::Rgb(18, 23, 28),
        muted: Color::Rgb(90, 102, 114),
        faint: Color::Rgb(141, 151, 159),
        accent: Color::Rgb(0, 102, 179),
        accent_text: Color::Rgb(0, 102, 179),
        accent_ink: Color::Rgb(255, 255, 255),
        ok: Color::Rgb(26, 127, 55),
        warn: Color::Rgb(154, 103, 0),
        danger: Color::Rgb(207, 34, 46),
        info: Color::Rgb(0, 102, 179),
        bubble_in: Color::Rgb(255, 255, 255),
        bubble_in_border: Color::Rgb(201, 210, 220),
        bubble_out: Color::Rgb(214, 233, 251),
        bubble_out_border: Color::Rgb(156, 196, 232),
        avatar_ink: Color::Rgb(255, 255, 255),
        avatars: [
            Color::Rgb(47, 111, 235),
            Color::Rgb(122, 75, 192),
            Color::Rgb(21, 127, 114),
            Color::Rgb(160, 85, 26),
            Color::Rgb(142, 42, 80),
            Color::Rgb(63, 106, 28),
        ],
        qr_ink: Color::Rgb(0, 0, 0),
        qr_paper: Color::Rgb(255, 255, 255),
    };

    /// Zero hue. State reads as white; a screen must say what it means with a glyph or a word.
    pub const MONO: Self = Self {
        bg: Color::Rgb(10, 10, 10),
        surface: Color::Rgb(20, 20, 20),
        surface_raised: Color::Rgb(31, 31, 31),
        border_soft: Color::Rgb(42, 42, 42),
        border: Color::Rgb(74, 74, 74),
        border_strong: Color::Rgb(224, 224, 224),
        ink: Color::Rgb(237, 237, 237),
        muted: Color::Rgb(160, 160, 160),
        faint: Color::Rgb(107, 107, 107),
        accent: Color::Rgb(224, 224, 224),
        accent_text: Color::Rgb(242, 242, 242),
        accent_ink: Color::Rgb(10, 10, 10),
        ok: Color::Rgb(237, 237, 237),
        warn: Color::Rgb(237, 237, 237),
        danger: Color::Rgb(237, 237, 237),
        info: Color::Rgb(237, 237, 237),
        bubble_in: Color::Rgb(26, 26, 26),
        bubble_in_border: Color::Rgb(58, 58, 58),
        bubble_out: Color::Rgb(46, 46, 46),
        bubble_out_border: Color::Rgb(122, 122, 122),
        avatar_ink: Color::Rgb(242, 242, 242),
        avatars: [
            Color::Rgb(48, 48, 48),
            Color::Rgb(61, 61, 61),
            Color::Rgb(74, 74, 74),
            Color::Rgb(87, 87, 87),
            Color::Rgb(100, 100, 100),
            Color::Rgb(113, 113, 113),
        ],
        qr_ink: Color::Rgb(0, 0, 0),
        qr_paper: Color::Rgb(255, 255, 255),
    };
}

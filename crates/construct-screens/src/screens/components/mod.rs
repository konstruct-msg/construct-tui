//! The visual layer: reusable pieces built only from [`crate::theme::Tokens`].
//!
//! As with the screens, nothing here names a colour, a glyph or an absolute size; it asks
//! the token set for the style and the finish supplies it.

pub mod avatar;
pub mod banner;
pub mod bubble;
pub mod chat_row;
pub mod composer;
pub mod dialog;
pub mod divider;
pub mod scrollbar;

pub use avatar::Avatar;
pub use banner::Banner;
pub use bubble::{Bubble, BubbleSize, Delivery};
pub use chat_row::ContactRow;
pub use composer::Composer;
pub use dialog::Dialog;
pub use divider::DayDivider;
pub use scrollbar::Scrollbar;

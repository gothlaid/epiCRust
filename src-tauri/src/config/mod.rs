//! Settings stored in the app's config folder:
//!
//! - `settings.json`: preferences
//! - `theme.json`: the active theme
//! - `custom.css`: the user's own CSS
//! - `backgrounds/`: images chosen as the app background

mod background;
mod store;
mod theme;

pub use store::{write_atomic, ConfigStore, Preferences, Settings};
pub use theme::Theme;

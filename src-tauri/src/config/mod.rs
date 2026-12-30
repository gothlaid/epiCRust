//! Settings stored in the app's config folder:
//!
//! - `settings.json`: preferences
//! - `profile.json`: the name and avatar
//! - `theme.json`: the active theme
//! - `custom.css`: the user's own CSS
//! - `backgrounds/`: images chosen as the app background

mod background;
pub mod country;
mod profile;
mod store;
mod theme;

pub use profile::Profile;
pub use store::{write_atomic, ConfigStore, Preferences, Settings};
pub use theme::Theme;

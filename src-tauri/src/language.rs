//! The language of the messages that come from Rust: errors, window titles.
//! The texts of the interface are in `src/i18n`.

use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Ru,
    En,
}

/// Errors are turned into text far from the settings, hence a global.
static ENGLISH: AtomicBool = AtomicBool::new(false);

impl Language {
    pub fn current() -> Self {
        if ENGLISH.load(Ordering::Relaxed) {
            Self::En
        } else {
            Self::Ru
        }
    }

    pub fn make_current(self) {
        ENGLISH.store(self == Self::En, Ordering::Relaxed);
    }

    /// For a new user.
    pub fn system() -> Self {
        Self::first_known(sys_locale::get_locales())
    }

    fn first_known(locales: impl Iterator<Item = String>) -> Self {
        locales
            .filter_map(|locale| match locale.split(['-', '_']).next() {
                Some("ru") => Some(Self::Ru),
                Some("en") => Some(Self::En),
                _ => None,
            })
            .next()
            .unwrap_or(Self::En)
    }

    /// For settings saved when Russian was the only language.
    pub fn before_choice() -> Self {
        Self::Ru
    }
}

/// `tr!("по-русски", "in English")`, formatted like `format!`.
macro_rules! tr {
    ($ru:literal, $en:literal $(, $arg:expr)* $(,)?) => {
        match $crate::language::Language::current() {
            $crate::language::Language::Ru => format!($ru $(, $arg)*),
            $crate::language::Language::En => format!($en $(, $arg)*),
        }
    };
}
pub(crate) use tr;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_system() {
        let pick = |locales: &[&str]| {
            Language::first_known(locales.iter().map(|locale| (*locale).to_owned()))
        };
        assert_eq!(pick(&["ru-KZ", "en-US"]), Language::Ru);
        assert_eq!(pick(&["kk", "en-US", "ru"]), Language::En);
        assert_eq!(pick(&["kk-KZ", "ru-RU"]), Language::Ru);
        assert_eq!(pick(&["de-DE"]), Language::En);
        assert_eq!(pick(&[]), Language::En);
    }
}

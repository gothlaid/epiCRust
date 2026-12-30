use serde::{Deserialize, Serialize};

use super::background;
use crate::{
    error::{Error, Result},
    language::tr,
};

pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Theme {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub colors: ThemeColors,
    /// Colour stops of the background gradient; empty for a flat background.
    #[serde(default)]
    pub gradient: Vec<String>,
    #[serde(default)]
    pub background: Background,
    /// 0.0 to 1.0.
    pub card_opacity: f64,
    /// Pixels.
    pub bg_blur: f64,
    /// Pixels.
    pub radius: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemeColors {
    pub bg_base: String,
    pub bg_surface: String,
    pub bg_elevated: String,
    pub text_primary: String,
    pub text_muted: String,
    pub accent: String,
    pub accent_hover: String,
    pub border_color: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Background {
    #[default]
    None,
    Url {
        url: String,
    },
    /// Name of a file in the `backgrounds` folder.
    File {
        file: String,
    },
}

/// Ends up in a style sheet, where a line break could start new rules.
fn is_image_address(url: &str) -> bool {
    url.starts_with("https://") && !url.contains(|c: char| c.is_control() || c.is_whitespace())
}

impl Theme {
    /// Themes are shared between users, so nothing in them is trusted: the
    /// values end up in a style sheet and in file paths.
    pub fn validate(&self) -> Result<()> {
        let fail = |message: String| Err(Error::InvalidTheme(message));

        if self.schema_version != SCHEMA_VERSION {
            return fail(tr!(
                "неподдерживаемая версия формата",
                "unsupported format version"
            ));
        }
        if self.name.trim().is_empty() || self.name.chars().count() > 60 {
            return fail(tr!(
                "название должно содержать от 1 до 60 символов",
                "the name must be 1 to 60 characters long"
            ));
        }
        if self.id.is_empty() || self.id.len() > 60 {
            return fail(tr!("неверный идентификатор", "invalid identifier"));
        }

        let c = &self.colors;
        let colors = [
            &c.bg_base,
            &c.bg_surface,
            &c.bg_elevated,
            &c.text_primary,
            &c.text_muted,
            &c.accent,
            &c.accent_hover,
            &c.border_color,
        ];
        if !colors.into_iter().chain(&self.gradient).all(|c| is_hex(c)) {
            return fail(tr!(
                "цвета должны быть в формате #rrggbb",
                "colors must look like #rrggbb"
            ));
        }
        if self.gradient.len() == 1 || self.gradient.len() > 5 {
            return fail(tr!(
                "в градиенте должно быть от 2 до 5 цветов",
                "a gradient must have 2 to 5 colors"
            ));
        }

        if !(0.0..=1.0).contains(&self.card_opacity) {
            return fail(tr!(
                "прозрачность карточек вне диапазона 0–1",
                "card opacity is outside 0–1"
            ));
        }
        if !(0.0..=60.0).contains(&self.bg_blur) {
            return fail(tr!("размытие вне диапазона 0–60", "blur is outside 0–60"));
        }
        if !(0.0..=32.0).contains(&self.radius) {
            return fail(tr!(
                "скругление вне диапазона 0–32",
                "corner radius is outside 0–32"
            ));
        }

        match &self.background {
            Background::Url { url } if !is_image_address(url) => fail(tr!(
                "адрес фона должен начинаться с https://",
                "the background address must start with https://"
            )),
            Background::File { file } if !background::is_valid_name(file) => fail(tr!(
                "неверное имя файла фона",
                "invalid background file name"
            )),
            _ => Ok(()),
        }
    }
}

fn is_hex(value: &str) -> bool {
    value.len() == 7
        && value.starts_with('#')
        && value.bytes().skip(1).all(|b| b.is_ascii_hexdigit())
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn sample() -> Theme {
        let color = || "#112233".to_owned();
        Theme {
            schema_version: SCHEMA_VERSION,
            id: "custom".into(),
            name: "Моя тема".into(),
            colors: ThemeColors {
                bg_base: color(),
                bg_surface: color(),
                bg_elevated: color(),
                text_primary: color(),
                text_muted: color(),
                accent: color(),
                accent_hover: color(),
                border_color: color(),
            },
            gradient: vec![],
            background: Background::None,
            card_opacity: 0.9,
            bg_blur: 8.0,
            radius: 10.0,
        }
    }

    #[test]
    fn accepts_a_valid_theme() {
        sample().validate().unwrap();
    }

    #[test]
    fn rejects_unsafe_values() {
        let mut css = sample();
        css.colors.accent = "red;} body{display:none".into();
        assert!(css.validate().is_err());

        let mut opacity = sample();
        opacity.card_opacity = 4.0;
        assert!(opacity.validate().is_err());

        let mut traversal = sample();
        traversal.background = Background::File {
            file: "../settings.png".into(),
        };
        assert!(traversal.validate().is_err());

        let mut insecure = sample();
        insecure.background = Background::Url {
            url: "file:///etc/passwd".into(),
        };
        assert!(insecure.validate().is_err());
        insecure.background = Background::Url {
            url: "https://example.com/a\r); } * { display: none".into(),
        };
        assert!(insecure.validate().is_err());
    }
}

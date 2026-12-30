use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use serde::{Deserialize, Serialize};

use crate::{
    error::{Error, Result},
    language::tr,
};

const MAX_NAME_CHARS: usize = 32;
const MAX_AVATAR_BYTES: usize = 1024 * 1024;
const AVATAR_PREFIX: &str = "data:image/png;base64,";

/// The local profile. Nothing here leaves the computer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    /// A PNG data URL made by the avatar editor.
    pub avatar: Option<String>,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            name: tr!("Игрок", "Player"),
            avatar: None,
        }
    }
}

impl Profile {
    pub fn validate(&self) -> Result<()> {
        let length = self.name.trim().chars().count();
        if length == 0 || length > MAX_NAME_CHARS {
            return Err(Error::InvalidProfile(tr!(
                "имя должно содержать от 1 до {MAX_NAME_CHARS} символов",
                "the name must be 1 to {MAX_NAME_CHARS} characters long"
            )));
        }
        let Some(avatar) = &self.avatar else {
            return Ok(());
        };
        let bytes = avatar
            .strip_prefix(AVATAR_PREFIX)
            .and_then(|data| BASE64.decode(data).ok())
            .filter(|bytes| bytes.starts_with(b"\x89PNG\r\n\x1a\n"))
            .ok_or_else(|| {
                Error::InvalidImage(tr!(
                    "аватарка должна быть в формате PNG",
                    "the avatar must be a PNG picture"
                ))
            })?;
        if bytes.len() > MAX_AVATAR_BYTES {
            return Err(Error::InvalidImage(tr!(
                "аватарка больше 1 МБ",
                "the avatar is larger than 1 MB"
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_name_and_avatar() {
        let mut profile = Profile::default();
        profile.validate().unwrap();

        profile.avatar = Some(format!(
            "{AVATAR_PREFIX}{}",
            BASE64.encode(b"\x89PNG\r\n\x1a\ndata")
        ));
        profile.validate().unwrap();

        profile.avatar = Some("https://example.com/a.png".into());
        assert!(profile.validate().is_err());

        profile.avatar = None;
        profile.name = "  ".into();
        assert!(profile.validate().is_err());
    }
}

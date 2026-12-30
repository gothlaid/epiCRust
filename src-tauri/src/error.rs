use serde::{Serialize, Serializer};

use crate::language::tr;

pub type Result<T> = std::result::Result<T, Error>;

/// Messages are shown to the user as is, so they are in the UI language.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{what}: {0}", what = tr!("Ошибка чтения или записи файла", "Couldn’t read or write a file"))]
    Io(#[from] std::io::Error),
    #[error("{what}: {0}", what = tr!("Не удалось разобрать JSON", "Couldn’t read the JSON"))]
    Json(#[from] serde_json::Error),
    #[error("{what}: {0}", what = tr!("Некорректная тема", "Invalid theme"))]
    InvalidTheme(String),
    #[error("{what}: {0}", what = tr!("Некорректное изображение", "Invalid picture"))]
    InvalidImage(String),
    #[error("{what}: {0}", what = tr!("Некорректный профиль", "Invalid profile"))]
    InvalidProfile(String),
    #[error("{what}: {0}", what = tr!("Не удалось изменить окно", "Couldn’t change the window"))]
    Window(#[from] tauri::Error),
    #[error("Epic Games: {0}")]
    Epic(String),
    #[error("{what}: {0}", what = tr!("Не удалось открыть браузер", "Couldn’t open the browser"))]
    Browser(#[from] tauri_plugin_opener::Error),
    #[error("{what}: {0}", what = tr!("Игра не найдена", "Game not found"))]
    GameNotFound(String),
    #[error("{0}")]
    NotSupported(String),
}

// Tauri needs command errors to be serialisable; the frontend gets the message.
impl Serialize for Error {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

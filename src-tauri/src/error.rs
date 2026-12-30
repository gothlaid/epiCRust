use serde::{Serialize, Serializer};

pub type Result<T> = std::result::Result<T, Error>;

/// Messages are shown to the user as is, so they are in the UI language.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Ошибка чтения или записи файла: {0}")]
    Io(#[from] std::io::Error),
    #[error("Не удалось разобрать JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Некорректная тема: {0}")]
    InvalidTheme(String),
    #[error("Некорректное изображение: {0}")]
    InvalidImage(String),
    #[error("Некорректный профиль: {0}")]
    InvalidProfile(String),
    #[error("Не удалось изменить окно: {0}")]
    Window(#[from] tauri::Error),
    #[error("Магазин Epic не отвечает. Проверьте интернет и попробуйте ещё раз ({0})")]
    Store(#[from] reqwest::Error),
    #[error("Epic Games: {0}")]
    Epic(String),
    #[error("Не удалось открыть браузер: {0}")]
    Browser(#[from] tauri_plugin_opener::Error),
    #[error("Игра не найдена: {0}")]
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

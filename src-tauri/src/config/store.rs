use std::{
    fs::{self, File},
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};

use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use serde::{de::DeserializeOwned, Deserialize, Serialize};

use super::{
    background,
    profile::Profile,
    theme::{Background, Theme},
};
use crate::{
    error::{Error, Result},
    language::Language,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Preferences {
    #[serde(default = "Language::before_choice")]
    pub language: Language,
    pub default_filter: LibraryFilter,
    pub default_sort: LibrarySort,
    pub reduce_motion: bool,
    pub custom_css_enabled: bool,
    /// Lets the desktop show through the whole window.
    pub glass_window: bool,
    /// How strongly the theme colour covers the desktop, in percent.
    pub glass_tint: u8,
    /// Where new games are installed; the default folder if not set.
    pub games_dir: Option<PathBuf>,
    /// Syncs saves with Epic's cloud before and after a game.
    pub sync_saves: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            language: Language::system(),
            default_filter: LibraryFilter::All,
            default_sort: LibrarySort::Title,
            reduce_motion: false,
            custom_css_enabled: true,
            glass_window: false,
            glass_tint: 65,
            games_dir: None,
            sync_saves: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LibraryFilter {
    All,
    Installed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LibrarySort {
    Title,
    Playtime,
}

/// Everything the frontend needs at startup.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub preferences: Preferences,
    pub profile: Profile,
    /// `None` until the user changes the theme; the frontend has the presets.
    pub theme: Option<Theme>,
    pub custom_css: String,
    pub backgrounds_dir: PathBuf,
    pub default_games_dir: PathBuf,
}

/// An exported theme: the theme itself plus its local background image, so
/// the file works on another computer.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ThemeFile {
    #[serde(flatten)]
    theme: Theme,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    background_data: Option<String>,
}

pub struct ConfigStore {
    dir: PathBuf,
}

impl ConfigStore {
    pub fn open(dir: PathBuf) -> Result<Self> {
        let store = Self { dir };
        fs::create_dir_all(store.backgrounds_dir())?;
        // Replaced images are removed here rather than on save, when an older
        // pending save could still refer to them.
        if let Some(theme) = store.theme()? {
            let keep = match &theme.background {
                Background::File { file } => Some(file.as_str()),
                _ => None,
            };
            background::prune(&store.backgrounds_dir(), keep);
        }
        Ok(store)
    }

    pub fn settings(&self) -> Result<Settings> {
        Ok(Settings {
            preferences: self.preferences()?,
            profile: read_json(&self.dir.join("profile.json"))?.unwrap_or_default(),
            theme: self.theme()?,
            custom_css: read_optional(&self.dir.join("custom.css"))?
                .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
                .unwrap_or_default(),
            backgrounds_dir: self.backgrounds_dir(),
            default_games_dir: default_games_dir(),
        })
    }

    pub fn preferences(&self) -> Result<Preferences> {
        Ok(read_json(&self.dir.join("settings.json"))?.unwrap_or_default())
    }

    pub fn games_dir(&self) -> Result<PathBuf> {
        Ok(self
            .preferences()?
            .games_dir
            .unwrap_or_else(default_games_dir))
    }

    pub fn save_preferences(&self, preferences: &Preferences) -> Result<()> {
        write_json(&self.dir.join("settings.json"), preferences)
    }

    pub fn save_profile(&self, profile: &Profile) -> Result<()> {
        profile.validate()?;
        write_json(&self.dir.join("profile.json"), profile)
    }

    pub fn save_theme(&self, theme: &Theme) -> Result<()> {
        theme.validate()?;
        write_json(&self.dir.join("theme.json"), theme)
    }

    pub fn save_custom_css(&self, css: &str) -> Result<()> {
        write_atomic(&self.dir.join("custom.css"), css.as_bytes())
    }

    /// Copies an image into the config folder and returns its file name.
    pub fn add_background(&self, source: &Path) -> Result<String> {
        background::save(&self.backgrounds_dir(), &background::read(source)?)
    }

    pub fn export_theme(&self, theme: Theme, target: &Path) -> Result<()> {
        theme.validate()?;
        let background_data = match &theme.background {
            Background::File { file } => {
                let bytes = background::read(&self.backgrounds_dir().join(file))?;
                Some(BASE64.encode(bytes))
            }
            _ => None,
        };
        let file = ThemeFile {
            theme,
            background_data,
        };
        write_json(target, &file)
    }

    /// Reads a theme file. The caller decides whether to make it active.
    pub fn import_theme(&self, source: &Path) -> Result<Theme> {
        let ThemeFile {
            mut theme,
            background_data,
        } = serde_json::from_slice(&fs::read(source)?)?;
        theme.validate()?;
        if matches!(theme.background, Background::File { .. }) {
            theme.background = match background_data {
                Some(data) => {
                    let bytes = BASE64
                        .decode(data)
                        .map_err(|e| Error::InvalidImage(e.to_string()))?;
                    Background::File {
                        file: background::save(&self.backgrounds_dir(), &bytes)?,
                    }
                }
                None => Background::None,
            };
        }
        Ok(theme)
    }

    fn backgrounds_dir(&self) -> PathBuf {
        self.dir.join("backgrounds")
    }

    fn theme(&self) -> Result<Option<Theme>> {
        let theme: Option<Theme> = read_json(&self.dir.join("theme.json"))?;
        Ok(theme.filter(|theme| theme.validate().is_ok()))
    }
}

fn read_optional(path: &Path) -> Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

/// A damaged file is set aside as `*.json.bak`, so the app still starts and
/// the user can recover the contents.
fn read_json<T: DeserializeOwned>(path: &Path) -> Result<Option<T>> {
    let Some(bytes) = read_optional(path)? else {
        return Ok(None);
    };
    match serde_json::from_slice(&bytes) {
        Ok(value) => Ok(Some(value)),
        Err(error) => {
            eprintln!("{} is damaged: {error}", path.display());
            fs::rename(path, path.with_extension("json.bak"))?;
            Ok(None)
        }
    }
}

fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    write_atomic(path, &serde_json::to_vec_pretty(value)?)
}

fn default_games_dir() -> PathBuf {
    std::env::home_dir().unwrap_or_default().join("Games")
}

/// Writes to a temporary file first, so a crash cannot leave half a file.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tmp");
    let mut file = File::create(&temporary)?;
    file.write_all(bytes)?;
    // Otherwise a power cut may leave an empty file under the final name.
    file.sync_all()?;
    drop(file);
    fs::rename(&temporary, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::theme::tests::sample;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\nnot a real picture";

    #[test]
    fn settings_survive_restart() {
        let dir = tempfile::tempdir().unwrap();
        let store = ConfigStore::open(dir.path().into()).unwrap();
        assert!(store.settings().unwrap().theme.is_none());

        let preferences = Preferences {
            reduce_motion: true,
            ..Preferences::default()
        };
        store.save_preferences(&preferences).unwrap();
        let profile = Profile {
            name: "Тест".into(),
            avatar: None,
        };
        store.save_profile(&profile).unwrap();
        store.save_theme(&sample()).unwrap();
        store.save_custom_css(".ec-card { border: 0 }").unwrap();

        let settings = ConfigStore::open(dir.path().into())
            .unwrap()
            .settings()
            .unwrap();
        assert_eq!(settings.preferences, preferences);
        assert_eq!(settings.profile, profile);
        assert_eq!(settings.theme, Some(sample()));
        assert_eq!(settings.custom_css, ".ec-card { border: 0 }");
    }

    #[test]
    fn older_settings_stay_russian() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("settings.json"), r#"{"glassTint": 40}"#).unwrap();
        let store = ConfigStore::open(dir.path().into()).unwrap();
        let preferences = store.preferences().unwrap();
        assert_eq!(preferences.language, Language::Ru);
        assert_eq!(preferences.glass_tint, 40);
    }

    #[test]
    fn damaged_theme_is_set_aside() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("theme.json"), "{ oops").unwrap();
        let store = ConfigStore::open(dir.path().into()).unwrap();
        assert!(store.settings().unwrap().theme.is_none());
        assert!(dir.path().join("theme.json.bak").exists());
    }

    #[test]
    fn exported_theme_carries_its_image() {
        let (first, second) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let picture = first.path().join("picture.png");
        let exported = first.path().join("exported.json");
        fs::write(&picture, PNG).unwrap();

        let store = ConfigStore::open(first.path().join("config")).unwrap();
        let mut theme = sample();
        theme.background = Background::File {
            file: store.add_background(&picture).unwrap(),
        };
        store.export_theme(theme, &exported).unwrap();

        let other = ConfigStore::open(second.path().into()).unwrap();
        let imported = other.import_theme(&exported).unwrap();
        let Background::File { file } = &imported.background else {
            panic!("the image was lost");
        };
        assert_eq!(fs::read(other.backgrounds_dir().join(file)).unwrap(), PNG);
    }

    #[test]
    fn unused_images_are_removed_on_start() {
        let dir = tempfile::tempdir().unwrap();
        let picture = dir.path().join("picture.png");
        fs::write(&picture, PNG).unwrap();
        let store = ConfigStore::open(dir.path().into()).unwrap();
        let old = store.add_background(&picture).unwrap();
        store.save_theme(&sample()).unwrap();

        ConfigStore::open(dir.path().into()).unwrap();
        assert!(!store.backgrounds_dir().join(old).exists());
        assert!(picture.exists());
    }

    #[test]
    fn non_images_are_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("notes.png");
        fs::write(&file, "plain text").unwrap();
        let store = ConfigStore::open(dir.path().into()).unwrap();
        assert!(store.add_background(&file).is_err());
    }
}

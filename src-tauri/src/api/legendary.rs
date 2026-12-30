//! Client on top of legendary, which is bundled with the app and run as a
//! separate program: <https://github.com/legendary-gl/legendary>.

use std::{
    collections::HashMap,
    fs,
    path::PathBuf,
    process::{Command, Stdio},
    sync::Mutex,
};

use serde::Deserialize;

use super::{installed, EpicClient};
use crate::{
    error::{Error, Result},
    library::{Game, InstallStatus},
};

pub struct LegendaryClient {
    program: PathBuf,
    /// legendary keeps the session and its cache here. A folder of our own
    /// keeps the app apart from a legendary the user may have installed.
    config_dir: PathBuf,
    /// legendary is not meant to run several times at once.
    lock: Mutex<()>,
}

impl LegendaryClient {
    pub fn new(config_dir: PathBuf) -> Result<Self> {
        // Tauri puts bundled programs next to the app's executable.
        let program = std::env::current_exe()?
            .with_file_name(format!("legendary{}", std::env::consts::EXE_SUFFIX));
        Ok(Self {
            program,
            config_dir,
            lock: Mutex::new(()),
        })
    }

    fn run(&self, args: &[&str]) -> Result<Vec<u8>> {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let mut command = Command::new(&self.program);
        command
            .args(args)
            .env("LEGENDARY_CONFIG_PATH", &self.config_dir)
            .stdin(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        let output = command
            .output()
            .map_err(|e| Error::Epic(format!("не удалось запустить legendary ({e})")))?;
        if output.status.success() {
            Ok(output.stdout)
        } else {
            Err(Error::Epic(last_error(&output.stderr)))
        }
    }
}

impl EpicClient for LegendaryClient {
    fn account(&self) -> Option<String> {
        // Reading the file is instant, while starting legendary takes seconds.
        let user: User =
            serde_json::from_slice(&fs::read(self.config_dir.join("user.json")).ok()?).ok()?;
        Some(user.display_name)
    }

    fn login(&self, code: &str) -> Result<String> {
        let code = extract_code(code).ok_or_else(|| {
            Error::Epic("это не похоже на код входа, скопируйте весь текст страницы".to_owned())
        })?;
        self.run(&["auth", "--code", &code])?;
        // legendary reports success even when Epic rejects the code.
        self.account().ok_or_else(|| {
            Error::Epic("код не подошёл или устарел, получите новый и попробуйте ещё раз".into())
        })
    }

    fn logout(&self) -> Result<()> {
        self.run(&["auth", "--delete"]).map(drop)
    }

    fn fetch_library(&self) -> Result<Vec<Game>> {
        if self.account().is_none() {
            return Err(Error::Epic("сначала войдите в аккаунт".to_owned()));
        }
        // --third-party adds games that run through EA or Ubisoft launchers.
        let output = self.run(&["list", "--third-party", "--json"])?;
        parse_library(&output, &installed::sizes_mb())
    }

    fn launch(&self, game: &Game) -> Result<()> {
        Err(Error::NotSupported(format!(
            "Запуск из epiCRust ещё не готов. Пока открывайте «{}» через Epic Games Launcher.",
            game.title
        )))
    }
}

#[derive(Deserialize)]
struct User {
    #[serde(rename = "displayName")]
    display_name: String,
}

#[derive(Deserialize)]
struct ListedGame {
    app_name: String,
    app_title: String,
    #[serde(default)]
    metadata: Option<Metadata>,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Metadata {
    developer: Option<String>,
    description: Option<String>,
    key_images: Option<Vec<KeyImage>>,
}

#[derive(Deserialize)]
struct KeyImage {
    #[serde(rename = "type")]
    kind: String,
    url: String,
}

fn parse_library(json: &[u8], installed_mb: &HashMap<String, u32>) -> Result<Vec<Game>> {
    let listed: Vec<ListedGame> = serde_json::from_slice(json)?;
    Ok(listed
        .into_iter()
        .map(|game| {
            let metadata = game.metadata.unwrap_or_default();
            let size_mb = installed_mb.get(&game.app_name).copied();
            Game {
                status: if size_mb.is_some() {
                    InstallStatus::Installed
                } else {
                    InstallStatus::NotInstalled
                },
                size_mb,
                cover: cover(metadata.key_images.as_deref().unwrap_or_default()),
                // Epic often repeats the title instead of a description.
                description: metadata
                    .description
                    .filter(|text| *text != game.app_title)
                    .unwrap_or_default(),
                developer: metadata.developer.unwrap_or_default(),
                genres: Vec::new(),
                playtime_minutes: None,
                id: game.app_name,
                title: game.app_title,
            }
        })
        .collect())
}

/// The portrait cover, scaled down by Epic's image server.
fn cover(images: &[KeyImage]) -> Option<String> {
    let image = ["DieselGameBoxTall", "OfferImageTall", "DieselGameBox"]
        .iter()
        .find_map(|kind| images.iter().find(|image| image.kind == *kind))?;
    let url = image.url.replacen("http://", "https://", 1);
    let separator = if url.contains('?') { '&' } else { '?' };
    Some(format!("{url}{separator}w=480&h=640&resize=1"))
}

/// Accepts the whole JSON page or only the code. The result is safe to pass
/// as an argument, because it cannot start with a dash.
fn extract_code(text: &str) -> Option<String> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Page {
        authorization_code: String,
    }
    let text = text.trim();
    let code = match serde_json::from_str::<Page>(text) {
        Ok(page) => page.authorization_code,
        Err(_) => text.trim_matches('"').to_owned(),
    };
    let valid = code.len() >= 16 && code.bytes().all(|b| b.is_ascii_alphanumeric());
    valid.then_some(code)
}

/// The last error legendary logged, without the `[cli] ERROR:` prefix.
fn last_error(stderr: &[u8]) -> String {
    let log = String::from_utf8_lossy(stderr);
    // After a crash the last line is from the packager and says nothing, the
    // one before it is the exception.
    let mut lines = log
        .lines()
        .rev()
        .filter(|line| !line.trim().is_empty() && !line.starts_with("[PYI-"));
    let line = lines
        .clone()
        .find(|line| line.contains("ERROR:") || line.contains("CRITICAL:"))
        .or_else(|| lines.next())
        .unwrap_or("legendary завершилась с ошибкой");
    line.split_once("ERROR: ")
        .or_else(|| line.split_once("CRITICAL: "))
        .map_or(line, |(_, message)| message)
        .trim()
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_game_list() {
        let json = br#"[
            {"app_name": "Fir", "app_title": "Fir Tree", "asset_infos": {}, "dlcs": [],
             "metadata": {"developer": "Studio", "description": "Fir Tree", "keyImages": [
                {"type": "Thumbnail", "url": "https://cdn/t.jpg"},
                {"type": "DieselGameBoxTall", "url": "http://cdn/tall.jpg"}]}},
            {"app_name": "Oak", "app_title": "Oak", "metadata": null}
        ]"#;
        let installed = HashMap::from([("Fir".to_owned(), 1500)]);
        let games = parse_library(json, &installed).unwrap();

        assert_eq!(games[0].status, InstallStatus::Installed);
        assert_eq!(games[0].size_mb, Some(1500));
        assert_eq!(games[0].description, "");
        assert_eq!(
            games[0].cover.as_deref(),
            Some("https://cdn/tall.jpg?w=480&h=640&resize=1")
        );
        assert_eq!(games[1].status, InstallStatus::NotInstalled);
        assert_eq!(games[1].cover, None);
    }

    #[test]
    fn accepts_a_code_or_the_whole_page() {
        let code = "0123456789abcdef0123456789abcdef";
        let page = format!(r#" {{"redirectUrl":"x","authorizationCode":"{code}","sid":null}} "#);
        assert_eq!(extract_code(&page).as_deref(), Some(code));
        assert_eq!(extract_code(&format!("\"{code}\"")).as_deref(), Some(code));
        assert_eq!(extract_code("--delete"), None);
        assert_eq!(
            extract_code(r#"{"authorizationCode":null,"redirectUrl":"x"}"#),
            None
        );
    }

    #[test]
    fn finds_the_error_in_the_log() {
        let log = b"[cli] INFO: Logging in...\n[cli] ERROR: Login failed, cannot continue!\n[cli] INFO: bye\n";
        assert_eq!(last_error(log), "Login failed, cannot continue!");

        let crash = b"Traceback (most recent call last):\nValueError: No saved credentials\n[PYI-1:ERROR] Failed to execute script\n";
        assert_eq!(last_error(crash), "ValueError: No saved credentials");
    }
}

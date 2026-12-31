//! Client on top of legendary, which is bundled with the app and run as a
//! separate program: <https://github.com/legendary-gl/legendary>.

use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs::{self, File},
    io::{BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, RecvTimeoutError, Sender},
    },
    thread,
    time::Duration,
};

use serde::Deserialize;

use super::{
    install_log::{self, Line},
    installed::{self, megabytes, Installation},
    process::{hide_console, ProcessGroup},
    save_log, Activation, EpicClient, GameSize, InstallOutcome, InstallStep, Partner, SaveSide,
    SaveState, WaitForExit,
};
use crate::{
    error::{Error, Result},
    language::tr,
    library::{Dlc, Game, InstallStatus},
};

pub struct LegendaryClient {
    program: PathBuf,
    /// legendary keeps the session and its cache here. A folder of our own
    /// keeps the app apart from a legendary the user may have installed.
    config_dir: PathBuf,
}

/// Lines of the log kept to explain a failure.
const LOG_TAIL: usize = 40;

impl LegendaryClient {
    pub fn new(config_dir: PathBuf) -> Result<Self> {
        // Tauri puts bundled programs next to the app's executable.
        let program = std::env::current_exe()?
            .with_file_name(format!("legendary{}", std::env::consts::EXE_SUFFIX));
        Ok(Self {
            program,
            config_dir,
        })
    }

    /// legendary itself guards its files, so a game can be started while
    /// another one is being downloaded.
    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(&self.program);
        command
            .args(args)
            .env("LEGENDARY_CONFIG_PATH", &self.config_dir)
            .stdin(Stdio::null());
        command
    }

    fn run(&self, args: &[&str]) -> Result<Vec<u8>> {
        self.run_logged(args).map(|(output, _)| output)
    }

    /// Also returns the log, for commands that only report there.
    fn run_logged(&self, args: &[&str]) -> Result<(Vec<u8>, String)> {
        let mut command = self.command(args);
        hide_console(&mut command);
        let output = command.output().map_err(cannot_start)?;
        let log = String::from_utf8_lossy(&output.stderr).into_owned();
        if output.status.success() {
            Ok((output.stdout, log))
        } else {
            Err(Error::Epic(last_error(&log)))
        }
    }

    /// Adds a game of the official launcher to legendary's list, which is all
    /// that legendary works with. Reads the files and does not change them.
    fn adopt(&self, id: &str) -> Result<()> {
        let record = self.record(id);
        if let Some(external) = installed::by_epic().remove(id) {
            if record
                .as_ref()
                .is_none_or(|game| game.path != external.path)
            {
                if record.is_some() {
                    self.forget(id)?;
                }
                let path = external.path.to_string_lossy();
                self.run(&["-y", "import", "--skip-dlcs", id, &path])?;
            }
        }
        match self.record(id) {
            Some(_) => Ok(()),
            None => Err(Error::Epic(tr!(
                "игра не установлена",
                "the game is not installed"
            ))),
        }
    }

    fn user(&self) -> Option<User> {
        serde_json::from_slice(&fs::read(self.config_dir.join("user.json")).ok()?).ok()
    }

    fn record(&self, id: &str) -> Option<Installation> {
        installed::by_legendary(&self.config_dir).remove(id)
    }

    /// Removes a game from legendary's list without touching its files.
    fn forget(&self, id: &str) -> Result<()> {
        self.run(&["-y", "uninstall", "--keep-files", "--skip-uninstaller", id])
            .map(drop)
    }

    /// Runs one installation. legendary reports success in many cases that
    /// are not, so the caller has to check its list afterwards.
    fn run_install(
        &self,
        id: &str,
        folder: &Path,
        stop: &AtomicBool,
        report: &mut dyn FnMut(InstallStep),
    ) -> Result<InstallOutcome> {
        let (Some(parent), Some(name)) = (folder.parent(), folder.file_name()) else {
            return Err(Error::NotSupported(tr!(
                "Игру нельзя установить в корень диска",
                "A game can’t be installed into the root of a drive"
            )));
        };
        let mut command = self.command(&["install", id, "--skip-dlcs", "--skip-sdl"]);
        command
            .arg("--base-path")
            .arg(parent)
            .arg("--game-folder")
            .arg(name)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut process = ProcessGroup::spawn(command).map_err(cannot_start)?;

        // Agrees to every question. Unlike the --yes option, this also runs
        // the installers of components the game needs, such as DirectX.
        if let Some(mut stdin) = process.child.stdin.take() {
            let _ = stdin.write_all(&b"y\n".repeat(16));
        }
        let (sender, lines) = mpsc::channel();
        if let Some(stdout) = process.child.stdout.take() {
            send_lines(stdout, sender.clone());
        }
        if let Some(stderr) = process.child.stderr.take() {
            send_lines(stderr, sender);
        }

        let mut log = VecDeque::new();
        let mut size_known = false;
        let mut downloaded = false;
        let mut refused = None;
        loop {
            if stop.load(Ordering::Relaxed) && !downloaded {
                process.stop();
                return Ok(InstallOutcome::Stopped);
            }
            let line = match lines.recv_timeout(Duration::from_millis(100)) {
                Ok(line) => line,
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => break,
            };
            match install_log::parse(&line) {
                Line::DownloadSize(mb) => {
                    size_known = true;
                    report(InstallStep::Size(mb));
                }
                Line::Progress {
                    fraction,
                    eta_seconds,
                } => report(InstallStep::Progress {
                    fraction,
                    eta_seconds,
                }),
                Line::Speed(mb) => report(InstallStep::Speed(mb)),
                Line::Downloaded => {
                    downloaded = true;
                    report(InstallStep::Finishing);
                }
                Line::WriteFailed(file) => {
                    process.stop();
                    return Err(Error::Epic(tr!(
                        "не удалось записать файл {file}. Проверьте место на диске и антивирус",
                        "couldn’t write the file {file}. Check your disk space and antivirus"
                    )));
                }
                Line::Refused(reason) => refused = Some(reason),
                Line::Other => {}
            }
            if log.len() == LOG_TAIL {
                log.pop_front();
            }
            log.push_back(line);
        }

        let status = process.wait()?;
        if let Some(reason) = refused {
            return Err(Error::Epic(reason));
        }
        if !status.success() {
            return Err(Error::Epic(last_error(
                log.make_contiguous().join("\n").as_str(),
            )));
        }
        if size_known && !downloaded {
            return Err(Error::Epic(tr!(
                "загрузка прервалась",
                "the download was interrupted"
            )));
        }
        Ok(InstallOutcome::Installed)
    }
}

fn cannot_start(error: std::io::Error) -> Error {
    Error::Epic(tr!(
        "не удалось запустить legendary ({error})",
        "couldn’t start legendary ({error})"
    ))
}

fn send_lines(source: impl Read + Send + 'static, sender: Sender<String>) {
    thread::spawn(move || {
        let mut reader = BufReader::new(source);
        let mut line = Vec::new();
        while matches!(reader.read_until(b'\n', &mut line), Ok(read) if read > 0) {
            if sender
                .send(String::from_utf8_lossy(&line).trim_end().to_owned())
                .is_err()
            {
                break;
            }
            line.clear();
        }
    });
}

impl EpicClient for LegendaryClient {
    fn account(&self) -> Option<String> {
        // Reading the file is instant, while starting legendary takes seconds.
        self.user().map(|user| user.display_name)
    }

    fn login(&self, code: &str) -> Result<String> {
        let code = extract_code(code).ok_or_else(|| {
            Error::Epic(tr!(
                "это не похоже на код входа, скопируйте весь текст страницы",
                "this doesn’t look like a sign-in code, copy all the text of the page"
            ))
        })?;
        self.run(&["auth", "--code", &code])?;
        // legendary reports success even when Epic rejects the code.
        self.account().ok_or_else(|| {
            Error::Epic(tr!(
                "код не подошёл или устарел, получите новый и попробуйте ещё раз",
                "the code is wrong or has expired, get a new one and try again"
            ))
        })
    }

    fn logout(&self) -> Result<()> {
        self.run(&["auth", "--delete"]).map(drop)
    }

    fn web_login_code(&self) -> Result<String> {
        #[derive(Deserialize)]
        struct Token {
            code: String,
        }
        let token: Token = serde_json::from_slice(&self.run(&["get-token", "--json"])?)?;
        Ok(token.code)
    }

    fn fetch_library(&self) -> Result<Vec<Game>> {
        if self.account().is_none() {
            return Err(Error::Epic(tr!(
                "сначала войдите в аккаунт",
                "sign in to your account first"
            )));
        }
        // --third-party adds games that run through EA or Ubisoft launchers.
        let output = self.run(&["list", "--third-party", "--json"])?;
        parse_library(&output)
    }

    fn installed(&self) -> HashMap<String, Installation> {
        let mut games = installed::by_legendary(&self.config_dir);
        games.extend(installed::by_epic());
        games.retain(|_, game| game.path.exists());
        games
    }

    fn size(&self, id: &str) -> Result<GameSize> {
        #[derive(Deserialize)]
        struct Info {
            manifest: Option<Size>,
        }
        #[derive(Deserialize)]
        struct Size {
            download_size: u64,
            disk_size: u64,
        }
        let info: Info = serde_json::from_slice(&self.run(&["info", id, "--json"])?)?;
        let size = info.manifest.ok_or_else(|| {
            Error::Epic(tr!(
                "размер игры неизвестен",
                "the size of the game is unknown"
            ))
        })?;
        Ok(GameSize {
            download_mb: megabytes(size.download_size),
            disk_mb: megabytes(size.disk_size),
        })
    }

    fn install(
        &self,
        id: &str,
        folder: &Path,
        stop: &AtomicBool,
        report: &mut dyn FnMut(InstallStep),
    ) -> Result<InstallOutcome> {
        let mut before = self.record(id);
        if before.as_ref().is_some_and(|game| !game.path.exists()) {
            // Otherwise legendary would install to the old place.
            self.forget(id)?;
            before = None;
        }
        let result = self.run_install(id, folder, stop, report);
        let after = self.record(id);
        match result {
            Ok(InstallOutcome::Installed) if after.is_none() => Err(Error::Epic(tr!(
                "игра не установилась, попробуйте ещё раз",
                "the game was not installed, try again"
            ))),
            Err(error) => {
                // legendary lists a game as installed even if its files are
                // incomplete. Without the record the next try completes them.
                let version = |game: &Installation| game.version.clone();
                if after.is_some() && after.as_ref().map(version) != before.as_ref().map(version) {
                    self.forget(id)?;
                }
                Err(error)
            }
            result => result,
        }
    }

    fn discard_progress(&self, id: &str) {
        let _ = fs::remove_file(self.config_dir.join("tmp").join(format!("{id}.resume")));
    }

    fn dlc_files(&self, id: &str, game: &str) -> Result<Vec<PathBuf>> {
        #[derive(Deserialize)]
        struct Listed {
            filename: PathBuf,
        }
        let files = |id: &str| -> Result<Vec<PathBuf>> {
            let listed: Vec<Listed> =
                serde_json::from_slice(&self.run(&["list-files", id, "--json"])?)?;
            Ok(listed.into_iter().map(|file| file.filename).collect())
        };
        let of_game: HashSet<PathBuf> = files(game)?.into_iter().collect();
        let mut of_dlc = files(id)?;
        of_dlc.retain(|file| !of_game.contains(file));
        Ok(of_dlc)
    }

    fn uninstall(&self, id: &str) -> Result<()> {
        self.run(&["-y", "uninstall", id])?;
        match self.record(id) {
            Some(_) => Err(Error::Epic(tr!(
                "игру не удалось удалить, попробуйте ещё раз",
                "the game couldn’t be uninstalled, try again"
            ))),
            None => Ok(()),
        }
    }

    fn launch(&self, id: &str) -> Result<WaitForExit> {
        self.adopt(id)?;
        // The game may inherit the output, so a pipe could stay open until
        // the user quits it.
        let log_path = self.config_dir.join("launch.log");
        let log = File::create(&log_path)?;
        let mut command = self.command(&["launch", id]);
        command.stdout(Stdio::null()).stderr(log);
        // The game becomes part of the group, which shows when it is closed.
        let mut process = ProcessGroup::spawn_independent(command).map_err(cannot_start)?;
        if process.wait()?.success() {
            return Ok(Box::new(|| process.wait_for_all()));
        }
        let log = fs::read(&log_path)?;
        Err(Error::Epic(last_error(&String::from_utf8_lossy(&log))))
    }

    fn open_in_partner(&self, id: &str, partner: Partner) -> Result<()> {
        let option = match partner {
            Partner::Ea => "--origin",
            Partner::Ubisoft => "--ubisoft",
        };
        let (_, log) = self.run_logged(&["launch", id, option])?;
        // legendary reports success even when it did nothing.
        if log.contains("ERROR:") {
            return Err(Error::Epic(last_error(&log)));
        }
        Ok(())
    }

    fn activate_ubisoft(&self) -> Result<Activation> {
        let (_, log) = self.run_logged(&["-y", "activate", "--uplay"])?;
        activation(&log)
    }

    fn check_saves(&self, id: &str) -> Result<SaveState> {
        self.adopt(id)?;
        let user = self.user().ok_or_else(|| {
            Error::Epic(tr!(
                "сначала войдите в аккаунт",
                "sign in to your account first"
            ))
        })?;
        // With both directions off legendary only compares. The first time it
        // also works out the folder and stores it in its list.
        let (_, log) = self.run_logged(&[
            "sync-saves",
            id,
            "--accept-path",
            "--skip-upload",
            "--skip-download",
        ])?;
        let folder = installed::save_folder(&self.config_dir, id);
        match (folder, save_log::cloud_save(&log)) {
            (Some(folder), Some(cloud)) => Ok(SaveState {
                account: user.account_id,
                folder,
                cloud,
            }),
            _ => Err(Error::Epic(tr!(
                "не удалось определить папку сохранений",
                "couldn’t find the saves folder"
            ))),
        }
    }

    fn transfer_saves(&self, id: &str, from: SaveSide) -> Result<()> {
        let (option, is_done): (_, fn(&str) -> bool) = match from {
            SaveSide::Local => ("--force-upload", save_log::is_uploaded),
            SaveSide::Cloud => ("--force-download", save_log::is_downloaded),
        };
        let (_, log) = self.run_logged(&["sync-saves", id, option])?;
        if is_done(&log) {
            Ok(())
        } else {
            Err(Error::Epic(tr!(
                "сохранения не передались полностью, попробуйте ещё раз",
                "the saves were not transferred completely, try again"
            )))
        }
    }
}

#[derive(Deserialize)]
struct User {
    #[serde(rename = "displayName")]
    display_name: String,
    #[serde(default)]
    account_id: String,
}

#[derive(Deserialize)]
struct ListedGame {
    app_name: String,
    app_title: String,
    #[serde(default)]
    metadata: Option<Metadata>,
    /// By platform.
    #[serde(default)]
    asset_infos: HashMap<String, Asset>,
    #[serde(default)]
    dlcs: Vec<ListedGame>,
}

impl ListedGame {
    /// legendary picks the version for the system it runs on.
    fn take_version(&mut self) -> Option<String> {
        let asset = if cfg!(target_os = "macos") {
            self.asset_infos.remove("Mac")
        } else {
            None
        };
        asset
            .or_else(|| self.asset_infos.remove("Windows"))
            .map(|asset| asset.build_version)
    }
}

#[derive(Deserialize)]
struct Asset {
    build_version: String,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Metadata {
    developer: Option<String>,
    description: Option<String>,
    key_images: Option<Vec<KeyImage>>,
    custom_attributes: Option<HashMap<String, Attribute>>,
}

#[derive(Deserialize)]
struct Attribute {
    #[serde(default)]
    value: String,
}

#[derive(Deserialize)]
struct KeyImage {
    #[serde(rename = "type")]
    kind: String,
    url: String,
}

fn parse_library(json: &[u8]) -> Result<Vec<Game>> {
    let listed: Vec<ListedGame> = serde_json::from_slice(json)?;
    Ok(listed
        .into_iter()
        .filter(|game| is_safe_id(&game.app_name))
        .map(|mut game| {
            let version = game.take_version();
            let metadata = game.metadata.unwrap_or_default();
            let mut attributes = metadata.custom_attributes.unwrap_or_default();
            let mut attribute = |name: &str| {
                attributes
                    .remove(name)
                    .map(|attribute| attribute.value)
                    .filter(|value| !value.is_empty())
            };
            Game {
                status: InstallStatus::NotInstalled,
                size_mb: None,
                install_path: None,
                external: false,
                update_available: false,
                version,
                cloud_saves: attribute("CloudSaveFolder").is_some()
                    || cfg!(target_os = "macos") && attribute("CloudSaveFolder_MAC").is_some(),
                store: attribute("ThirdPartyManagedApp")
                    .or_else(|| attribute("ThirdPartyManagedProvider"))
                    .map(|store| match Partner::from_store(&store) {
                        Some(partner) => partner.name().to_owned(),
                        None => store,
                    }),
                folder_name: folder_name(
                    &attribute("FolderName").unwrap_or_else(|| game.app_title.clone()),
                    &game.app_name,
                ),
                cover: cover(metadata.key_images.as_deref().unwrap_or_default()),
                // Epic often repeats the title instead of a description.
                description: metadata
                    .description
                    .filter(|text| *text != game.app_title)
                    .unwrap_or_default(),
                developer: metadata.developer.unwrap_or_default(),
                genres: Vec::new(),
                playtime_minutes: None,
                dlcs: game
                    .dlcs
                    .into_iter()
                    .filter(|dlc| is_safe_id(&dlc.app_name))
                    .map(parse_dlc)
                    .collect(),
                id: game.app_name,
                title: game.app_title,
            }
        })
        .collect())
}

fn parse_dlc(mut dlc: ListedGame) -> Dlc {
    let version = dlc.take_version();
    Dlc {
        id: dlc.app_name,
        title: dlc.app_title,
        installable: version.is_some(),
        version,
        status: InstallStatus::NotInstalled,
        size_mb: None,
        update_available: false,
    }
}

/// Ids become arguments of legendary and names of files.
fn is_safe_id(id: &str) -> bool {
    !id.is_empty()
        && !id.starts_with(['-', '.'])
        && !id.contains(|c: char| c.is_control() || r#"<>:"/\|?*"#.contains(c))
}

/// A name that is a single folder on every system.
fn folder_name(wanted: &str, id: &str) -> String {
    let name: String = wanted
        .chars()
        .filter(|c| !c.is_control() && !r#"<>:"/\|?*"#.contains(*c))
        .collect();
    let name = name.trim_matches(['.', ' ']);
    if name.is_empty() { id } else { name }.to_owned()
}

/// Address of the portrait cover.
fn cover(images: &[KeyImage]) -> Option<String> {
    let image = ["DieselGameBoxTall", "OfferImageTall", "DieselGameBox"]
        .iter()
        .find_map(|kind| images.iter().find(|image| image.kind == *kind))?;
    // The interface adds the size it needs as a query.
    let url = image.url.split('?').next()?;
    Some(url.replacen("http://", "https://", 1))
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

/// legendary only tells in its log how the activation went.
fn activation(log: &str) -> Result<Activation> {
    if log.contains("No linked ubisoft account") {
        Ok(Activation::NeedsLink)
    } else if log.contains("ERROR:") {
        Err(Error::Epic(last_error(log)))
    } else if log.contains("have already been activated") {
        Ok(Activation::Nothing)
    } else if log.contains("Redeemed all") {
        Ok(Activation::Done)
    } else {
        Err(Error::Epic(last_error(log)))
    }
}

/// The last error legendary logged, without the `[cli] ERROR:` prefix.
fn last_error(log: &str) -> String {
    // After a crash the last line is from the packager and says nothing, the
    // one before it is the exception.
    let mut lines = log
        .lines()
        .rev()
        .filter(|line| !line.trim().is_empty() && !line.starts_with("[PYI-"));
    let line = lines
        .clone()
        .find(|line| line.contains("ERROR:") || line.contains("CRITICAL:"))
        .or_else(|| lines.next());
    let Some(line) = line else {
        return tr!("legendary завершилась с ошибкой", "legendary failed");
    };
    let message = line
        .split_once("ERROR: ")
        .or_else(|| line.split_once("CRITICAL: "))
        .map_or(line, |(_, message)| message)
        .trim();
    translate(message).unwrap_or_else(|| message.to_owned())
}

/// The errors a user is likely to meet.
fn translate(message: &str) -> Option<String> {
    let known = [
        (
            "Login failed",
            tr!("вход устарел или нет интернета. Проверьте сеть, затем войдите заново", "your sign-in has expired or there is no internet. Check the network, then sign in again"),
        ),
        ("No saved credentials", tr!("сначала войдите в аккаунт", "sign in to your account first")),
        (
            "Game is out of date",
            tr!("вышло обновление, установите его перед запуском", "an update is out, install it before playing"),
        ),
        ("is not installed!", tr!("сначала установите саму игру", "install the game first")),
        (
            "Failed to acquire installed data lock",
            tr!("сейчас устанавливается другая игра, подождите", "another game is being installed, please wait"),
        ),
        ("appears to be deleted", tr!("папка с игрой не найдена", "the game folder was not found")),
        (
            "No write access",
            tr!("нет прав на запись в папку для игр, выберите другую в настройках", "no permission to write to the games folder, choose another one in the settings"),
        ),
        ("ConnectionError", tr!("нет связи с серверами Epic", "no connection to Epic’s servers")),
        ("Timeout", tr!("серверы Epic не отвечают", "Epic’s servers are not responding")),
    ];
    known
        .into_iter()
        .find(|(text, _)| message.contains(text))
        .map(|(_, translation)| translation)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_game_list() {
        let json = br#"[
            {"app_name": "Fir", "app_title": "Fir Tree", "dlcs": [
                {"app_name": "Cone", "app_title": "Cones", "asset_infos": {"Windows": {"build_version": "1"}}},
                {"app_name": "Hat", "app_title": "Hat", "asset_infos": {}, "metadata": {}}],
             "asset_infos": {"Windows": {"build_version": "2.0", "label_name": "Live"}},
             "metadata": {"developer": "Studio", "description": "Fir Tree",
                "customAttributes": {"CloudSaveFolder": {"value": "{AppData}/Fir"}, "FolderName": {"type": "STRING", "value": "Fir: Tree/.."},
                    "ThirdPartyManagedApp": {"value": "Origin"}}, "keyImages": [
                {"type": "Thumbnail", "url": "https://cdn/t.jpg"},
                {"type": "DieselGameBoxTall", "url": "http://cdn/tall.jpg"}]}},
            {"app_name": "Oak", "app_title": "Oak", "metadata": null}
        ]"#;
        let games = parse_library(json).unwrap();

        assert_eq!(games[0].version.as_deref(), Some("2.0"));
        assert_eq!(games[0].folder_name, "Fir Tree");
        let dlcs: Vec<_> = games[0]
            .dlcs
            .iter()
            .map(|dlc| (dlc.id.as_str(), dlc.installable))
            .collect();
        assert_eq!(dlcs, [("Cone", true), ("Hat", false)]);
        assert!(games[0].cloud_saves && !games[1].cloud_saves);
        assert_eq!(games[0].store.as_deref(), Some("EA App"));
        assert_eq!(games[0].description, "");
        assert_eq!(games[0].cover.as_deref(), Some("https://cdn/tall.jpg"));
        assert_eq!(games[1].store, None);
        assert_eq!(folder_name("..", "Oak"), "Oak");
        assert_eq!(games[1].cover, None);
    }

    #[test]
    fn refuses_dangerous_ids() {
        assert!(is_safe_id("9d2d0eb64d5c44529cece33fe2a46482") && is_safe_id("Fir_1.0-a"));
        for id in ["", "--delete", "..", "../Fir", "a\\b", "C:"] {
            assert!(!is_safe_id(id), "{id}");
        }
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
    fn reads_the_result_of_an_activation() {
        let link = "[cli] ERROR: No linked ubisoft account found! Link your accounts via your browser and try again.";
        assert_eq!(activation(link).unwrap(), Activation::NeedsLink);
        let nothing =
            "[cli] INFO: All of your 3 titles have already been activated on your Ubisoft account.";
        assert_eq!(activation(nothing).unwrap(), Activation::Nothing);
        let done = "[cli] INFO: Found 1 game(s) to redeem:\n[cli] INFO: Redeemed all outstanding Uplay codes.";
        assert_eq!(activation(done).unwrap(), Activation::Done);
        // The last line sounds like a success even if a game was refused.
        let partly = "[cli] ERROR: Claiming \"Steep\" failed with: no\n[cli] INFO: Redeemed all outstanding Uplay codes.";
        assert!(activation(partly).is_err());
        assert!(activation("[cli] ERROR: Login failed!").is_err());
        assert!(activation("").is_err());
    }

    #[test]
    fn finds_the_error_in_the_log() {
        let log = "[cli] INFO: Logging in...\n[cli] ERROR: Something odd\n[cli] INFO: bye\n";
        assert_eq!(last_error(log), "Something odd");

        let crash = "Traceback (most recent call last):\nValueError: No saved credentials\n[PYI-1:ERROR] Failed to execute script\n";
        assert_eq!(last_error(crash), "сначала войдите в аккаунт");
    }
}

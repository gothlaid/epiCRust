//! Which games are installed, according to legendary and to the official
//! launcher. Both keep this in files, which are only read here.

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

use serde::Deserialize;

#[derive(Debug, Clone, PartialEq)]
pub struct Installation {
    pub path: PathBuf,
    pub size_mb: u32,
    pub version: String,
    /// Installed by the official launcher, which has to update and remove it.
    pub external: bool,
}

#[derive(Deserialize)]
struct Record {
    install_path: PathBuf,
    #[serde(default)]
    install_size: u64,
    #[serde(default)]
    version: String,
}

/// Everything in legendary's own list, even if the files are gone.
pub fn by_legendary(config_dir: &Path) -> HashMap<String, Installation> {
    let records: HashMap<String, Record> = fs::read(config_dir.join("installed.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default();
    records
        .into_iter()
        .map(|(id, record)| {
            let installation = Installation {
                path: record.install_path,
                size_mb: megabytes(record.install_size),
                version: record.version,
                external: false,
            };
            (id, installation)
        })
        .collect()
}

/// Where the game keeps its saves, once legendary has worked it out.
pub fn save_folder(config_dir: &Path, id: &str) -> Option<PathBuf> {
    #[derive(Deserialize)]
    struct Record {
        save_path: Option<PathBuf>,
    }
    let bytes = fs::read(config_dir.join("installed.json")).ok()?;
    let mut records: HashMap<String, Record> = serde_json::from_slice(&bytes).ok()?;
    records.remove(id)?.save_path
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Manifest {
    app_name: String,
    install_location: PathBuf,
    #[serde(default)]
    install_size: u64,
    #[serde(default)]
    app_version_string: String,
    #[serde(default, rename = "bIsIncompleteInstall")]
    incomplete: bool,
}

pub fn by_epic() -> HashMap<String, Installation> {
    std::env::var_os("ProgramData")
        .map(|data| read_epic(&Path::new(&data).join("Epic/EpicGamesLauncher/Data/Manifests")))
        .unwrap_or_default()
}

fn read_epic(dir: &Path) -> HashMap<String, Installation> {
    let Ok(entries) = fs::read_dir(dir) else {
        return HashMap::new();
    };
    entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "item")
        })
        .filter_map(|path| serde_json::from_slice::<Manifest>(&fs::read(path).ok()?).ok())
        .filter(|manifest| !manifest.incomplete)
        .map(|manifest| {
            let installation = Installation {
                path: manifest.install_location,
                size_mb: megabytes(manifest.install_size),
                version: manifest.app_version_string,
                external: true,
            };
            (manifest.app_name, installation)
        })
        .collect()
}

pub fn megabytes(bytes: u64) -> u32 {
    u32::try_from(bytes / 1_000_000).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_complete_installs_only() {
        let dir = tempfile::tempdir().unwrap();
        let write = |name: &str, text: &str| fs::write(dir.path().join(name), text).unwrap();
        write(
            "a.item",
            r#"{"AppName":"Fir","InstallLocation":"C:/Fir","InstallSize":2500000,"AppVersionString":"1.2"}"#,
        );
        write(
            "b.item",
            r#"{"AppName":"Oak","InstallLocation":"C:/Oak","bIsIncompleteInstall":true}"#,
        );
        write("c.item", "damaged");
        write("d.txt", r#"{"AppName":"Elm","InstallLocation":"C:/Elm"}"#);

        let expected = Installation {
            path: "C:/Fir".into(),
            size_mb: 2,
            version: "1.2".into(),
            external: true,
        };
        assert_eq!(
            read_epic(dir.path()),
            HashMap::from([("Fir".to_owned(), expected)])
        );
    }

    #[test]
    fn reads_the_list_of_legendary() {
        let dir = tempfile::tempdir().unwrap();
        assert!(by_legendary(dir.path()).is_empty());
        fs::write(
            dir.path().join("installed.json"),
            r#"{"Fir":{"app_name":"Fir","install_path":"C:/Fir","install_size":3000000,"version":"7"}}"#,
        )
        .unwrap();
        let fir = &by_legendary(dir.path())["Fir"];
        assert_eq!((fir.size_mb, fir.version.as_str()), (3, "7"));
    }
}

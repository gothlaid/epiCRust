//! Games installed by the official Epic Games Launcher.

use std::{collections::HashMap, fs, path::Path};

use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Manifest {
    app_name: String,
    #[serde(default)]
    install_size: u64,
    #[serde(default, rename = "bIsIncompleteInstall")]
    incomplete: bool,
}

/// Size in megabytes of every installed game, by app name.
pub fn sizes_mb() -> HashMap<String, u32> {
    std::env::var_os("ProgramData")
        .map(|data| read(&Path::new(&data).join("Epic/EpicGamesLauncher/Data/Manifests")))
        .unwrap_or_default()
}

/// Only reads: the files belong to the official launcher.
fn read(dir: &Path) -> HashMap<String, u32> {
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
            let megabytes = u32::try_from(manifest.install_size / 1_000_000).unwrap_or(u32::MAX);
            (manifest.app_name, megabytes)
        })
        .collect()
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
            r#"{"AppName":"Fir","InstallSize":2500000,"bIsIncompleteInstall":false}"#,
        );
        write("b.item", r#"{"AppName":"Oak","bIsIncompleteInstall":true}"#);
        write("c.item", "damaged");
        write("d.txt", r#"{"AppName":"Elm"}"#);

        assert_eq!(read(dir.path()), HashMap::from([("Fir".to_owned(), 2)]));
    }
}

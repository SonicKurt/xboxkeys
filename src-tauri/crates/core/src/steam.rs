//! Reads which games are installed from the files of Steam.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::platform::SteamId;

/// "Steamworks Common Redistributables" is listed like a game, but nobody plays it.
const NOT_A_GAME: SteamId = 228_980;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SteamGame {
    pub id: SteamId,
    pub name: String,
}

/// The installed games by name. `steam` is the folder of the Steam program. Files that are
/// missing or damaged are skipped.
pub fn installed_games(steam: &Path) -> Vec<SteamGame> {
    let list = read(&steam.join("steamapps").join("libraryfolders.vdf"));
    let folders = std::iter::once(steam.to_owned())
        .chain(values(&list, "path").into_iter().map(PathBuf::from));

    // The first library is also in the list, so the same game can come up twice.
    let mut games = BTreeMap::new();
    for folder in folders {
        let Ok(entries) = fs::read_dir(folder.join("steamapps")) else {
            continue;
        };
        for path in entries.flatten().map(|entry| entry.path()) {
            let is_manifest = path.extension().is_some_and(|extension| extension == "acf");
            if is_manifest && let Some(game) = read_manifest(&read(&path)) {
                games.insert(game.id, game);
            }
        }
    }
    let mut games: Vec<_> = games.into_values().collect();
    games.sort_by_key(|game| game.name.to_lowercase());
    games
}

fn read(path: &Path) -> String {
    let bytes = fs::read(path).unwrap_or_default();
    String::from_utf8_lossy(&bytes).into_owned()
}

fn read_manifest(text: &str) -> Option<SteamGame> {
    let first = |key| values(text, key).into_iter().next();
    let id = first("appid")?.parse().ok()?;
    let name = first("name").filter(|name| !name.is_empty())?;
    (id != NOT_A_GAME).then_some(SteamGame { id, name })
}

/// All values of a key, at any depth. The files look like `"key" "value"` and `"key" { … }`.
fn values(text: &str, wanted: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut key: Option<String> = None;
    let mut characters = text.chars();
    while let Some(character) = characters.next() {
        match character {
            '"' => {
                let word = quoted(&mut characters);
                match key.take() {
                    None => key = Some(word),
                    Some(key) if key.eq_ignore_ascii_case(wanted) => found.push(word),
                    Some(_) => {}
                }
            }
            '{' | '}' => key = None,
            _ => {}
        }
    }
    found
}

/// Reads up to the closing quote.
fn quoted(characters: &mut impl Iterator<Item = char>) -> String {
    let mut word = String::new();
    while let Some(character) = characters.next() {
        match character {
            '"' => break,
            '\\' => word.extend(characters.next()),
            _ => word.push(character),
        }
    }
    word
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(id: u32, name: &str) -> String {
        format!(
            "\"AppState\"\n{{\n\t\"appid\"\t\t\"{id}\"\n\t\"universe\"\t\t\"1\"\n\t\"name\"\t\t\"{name}\"\n\t\
             \"UserConfig\"\n\t{{\n\t\t\"language\"\t\t\"english\"\n\t\t\"name\"\t\t\"other\"\n\t}}\n}}\n"
        )
    }

    #[test]
    fn games_come_from_all_libraries() {
        let steam = tempfile::tempdir().unwrap();
        let other = tempfile::tempdir().unwrap();
        for folder in [&steam, &other] {
            fs::create_dir(folder.path().join("steamapps")).unwrap();
        }
        let write = |folder: &tempfile::TempDir, name: &str, text: &str| {
            fs::write(folder.path().join("steamapps").join(name), text).unwrap();
        };
        let escaped =
            |folder: &tempfile::TempDir| folder.path().display().to_string().replace('\\', r"\\");
        write(
            &steam,
            "libraryfolders.vdf",
            &format!(
                "\"libraryfolders\"\n{{\n\t\"0\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t\t\"apps\"\n\t\t{{\n\t\t\t\"20\"\t\t\"1\"\n\t\t}}\n\t}}\n\
                 \t\"1\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t}}\n\t\"2\"\n\t{{\n\t\t\"path\"\t\t\"Z:\\\\gone\"\n\t}}\n}}\n",
                escaped(&steam),
                escaped(&other)
            ),
        );
        write(&steam, "appmanifest_20.acf", &manifest(20, "zebra"));
        write(
            &steam,
            "appmanifest_228980.acf",
            &manifest(228_980, "Steamworks Common Redistributables"),
        );
        write(&steam, "appmanifest_30.acf", "\"AppState\" { \"appid\"");
        write(
            &other,
            "appmanifest_10.acf",
            &manifest(10, r#"The \"Best\" Game™"#),
        );

        let games = installed_games(steam.path());
        let games: Vec<_> = games.iter().map(|it| (it.id, it.name.as_str())).collect();
        assert_eq!(games, [(10, "The \"Best\" Game™"), (20, "zebra")]);
    }

    #[test]
    fn a_computer_without_steam_has_no_games() {
        let folder = tempfile::tempdir().unwrap();
        assert_eq!(installed_games(folder.path()), []);
    }

    #[test]
    fn windows_paths_are_read() {
        let text = r#""libraryfolders" { "1" { "path" "D:\\Steam Library" "label" "" } }"#;
        assert_eq!(values(text, "path"), [r"D:\Steam Library"]);
        assert_eq!(values(text, "label"), [""]);
        assert!(values(text, "libraryfolders").is_empty());
    }
}

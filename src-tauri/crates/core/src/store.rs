//! Profiles and settings on disk.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::PLAYERS;
use crate::profile::{Bindings, Preset, Profile};

const LONGEST_NAME: usize = 40;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("Could not save to disk: {0}")]
    Io(#[from] io::Error),
    #[error("Could not write the profile: {0}")]
    Json(#[from] serde_json::Error),
    #[error("That profile no longer exists.")]
    NoSuchProfile,
    #[error("Enter a name for the profile.")]
    EmptyName,
    #[error("Use at most {LONGEST_NAME} characters for the name.")]
    LongName,
    #[error("Another profile is already called \"{0}\".")]
    NameTaken(String),
    #[error("This is the only profile. Create another one before you delete it.")]
    LastProfile,
    #[error("There is no player {0}.")]
    NoSuchPlayer(usize),
}

type Result<T> = std::result::Result<T, StoreError>;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Player {
    pub enabled: bool,
    pub profile_id: Uuid,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Options {
    /// Mapped keys act only as controller buttons.
    pub block_keys: bool,
    /// Open without a window, only in the tray.
    pub start_hidden: bool,
    /// Closing the window leaves the app running in the tray.
    pub close_to_tray: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            block_keys: true,
            start_hidden: false,
            close_to_tray: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub players: [Player; PLAYERS],
    #[serde(default)]
    pub options: Options,
}

/// Everything the interface shows.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Library {
    pub profiles: Vec<Profile>,
    pub settings: Settings,
}

pub struct Store {
    folder: PathBuf,
    library: Library,
}

impl Store {
    /// Reads the folder, and fills it on the first run.
    pub fn open(folder: impl Into<PathBuf>) -> Result<Self> {
        let folder = folder.into();
        fs::create_dir_all(folder.join("profiles"))?;

        let mut profiles = read_profiles(&folder.join("profiles"))?;
        if profiles.is_empty() {
            let presets = [Preset::Wasd.bindings(), Preset::Numpad.bindings()];
            let presets = presets
                .into_iter()
                .chain(std::iter::repeat(Bindings::new()));
            profiles = (1..=PLAYERS)
                .zip(presets)
                .map(|(number, bindings)| Profile::new(format!("Player {number}"), bindings))
                .collect();
            for profile in &profiles {
                write_profile(&folder, profile)?;
            }
        }
        sort(&mut profiles);

        let path = settings_path(&folder);
        let settings = read_json::<Settings>(&path)?.unwrap_or_else(|| Settings {
            players: std::array::from_fn(|index| Player {
                enabled: index == 0,
                profile_id: profiles[index % profiles.len()].id,
            }),
            options: Options::default(),
        });
        let mut store = Self {
            folder,
            library: Library { profiles, settings },
        };
        // A profile may be gone, for example because someone deleted its file.
        store.replace_missing_profiles();
        write_json(&path, &store.library.settings)?;
        Ok(store)
    }

    pub fn library(&self) -> &Library {
        &self.library
    }

    /// The profile of each player who takes part.
    pub fn active_profiles(&self) -> [Option<Profile>; PLAYERS] {
        std::array::from_fn(|index| {
            let player = &self.library.settings.players[index];
            let mut profiles = self.library.profiles.iter();
            profiles
                .find(|profile| player.enabled && profile.id == player.profile_id)
                .cloned()
        })
    }

    /// Makes an empty profile, or a copy of the profile `from`.
    pub fn create(&mut self, name: &str, from: Option<Uuid>) -> Result<Uuid> {
        let name = self.check_name(name, None)?;
        let mut profile = Profile::new(name, Bindings::new());
        if let Some(from) = from {
            let source = self.find(from)?;
            profile.bindings = source.bindings.clone();
            profile.tuning = source.tuning.clone();
        }
        let id = profile.id;
        write_profile(&self.folder, &profile)?;
        self.library.profiles.push(profile);
        sort(&mut self.library.profiles);
        Ok(id)
    }

    pub fn rename(&mut self, id: Uuid, name: &str) -> Result<()> {
        let name = self.check_name(name, Some(id))?;
        self.change(id, |profile| profile.name = name)?;
        sort(&mut self.library.profiles);
        Ok(())
    }

    /// Replaces the keys and the tuning of a profile. Its name stays.
    pub fn update(&mut self, changed: Profile) -> Result<()> {
        self.change(changed.id, |profile| {
            profile.bindings = changed.bindings;
            profile.tuning = changed.tuning;
        })
    }

    /// Players who use the profile get another one.
    pub fn delete(&mut self, id: Uuid) -> Result<()> {
        self.find(id)?;
        if self.library.profiles.len() == 1 {
            return Err(StoreError::LastProfile);
        }
        match fs::remove_file(profile_path(&self.folder, id)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error.into()),
            _ => {}
        }
        self.library.profiles.retain(|profile| profile.id != id);
        self.replace_missing_profiles();
        write_json(&settings_path(&self.folder), &self.library.settings)
    }

    pub fn set_player(&mut self, index: usize, player: Player) -> Result<()> {
        self.find(player.profile_id)?;
        let mut settings = self.library.settings.clone();
        *settings
            .players
            .get_mut(index)
            .ok_or(StoreError::NoSuchPlayer(index + 1))? = player;
        self.save_settings(settings)
    }

    pub fn set_options(&mut self, options: Options) -> Result<()> {
        self.save_settings(Settings {
            options,
            ..self.library.settings.clone()
        })
    }

    fn save_settings(&mut self, settings: Settings) -> Result<()> {
        write_json(&settings_path(&self.folder), &settings)?;
        self.library.settings = settings;
        Ok(())
    }

    fn find(&self, id: Uuid) -> Result<&Profile> {
        let mut profiles = self.library.profiles.iter();
        profiles
            .find(|profile| profile.id == id)
            .ok_or(StoreError::NoSuchProfile)
    }

    /// Saves before it changes anything in memory, so that the two never differ.
    fn change(&mut self, id: Uuid, edit: impl FnOnce(&mut Profile)) -> Result<()> {
        let mut profile = self.find(id)?.clone();
        edit(&mut profile);
        profile.normalize();
        write_profile(&self.folder, &profile)?;
        if let Some(old) = self.library.profiles.iter_mut().find(|old| old.id == id) {
            *old = profile;
        }
        Ok(())
    }

    fn check_name(&self, name: &str, renamed: Option<Uuid>) -> Result<String> {
        let name = name.trim();
        if name.is_empty() {
            return Err(StoreError::EmptyName);
        }
        if name.chars().count() > LONGEST_NAME {
            return Err(StoreError::LongName);
        }
        let taken = self.library.profiles.iter().any(|profile| {
            Some(profile.id) != renamed && profile.name.to_lowercase() == name.to_lowercase()
        });
        if taken {
            Err(StoreError::NameTaken(name.to_owned()))
        } else {
            Ok(name.to_owned())
        }
    }

    fn replace_missing_profiles(&mut self) {
        let Library { profiles, settings } = &mut self.library;
        for player in &mut settings.players {
            if !profiles
                .iter()
                .any(|profile| profile.id == player.profile_id)
            {
                player.profile_id = profiles[0].id;
            }
        }
    }
}

fn sort(profiles: &mut [Profile]) {
    profiles.sort_by_key(|profile| profile.name.to_lowercase());
}

fn settings_path(folder: &Path) -> PathBuf {
    folder.join("settings.json")
}

fn profile_path(folder: &Path, id: Uuid) -> PathBuf {
    folder.join("profiles").join(format!("{id}.json"))
}

fn read_profiles(folder: &Path) -> Result<Vec<Profile>> {
    let mut profiles: Vec<Profile> = Vec::new();
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.extension().is_none_or(|extension| extension != "json") {
            continue;
        }
        if let Some(mut profile) = read_json::<Profile>(&path)? {
            // A copy made by hand has the id of the original, which would then be overwritten.
            if path
                .file_stem()
                .is_none_or(|stem| *stem != *profile.id.to_string())
            {
                continue;
            }
            profile.normalize();
            profiles.push(profile);
        }
    }
    Ok(profiles)
}

/// Gives nothing if the file is missing or damaged. A damaged file is kept under another name.
fn read_json<T: DeserializeOwned>(path: &Path) -> Result<Option<T>> {
    let text = match fs::read(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    match serde_json::from_slice(&text) {
        Ok(value) => Ok(Some(value)),
        Err(_) => {
            fs::rename(path, path.with_extension("json.damaged"))?;
            Ok(None)
        }
    }
}

fn write_profile(folder: &Path, profile: &Profile) -> Result<()> {
    write_json(&profile_path(folder, profile.id), profile)
}

/// Writes a new file and then swaps it in, so that a crash cannot leave half a file.
fn write_json(path: &Path, value: &impl Serialize) -> Result<()> {
    let temporary = path.with_extension("json.new");
    let file = fs::File::create(&temporary)?;
    serde_json::to_writer_pretty(&file, value)?;
    file.sync_all()?;
    drop(file);
    fs::rename(&temporary, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Input;
    use crate::profile::Control;

    fn open(folder: &tempfile::TempDir) -> Store {
        Store::open(folder.path()).unwrap()
    }

    fn names(store: &Store) -> Vec<&str> {
        store
            .library()
            .profiles
            .iter()
            .map(|profile| profile.name.as_str())
            .collect()
    }

    #[test]
    fn the_first_run_makes_a_profile_for_each_player() {
        let folder = tempfile::tempdir().unwrap();
        let store = open(&folder);
        assert_eq!(
            names(&store),
            ["Player 1", "Player 2", "Player 3", "Player 4"]
        );
        let settings = &store.library().settings;
        assert_eq!(settings.options, Options::default());
        for (player, profile) in settings.players.iter().zip(&store.library().profiles) {
            assert_eq!(player.profile_id, profile.id);
        }
        let active = store.active_profiles();
        assert!(active[0].is_some() && active[1..].iter().all(Option::is_none));
    }

    #[test]
    fn changes_survive_a_restart() {
        let folder = tempfile::tempdir().unwrap();
        let mut store = open(&folder);
        let id = store.create("  Racing ", None).unwrap();
        let mut profile = store.find(id).unwrap().clone();
        profile.bindings.insert(Control::A, vec![Input::Key(0x39)]);
        profile.tuning.limiter_range = 30;
        store.update(profile.clone()).unwrap();
        store.rename(id, "Karts").unwrap();
        store
            .set_player(
                2,
                Player {
                    enabled: true,
                    profile_id: id,
                },
            )
            .unwrap();
        let options = Options {
            block_keys: false,
            start_hidden: true,
            close_to_tray: false,
        };
        store.set_options(options).unwrap();

        let again = open(&folder);
        assert_eq!(again.library(), store.library());
        assert_eq!(names(&again)[0], "Karts");
        let active = again.active_profiles()[2].clone().unwrap();
        assert_eq!(
            (active.bindings, active.tuning),
            (profile.bindings, profile.tuning)
        );
    }

    #[test]
    fn a_copy_is_independent() {
        let folder = tempfile::tempdir().unwrap();
        let mut store = open(&folder);
        let original = store.library().profiles[0].clone();
        let id = store.create("Copy", Some(original.id)).unwrap();
        let mut copy = store.find(id).unwrap().clone();
        assert_eq!(copy.bindings, original.bindings);
        copy.bindings.clear();
        store.update(copy).unwrap();
        assert_eq!(*store.find(original.id).unwrap(), original);
    }

    #[test]
    fn names_are_checked() {
        let folder = tempfile::tempdir().unwrap();
        let mut store = open(&folder);
        let id = store.library().profiles[0].id;
        assert!(matches!(
            store.create("  ", None),
            Err(StoreError::EmptyName)
        ));
        assert!(matches!(
            store.create(&"x".repeat(41), None),
            Err(StoreError::LongName)
        ));
        assert!(matches!(
            store.create("player 2", None),
            Err(StoreError::NameTaken(_))
        ));
        assert!(matches!(
            store.rename(id, "Player 2"),
            Err(StoreError::NameTaken(_))
        ));
        store.rename(id, "PLAYER 1").unwrap();
    }

    #[test]
    fn deleting_moves_players_to_another_profile() {
        let folder = tempfile::tempdir().unwrap();
        let mut store = open(&folder);
        let id = store.library().profiles[0].id;
        store.delete(id).unwrap();
        assert_eq!(names(&store), ["Player 2", "Player 3", "Player 4"]);
        assert_eq!(
            store.library().settings.players[0].profile_id,
            store.library().profiles[0].id
        );
        assert_eq!(open(&folder).library(), store.library());
        assert!(matches!(store.delete(id), Err(StoreError::NoSuchProfile)));

        while store.library().profiles.len() > 1 {
            store.delete(store.library().profiles[0].id).unwrap();
        }
        let last = store.library().profiles[0].id;
        assert!(matches!(store.delete(last), Err(StoreError::LastProfile)));
    }

    #[test]
    fn damaged_files_are_set_aside() {
        let folder = tempfile::tempdir().unwrap();
        let id = open(&folder).library().profiles[0].id;
        fs::write(settings_path(folder.path()), "{").unwrap();
        fs::write(profile_path(folder.path(), id), "not json").unwrap();
        let store = open(&folder);
        assert_eq!(names(&store), ["Player 2", "Player 3", "Player 4"]);
        assert!(folder.path().join("settings.json.damaged").exists());
        assert!(
            profile_path(folder.path(), id)
                .with_extension("json.damaged")
                .exists()
        );
    }

    #[test]
    fn unknown_players_and_profiles_are_refused() {
        let folder = tempfile::tempdir().unwrap();
        let mut store = open(&folder);
        let known = store.library().settings.players[0].clone();
        assert!(matches!(
            store.set_player(4, known),
            Err(StoreError::NoSuchPlayer(5))
        ));
        let unknown = Player {
            enabled: true,
            profile_id: Uuid::new_v4(),
        };
        assert!(matches!(
            store.set_player(0, unknown),
            Err(StoreError::NoSuchProfile)
        ));
    }
}

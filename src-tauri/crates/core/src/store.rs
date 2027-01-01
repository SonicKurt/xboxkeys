//! Profiles and settings on disk.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::PLAYERS;
use crate::platform::{Platform, Processes, Running, RunningProgram, SteamId};
use crate::profile::{Bindings, Preset, Profile};

const LONGEST_NAME: usize = 40;
const STEAM: &str = "Steam";

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("Could not save to disk: {0}")]
    Io(#[from] io::Error),
    #[error("Could not write the profile: {0}")]
    Json(#[from] serde_json::Error),
    #[error("That profile no longer exists.")]
    NoSuchProfile,
    #[error("Enter a name.")]
    EmptyName,
    #[error("Use at most {LONGEST_NAME} characters for the name.")]
    LongName,
    #[error("The name \"{0}\" is already taken.")]
    NameTaken(String),
    #[error("This is the only profile. Create another one before you delete it.")]
    LastProfile,
    #[error("There is no player {0}.")]
    NoSuchPlayer(usize),
    #[error("That platform no longer exists.")]
    NoSuchPlatform,
    #[error("Add at least one program.")]
    NoPrograms,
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
    /// Show on top of a game what happens to the controllers.
    pub notifications: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            block_keys: true,
            start_hidden: false,
            close_to_tray: true,
            notifications: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlatformSettings {
    /// A game of this platform turns the controllers on.
    pub enabled: bool,
    pub players: [Player; PLAYERS],
}

impl PlatformSettings {
    fn off(players: &[Player; PLAYERS]) -> Self {
        Self {
            enabled: false,
            players: players.clone(),
        }
    }
}

/// A platform that is on while one of its programs runs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgramPlatform {
    pub id: Uuid,
    pub name: String,
    /// File names, such as `xemu.exe`.
    pub programs: Vec<String>,
    #[serde(flatten)]
    pub settings: PlatformSettings,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Platforms {
    pub steam: PlatformSettings,
    /// Steam games that never turn the controllers on.
    pub steam_exceptions: BTreeSet<SteamId>,
    pub programs: Vec<ProgramPlatform>,
}

impl Platforms {
    pub fn name(&self, platform: Platform) -> &str {
        match platform {
            Platform::Steam => STEAM,
            Platform::Program(id) => self.program(id).map_or("", |it| &it.name),
        }
    }

    fn program(&self, id: Uuid) -> Option<&ProgramPlatform> {
        self.programs.iter().find(|platform| platform.id == id)
    }

    fn program_mut(&mut self, id: Uuid) -> Result<&mut ProgramPlatform> {
        let mut programs = self.programs.iter_mut();
        programs
            .find(|platform| platform.id == id)
            .ok_or(StoreError::NoSuchPlatform)
    }

    fn settings(&self, platform: Platform) -> Option<&PlatformSettings> {
        match platform {
            Platform::Steam => Some(&self.steam),
            Platform::Program(id) => self.program(id).map(|it| &it.settings),
        }
    }

    /// Finds what runs on the platforms that are turned on.
    pub fn find_running(&self, steam: Option<SteamId>, processes: &Processes) -> Running {
        let find = |platform: &ProgramPlatform| {
            let names = platform.programs.iter();
            let processes = names.filter_map(|name| processes.get(&name.to_lowercase()));
            RunningProgram {
                id: platform.id,
                processes: processes.flatten().copied().collect(),
            }
        };
        let enabled = self.programs.iter().filter(|it| it.settings.enabled);
        Running {
            steam: steam.filter(|_| self.steam.enabled),
            programs: enabled
                .map(find)
                .filter(|program| !program.processes.is_empty())
                .collect(),
        }
    }

    /// Leaves out the games that must not turn the controllers on.
    pub fn without_exceptions(&self, running: Running) -> Running {
        Running {
            steam: running
                .steam
                .filter(|id| !self.steam_exceptions.contains(id)),
            ..running
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(from = "SavedSettings")]
pub struct Settings {
    pub players: [Player; PLAYERS],
    pub options: Options,
    pub platforms: Platforms,
}

/// The settings file. Older versions of the app did not write everything.
#[derive(Deserialize)]
struct SavedSettings {
    players: [Player; PLAYERS],
    #[serde(default)]
    options: Options,
    #[serde(default)]
    platforms: SavedPlatforms,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct SavedPlatforms {
    steam: Option<PlatformSettings>,
    steam_exceptions: BTreeSet<SteamId>,
    programs: Option<Vec<ProgramPlatform>>,
    /// Version 0.2 had only this one besides Steam.
    xemu: Option<PlatformSettings>,
}

impl From<SavedSettings> for Settings {
    fn from(saved: SavedSettings) -> Self {
        let SavedSettings {
            players,
            options,
            platforms: saved,
        } = saved;
        let or_off =
            |settings: Option<_>| settings.unwrap_or_else(|| PlatformSettings::off(&players));
        let platforms = Platforms {
            steam: or_off(saved.steam),
            steam_exceptions: saved.steam_exceptions,
            programs: saved.programs.unwrap_or_else(|| {
                vec![ProgramPlatform {
                    id: Uuid::new_v4(),
                    name: "Xemu".to_owned(),
                    programs: vec!["xemu.exe".to_owned()],
                    settings: or_off(saved.xemu),
                }]
            }),
        };
        Self {
            players,
            options,
            platforms,
        }
    }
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
        let settings = read_json::<Settings>(&path)?.unwrap_or_else(|| {
            let players = std::array::from_fn(|index| Player {
                enabled: index == 0,
                profile_id: profiles[index % profiles.len()].id,
            });
            SavedSettings {
                players,
                options: Options::default(),
                platforms: SavedPlatforms::default(),
            }
            .into()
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

    /// The profile of each player who takes part, on a platform or else on the players page.
    /// Nobody takes part on a platform that was removed.
    pub fn active_profiles(&self, platform: Option<Platform>) -> [Option<Profile>; PLAYERS] {
        let settings = &self.library.settings;
        let players = match platform {
            None => Some(&settings.players),
            Some(platform) => settings.platforms.settings(platform).map(|it| &it.players),
        };
        std::array::from_fn(|index| {
            let player = &players?[index];
            let mut profiles = self.library.profiles.iter();
            profiles
                .find(|profile| player.enabled && profile.id == player.profile_id)
                .cloned()
        })
    }

    /// Makes an empty profile, or a copy of the profile `from`.
    pub fn create(&mut self, name: &str, from: Option<Uuid>) -> Result<Uuid> {
        let name = self.check_profile_name(name, None)?;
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
        let name = self.check_profile_name(name, Some(id))?;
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

    pub fn set_platform(&mut self, platform: Platform, changed: PlatformSettings) -> Result<()> {
        for player in &changed.players {
            self.find(player.profile_id)?;
        }
        let mut settings = self.library.settings.clone();
        *match platform {
            Platform::Steam => &mut settings.platforms.steam,
            Platform::Program(id) => &mut settings.platforms.program_mut(id)?.settings,
        } = changed;
        self.save_settings(settings)
    }

    /// Adds a platform that is on, with the players of the players page.
    pub fn add_platform(&mut self, name: &str, programs: &[String]) -> Result<Uuid> {
        let id = Uuid::new_v4();
        let added = ProgramPlatform {
            id,
            name: self.check_platform_name(name, None)?,
            programs: clean_programs(programs)?,
            settings: PlatformSettings {
                enabled: true,
                players: self.library.settings.players.clone(),
            },
        };
        let mut settings = self.library.settings.clone();
        settings.platforms.programs.push(added);
        sort_platforms(&mut settings.platforms.programs);
        self.save_settings(settings)?;
        Ok(id)
    }

    /// Changes the name and the programs of a platform. Its players stay.
    pub fn edit_platform(&mut self, id: Uuid, name: &str, programs: &[String]) -> Result<()> {
        let mut settings = self.library.settings.clone();
        let platform = settings.platforms.program_mut(id)?;
        platform.name = self.check_platform_name(name, Some(id))?;
        platform.programs = clean_programs(programs)?;
        sort_platforms(&mut settings.platforms.programs);
        self.save_settings(settings)
    }

    pub fn remove_platform(&mut self, id: Uuid) -> Result<()> {
        let mut settings = self.library.settings.clone();
        settings.platforms.program_mut(id)?;
        settings
            .platforms
            .programs
            .retain(|platform| platform.id != id);
        self.save_settings(settings)
    }

    fn check_platform_name(&self, name: &str, renamed: Option<Uuid>) -> Result<String> {
        let programs = self.library.settings.platforms.programs.iter();
        let others = programs.filter(|platform| Some(platform.id) != renamed);
        check_name(
            name,
            others.map(|platform| platform.name.as_str()).chain([STEAM]),
        )
    }

    /// An exception never turns the controllers on.
    pub fn set_steam_exception(&mut self, id: SteamId, is_exception: bool) -> Result<()> {
        let mut settings = self.library.settings.clone();
        let exceptions = &mut settings.platforms.steam_exceptions;
        if is_exception {
            exceptions.insert(id);
        } else {
            exceptions.remove(&id);
        }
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

    fn check_profile_name(&self, name: &str, renamed: Option<Uuid>) -> Result<String> {
        let others = self
            .library
            .profiles
            .iter()
            .filter(|profile| Some(profile.id) != renamed);
        check_name(name, others.map(|profile| profile.name.as_str()))
    }

    fn replace_missing_profiles(&mut self) {
        let Library { profiles, settings } = &mut self.library;
        let Platforms {
            steam, programs, ..
        } = &mut settings.platforms;
        let programs = programs
            .iter_mut()
            .flat_map(|platform| &mut platform.settings.players);
        let players = settings.players.iter_mut();
        for player in players.chain(&mut steam.players).chain(programs) {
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

fn sort_platforms(platforms: &mut [ProgramPlatform]) {
    platforms.sort_by_key(|platform| platform.name.to_lowercase());
}

fn check_name<'a>(name: &str, mut others: impl Iterator<Item = &'a str>) -> Result<String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(StoreError::EmptyName);
    }
    if name.chars().count() > LONGEST_NAME {
        return Err(StoreError::LongName);
    }
    if others.any(|other| other.to_lowercase() == name.to_lowercase()) {
        return Err(StoreError::NameTaken(name.to_owned()));
    }
    Ok(name.to_owned())
}

/// Makes file names of what people type, which may be a whole path or a name without `.exe`.
fn clean_programs(programs: &[String]) -> Result<Vec<String>> {
    let mut clean: Vec<String> = Vec::new();
    for program in programs {
        // Windows copies a path with quotes.
        let path = program.trim().trim_matches('"');
        let name = path.rsplit(['\\', '/']).next().unwrap_or_default().trim();
        let lowercase = name.to_lowercase();
        let stem = lowercase.strip_suffix(".exe");
        if stem.unwrap_or(&lowercase).is_empty() {
            continue;
        }
        let name = match stem {
            Some(_) => name.to_owned(),
            None => format!("{name}.exe"),
        };
        if !clean
            .iter()
            .any(|known| known.to_lowercase() == name.to_lowercase())
        {
            clean.push(name);
        }
    }
    if clean.is_empty() {
        return Err(StoreError::NoPrograms);
    }
    Ok(clean)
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
    use crate::platform::Process;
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
        let active = store.active_profiles(None);
        assert!(active[0].is_some() && active[1..].iter().all(Option::is_none));
    }

    #[test]
    fn changes_survive_a_restart() {
        let folder = tempfile::tempdir().unwrap();
        let mut store = open(&folder);
        let id = store.create("  Racing ", None).unwrap();
        let mut profile = store.find(id).unwrap().clone();
        let a = vec![Input::Key(0x39).into()];
        profile.bindings.insert(Control::A, a);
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
            notifications: false,
        };
        store.set_options(options).unwrap();
        let xemu = store.library().settings.platforms.programs[0].clone();
        let mut changed = xemu.settings;
        changed.enabled = true;
        changed.players[3] = Player {
            enabled: true,
            profile_id: id,
        };
        store
            .set_platform(Platform::Program(xemu.id), changed)
            .unwrap();
        store.set_steam_exception(730, true).unwrap();
        store
            .add_platform("PCSX2", &["pcsx2-qt.exe".to_owned()])
            .unwrap();

        let again = open(&folder);
        assert_eq!(again.library(), store.library());
        assert_eq!(names(&again)[0], "Karts");
        let active = again.active_profiles(None)[2].clone().unwrap();
        assert_eq!(
            (active.bindings, active.tuning),
            (profile.bindings, profile.tuning)
        );
    }

    #[test]
    fn settings_from_the_first_version_are_kept() {
        let folder = tempfile::tempdir().unwrap();
        let mut store = open(&folder);
        let mut player = store.library().settings.players[1].clone();
        player.enabled = true;
        store.set_player(1, player).unwrap();
        let options = Options {
            block_keys: false,
            ..Options::default()
        };
        store.set_options(options.clone()).unwrap();
        let players = store.library().settings.players.clone();

        rewrite_settings(&folder, |saved| {
            saved.remove("platforms").unwrap();
        });

        let again = open(&folder);
        let settings = &again.library().settings;
        assert_eq!((&settings.players, &settings.options), (&players, &options));
        let platforms = &settings.platforms;
        assert_eq!(platforms.steam, PlatformSettings::off(&players));
        assert_eq!(platforms.programs.len(), 1);
        assert_eq!(platforms.programs[0].name, "Xemu");
        assert_eq!(
            platforms.programs[0].settings,
            PlatformSettings::off(&players)
        );
        // The new platform must not get another id at each start.
        assert_eq!(open(&folder).library(), again.library());
    }

    #[test]
    fn platforms_from_the_second_version_are_kept() {
        let folder = tempfile::tempdir().unwrap();
        let store = open(&folder);
        let players = store.library().settings.players.clone();
        let mut xemu = PlatformSettings::off(&players);
        xemu.enabled = true;
        xemu.players[2].enabled = true;
        rewrite_settings(&folder, |saved| {
            let platforms = serde_json::json!({
                "steam": PlatformSettings::off(&players),
                "xemu": xemu,
                "steamExceptions": [730],
            });
            saved.insert("platforms".to_owned(), platforms);
        });

        let again = open(&folder);
        let platforms = &again.library().settings.platforms;
        assert_eq!(platforms.steam_exceptions, BTreeSet::from([730]));
        assert_eq!(platforms.programs[0].programs, ["xemu.exe"]);
        assert_eq!(platforms.programs[0].settings, xemu);
    }

    /// Changes the file like another version of the app would write it.
    fn rewrite_settings(
        folder: &tempfile::TempDir,
        edit: impl FnOnce(&mut serde_json::Map<String, serde_json::Value>),
    ) {
        let path = settings_path(folder.path());
        let mut saved = read_json::<serde_json::Value>(&path).unwrap().unwrap();
        edit(saved.as_object_mut().unwrap());
        write_json(&path, &saved).unwrap();
    }

    #[test]
    fn platforms_can_be_added_changed_and_removed() {
        let folder = tempfile::tempdir().unwrap();
        let mut store = open(&folder);
        let typed = [
            r#""D:\Emulators\PCSX2\pcsx2-qt.exe""#,
            " PCSX2 ",
            "pcsx2.EXE",
            "",
            ".exe",
        ]
        .map(str::to_owned);
        let id = store.add_platform(" PCSX2 ", &typed).unwrap();
        let platform = |store: &Store| {
            let platforms = &store.library().settings.platforms;
            platforms.program(id).unwrap().clone()
        };
        let added = platform(&store);
        assert_eq!(added.name, "PCSX2");
        assert_eq!(added.programs, ["pcsx2-qt.exe", "PCSX2.exe"]);
        assert!(added.settings.enabled);
        assert_eq!(added.settings.players, store.library().settings.players);

        let program = ["a.exe".to_owned()];
        for taken in ["pcsx2", "XEMU", "steam"] {
            let result = store.add_platform(taken, &program);
            assert!(matches!(result, Err(StoreError::NameTaken(_))));
        }
        let result = store.add_platform("Empty", &[" ".to_owned()]);
        assert!(matches!(result, Err(StoreError::NoPrograms)));

        store.edit_platform(id, "pcsx2", &program).unwrap();
        let edited = platform(&store);
        assert_eq!(
            (edited.name.as_str(), edited.programs),
            ("pcsx2", program.to_vec())
        );
        assert_eq!(edited.settings, added.settings);
        assert_eq!(open(&folder).library(), store.library());

        let active = |store: &Store| {
            let profiles = store.active_profiles(Some(Platform::Program(id)));
            profiles.iter().flatten().count()
        };
        assert_eq!(active(&store), 1);
        store.remove_platform(id).unwrap();
        assert_eq!(active(&store), 0);
        let gone = [
            store.remove_platform(id),
            store.edit_platform(id, "b", &program),
            store.set_platform(Platform::Program(id), added.settings),
        ];
        for result in gone {
            assert!(matches!(result, Err(StoreError::NoSuchPlatform)));
        }
    }

    #[test]
    fn each_platform_has_its_own_players() {
        let folder = tempfile::tempdir().unwrap();
        let mut store = open(&folder);
        let mut steam = store.library().settings.platforms.steam.clone();
        for player in &mut steam.players {
            player.enabled = true;
        }
        store.set_platform(Platform::Steam, steam.clone()).unwrap();
        let xemu = Platform::Program(store.library().settings.platforms.programs[0].id);
        let count = |platform| store.active_profiles(platform).iter().flatten().count();
        assert_eq!(count(None), 1);
        assert_eq!(count(Some(Platform::Steam)), 4);
        assert_eq!(count(Some(xemu)), 1);

        steam.players[0].profile_id = Uuid::new_v4();
        assert!(matches!(
            store.set_platform(Platform::Steam, steam),
            Err(StoreError::NoSuchProfile)
        ));
    }

    #[test]
    fn only_games_of_enabled_platforms_are_found() {
        let folder = tempfile::tempdir().unwrap();
        let mut store = open(&folder);
        let xemu = store.library().settings.platforms.programs[0].id;
        let process = |id| Process { id, parent: 1 };
        let processes = Processes::from([
            ("explorer.exe".to_owned(), vec![process(10)]),
            ("xemu.exe".to_owned(), vec![process(20), process(21)]),
        ]);
        let find = |store: &Store| {
            let platforms = &store.library().settings.platforms;
            platforms.find_running(Some(730), &processes)
        };
        assert_eq!(find(&store), Running::default());

        for platform in [Platform::Steam, Platform::Program(xemu)] {
            let platforms = &store.library().settings.platforms;
            let mut settings = platforms.settings(platform).unwrap().clone();
            settings.enabled = true;
            store.set_platform(platform, settings).unwrap();
        }
        // The case of a file name means nothing to Windows.
        store
            .edit_platform(xemu, "Xemu", &["XEMU.exe".to_owned()])
            .unwrap();
        store
            .add_platform("Closed", &["closed.exe".to_owned()])
            .unwrap();
        let running = Running {
            steam: Some(730),
            programs: vec![RunningProgram {
                id: xemu,
                processes: vec![process(20), process(21)],
            }],
        };
        assert_eq!(find(&store), running);

        let allowed = |store: &Store| {
            let platforms = &store.library().settings.platforms;
            platforms.without_exceptions(running.clone())
        };
        assert_eq!(allowed(&store), running);
        store.set_steam_exception(730, true).unwrap();
        let without_steam = Running {
            steam: None,
            ..running.clone()
        };
        assert_eq!(allowed(&store), without_steam);
        store.set_steam_exception(730, false).unwrap();
        assert_eq!(allowed(&store), running);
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
        let Settings {
            players, platforms, ..
        } = &store.library().settings;
        let xemu = &platforms.programs[0].settings;
        for players in [players, &platforms.steam.players, &xemu.players] {
            assert_eq!(players[0].profile_id, store.library().profiles[0].id);
        }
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

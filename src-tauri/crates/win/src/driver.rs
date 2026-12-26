//! Installs and uninstalls ViGEmBus, the driver behind the virtual controllers.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read};
use std::mem::size_of;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;
use sha2::{Digest, Sha256};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
use vigem_client::Client;
use windows::Win32::Foundation::{CloseHandle, ERROR_CANCELLED};
use windows::Win32::Storage::FileSystem::FILE_SHARE_READ;
use windows::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize,
};
use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows::Win32::System::Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject};
use windows::Win32::UI::Shell::{
    SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
use windows::core::{PCWSTR, w};
use windows_registry::LOCAL_MACHINE;

const INSTALLER_URL: &str = "https://github.com/nefarius/ViGEmBus/releases/download/v1.22.0/ViGEmBus_1.22.0_x64_x86_arm64.exe";
/// The final release of the driver. The same value is in the winget catalog of Microsoft.
const INSTALLER_SHA256: &str = "89220a7865076b342892f98865f3499fb7c4cfd673159e89d352c360fd014c6a";
const LARGEST_DOWNLOAD: u64 = 32 << 20;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(
        "The driver could not be downloaded: {0}. Check your internet connection and try again."
    )]
    Download(#[from] ureq::Error),
    #[error("The downloaded driver is not the expected file, so it was not opened.")]
    WrongFile,
    #[error("Could not save the driver installer: {0}")]
    Io(#[from] io::Error),
    #[error("Windows could not run the installer: {0}")]
    Windows(#[from] windows::core::Error),
    #[error("Another installation is running. Wait for it to finish and try again.")]
    Busy,
    #[error("The installer stopped with error {0}.")]
    Installer(u32),
    #[error(
        "Windows does not list ViGEmBus as an installed app, so another program may have added it. Remove it with that program."
    )]
    NotListed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum DriverState {
    NotInstalled,
    Ready,
    /// Installed, but it does not answer. A restart of Windows usually helps.
    NotResponding,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverStatus {
    pub state: DriverState,
    pub version: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Outcome {
    Done,
    RestartNeeded,
    /// The person said no to the question of Windows.
    Declined,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Step {
    Downloading,
    Installing,
    Uninstalling,
}

pub fn status() -> DriverStatus {
    let answers = Client::connect().is_ok();
    let installed = find_installed();
    let state = match (answers, &installed) {
        (true, _) => DriverState::Ready,
        (false, Some(_)) => DriverState::NotResponding,
        (false, None) => DriverState::NotInstalled,
    };
    DriverStatus {
        state,
        version: installed.and_then(|product| product.version),
    }
}

pub fn install(on_step: impl Fn(Step)) -> Result<Outcome, Error> {
    on_step(Step::Downloading);
    let folder = tempfile::Builder::new().prefix("xboxkeys-").tempdir()?;
    let path = folder.path().join("ViGEmBus_1.22.0_x64_x86_arm64.exe");
    fs::write(&path, download()?)?;

    // Until this is dropped, no other program can change the file that was checked.
    let locked = open_locked(&path)?;
    if sha256(&locked)? != INSTALLER_SHA256 {
        return Err(Error::WrongFile);
    }

    on_step(Step::Installing);
    let outcome = run_as_administrator(&path, "/exenoui /qn /norestart")?;
    drop(locked);
    if outcome == Outcome::Done {
        wait_until(|| Client::connect().is_ok());
    }
    Ok(outcome)
}

pub fn uninstall(on_step: impl Fn(Step)) -> Result<Outcome, Error> {
    let product = find_installed().ok_or(Error::NotListed)?;
    on_step(Step::Uninstalling);
    let arguments = format!("/x {} /qn /norestart", product.code);
    let outcome = run_as_administrator(&system_folder()?.join("msiexec.exe"), &arguments)?;
    if outcome == Outcome::Done {
        wait_until(|| Client::connect().is_err());
    }
    Ok(outcome)
}

fn wait_until(is_true: impl Fn() -> bool) {
    let end = Instant::now() + Duration::from_secs(15);
    while !is_true() && Instant::now() < end {
        thread::sleep(Duration::from_millis(250));
    }
}

fn download() -> Result<Vec<u8>, Error> {
    // Uses the encryption and the certificates of Windows.
    let tls = TlsConfig::builder()
        .provider(TlsProvider::NativeTls)
        .root_certs(RootCerts::PlatformVerifier)
        .build();
    let agent = ureq::Agent::config_builder()
        .tls_config(tls)
        .https_only(true)
        .timeout_global(Some(Duration::from_secs(300)))
        .build()
        .new_agent();
    let mut response = agent.get(INSTALLER_URL).call()?;
    Ok(response
        .body_mut()
        .with_config()
        .limit(LARGEST_DOWNLOAD)
        .read_to_vec()?)
}

fn open_locked(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ.0)
        .open(path)
}

fn sha256(mut file: &File) -> io::Result<String> {
    let mut content = Vec::new();
    file.read_to_end(&mut content)?;
    Ok(Sha256::digest(&content)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

struct Product {
    code: String,
    version: Option<String>,
}

/// Looks for the driver in the list behind "Installed apps" in the settings of Windows.
fn find_installed() -> Option<Product> {
    const LISTS: [&str; 2] = [
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
        r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
    ];
    LISTS.into_iter().find_map(|path| {
        let list = LOCAL_MACHINE.open(path).ok()?;
        let codes: Vec<String> = list.keys().ok()?.collect();
        codes
            .into_iter()
            .filter(|code| is_product_code(code))
            .find_map(|code| {
                let entry = list.open(&code).ok()?;
                let name = entry.get_string("DisplayName").ok()?;
                is_driver_name(&name).then(|| Product {
                    version: entry.get_string("DisplayVersion").ok(),
                    code,
                })
            })
    })
}

/// The driver had a longer name in older versions.
fn is_driver_name(name: &str) -> bool {
    name.contains("ViGEm Bus Driver") || name.contains("Virtual Gamepad Emulation Bus Driver")
}

/// Checked strictly, because the code becomes part of a command with administrator rights.
fn is_product_code(code: &str) -> bool {
    let Some(inner) = code
        .strip_prefix('{')
        .and_then(|code| code.strip_suffix('}'))
    else {
        return false;
    };
    let lengths = [8, 4, 4, 4, 12];
    let parts: Vec<&str> = inner.split('-').collect();
    parts.len() == lengths.len()
        && parts.iter().zip(lengths).all(|(part, length)| {
            part.len() == length && part.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
}

fn system_folder() -> Result<PathBuf, Error> {
    let mut buffer = [0; 260];
    let length = unsafe { GetSystemDirectoryW(Some(&mut buffer)) } as usize;
    match buffer.get(..length) {
        Some(path) if length > 0 => Ok(std::ffi::OsString::from_wide(path).into()),
        _ => Err(windows::core::Error::from_thread().into()),
    }
}

/// Runs an installer without a window and waits for it. Windows asks for permission first.
fn run_as_administrator(program: &Path, arguments: &str) -> Result<Outcome, Error> {
    let program: Vec<u16> = program.as_os_str().encode_wide().chain([0]).collect();
    let arguments: Vec<u16> = arguments.encode_utf16().chain([0]).collect();
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(program.as_ptr()),
        lpParameters: PCWSTR(arguments.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };

    let mut code = 0;
    unsafe {
        let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
        let started = ShellExecuteExW(&mut info);
        if com.is_ok() {
            CoUninitialize();
        }
        match started {
            Err(error) if error.code() == ERROR_CANCELLED.to_hresult() => {
                return Ok(Outcome::Declined);
            }
            started => started?,
        }
        WaitForSingleObject(info.hProcess, INFINITE);
        let result = GetExitCodeProcess(info.hProcess, &mut code);
        let _ = CloseHandle(info.hProcess);
        result?;
    }
    match code {
        0 => Ok(Outcome::Done),
        // Success, but Windows must restart, or is about to.
        3010 | 1641 => Ok(Outcome::RestartNeeded),
        1602 | 1223 => Ok(Outcome::Declined),
        1618 => Err(Error::Busy),
        code => Err(Error::Installer(code)),
    }
}

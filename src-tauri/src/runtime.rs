//! Microsoft Visual C++ Runtime
//!
//! Apache, PHP and MySQL for Windows are built with Visual Studio and
//! need `vcruntime140.dll` in a version at least as new as the compiler
//! used. If it is missing or too old, Apache for example fails to start
//! with a cryptic DLL error message.
//!
//! How we determine the requirement without guessing:
//! Every .exe carries the version of the linker it was built with in its
//! PE header (VS 2022 = 14.3x/14.4x, VS 2026 = 14.5x). That is the minimum
//! runtime version. Programs that link the runtime statically or ship it
//! themselves don't import `vcruntime140.dll` and are skipped.

use std::collections::HashMap;
use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::catalog::{self, Product};
use crate::paths::Paths;
use crate::services;

const REDIST_URL: &str = "https://aka.ms/vc14/vc_redist.x64.exe";

static INSTALLING: AtomicBool = AtomicBool::new(false);

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeStatus {
    /// e.g. "14.52.37029", `None` if not installed
    pub installed: Option<String>,
    /// e.g. "14.50", `None` if no installed package needs a runtime
    pub required: Option<String>,
    /// Which packages determine the requirement, e.g. "Apache 2.4.71"
    pub required_by: Vec<String>,
    pub ok: bool,
    pub installing: bool,
    /// Result of the last installation attempt
    pub message: Option<String>,
}

pub fn status(paths: &Paths) -> RuntimeStatus {
    status_with(paths, None)
}

fn status_with(paths: &Paths, message: Option<String>) -> RuntimeStatus {
    let installed = installed_version();
    let mut required: Option<(u8, u8)> = None;
    let mut required_by = Vec::new();

    for (label, exe) in installed_binaries(paths) {
        let Some(need) = requirement(&exe) else {
            continue;
        };
        if required.is_none_or(|r| need > r) {
            required = Some(need);
        }
        required_by.push(format!("{label} ({}.{})", need.0, need.1));
    }

    let ok = match (required, installed) {
        (None, _) => true,
        (Some(_), None) => false,
        (Some((major, minor)), Some((imajor, iminor, _, _))) => {
            (imajor, iminor) >= (major as u16, minor as u16)
        }
    };

    RuntimeStatus {
        installed: installed.map(|(a, b, c, _)| format!("{a}.{b}.{c}")),
        required: required.map(|(a, b)| format!("{a}.{b}")),
        required_by,
        ok,
        installing: INSTALLING.load(Ordering::SeqCst),
        message,
    }
}

/// Starts the installation if the runtime is insufficient. Returns `true`
/// if an installation was triggered.
pub fn ensure(app: &AppHandle, paths: &Paths) -> bool {
    if status(paths).ok {
        return false;
    }
    install(app.clone(), paths.clone());
    true
}

/// Downloads the official installer from Microsoft and runs it silently.
/// Windows shows the UAC prompt for admin rights once.
pub fn install(app: AppHandle, paths: Paths) {
    if INSTALLING.swap(true, Ordering::SeqCst) {
        return; // already running
    }
    let _ = app.emit("runtime-changed", status(&paths));

    std::thread::spawn(move || {
        let message = match download_and_run(&paths) {
            Ok(text) => text,
            Err(text) => text,
        };
        INSTALLING.store(false, Ordering::SeqCst);
        let _ = app.emit("runtime-changed", status_with(&paths, Some(message)));
    });
}

fn download_and_run(paths: &Paths) -> Result<String, String> {
    catalog::ensure_online()?;
    let dir = paths.tmp.join("downloads");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let target = dir.join("vc_redist.x64.exe");

    let response = catalog::agent()
        .get(REDIST_URL)
        .call()
        .map_err(|e| catalog::describe(REDIST_URL, e))?;
    let mut file = fs::File::create(&target).map_err(|e| e.to_string())?;
    std::io::copy(&mut response.into_reader(), &mut file)
        .map_err(|e| tr!("Download abgebrochen: {e}", "Download interrupted: {e}"))?;
    drop(file);

    let args = ["/install", "/quiet", "/norestart"];
    let code = match Command::new(&target).args(args).status() {
        Ok(status) => status.code().unwrap_or(-1),
        // 740 = ERROR_ELEVATION_REQUIRED: start via PowerShell with "Run as administrator"
        Err(e) if e.raw_os_error() == Some(740) => run_elevated(&target, &args)?,
        Err(e) => return Err(tr!("Installer konnte nicht gestartet werden: {e}", "The installer could not be started: {e}")),
    };
    let _ = fs::remove_file(&target);

    match code {
        0 | 1638 => Ok(tr!("Visual C++ Runtime ist installiert.", "The Visual C++ Runtime is installed.")),
        3010 => Ok(tr!("Visual C++ Runtime ist installiert. Windows empfiehlt einen Neustart.", "The Visual C++ Runtime is installed. Windows recommends a restart.")),
        1602 | 1223 => {
            Err(tr!("Installation abgebrochen: Die Admin-Abfrage wurde nicht bestätigt.", "Installation canceled: the administrator prompt was not confirmed."))
        }
        other => Err(tr!(
            "Der Installer meldet Code {other}. Versuche es manuell: {REDIST_URL}",
            "The installer reported code {other}. Try it manually: {REDIST_URL}"
        )),
    }
}

fn run_elevated(exe: &Path, args: &[&str]) -> Result<i32, String> {
    let script = format!(
        "$p = Start-Process -FilePath '{}' -ArgumentList '{}' -Verb RunAs -Wait -PassThru; exit $p.ExitCode",
        exe.display().to_string().replace('\'', "''"),
        args.join(" ")
    );
    let status = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .status()
        .map_err(|e| e.to_string())?;
    Ok(status.code().unwrap_or(1223))
}

// ---------------------------------------------------------------------------
// Detection
// ---------------------------------------------------------------------------

fn installed_binaries(paths: &Paths) -> Vec<(String, PathBuf)> {
    let mut out = Vec::new();
    for product in [
        Product::Apache,
        Product::Php,
        Product::Mariadb,
        Product::Mysql,
        Product::Postgresql,
    ] {
        let dir = paths.bin.join(product.key());
        for version in services::list_versions(&dir) {
            let base = dir.join(&version);
            let exe = match product {
                Product::Apache => services::locate(&base, "bin/httpd.exe"),
                Product::Php => services::locate(&base, "php.exe"),
                Product::Postgresql => services::locate(&base, "bin/postgres.exe"),
                _ => services::locate(&base, "bin/mariadbd.exe")
                    .or_else(|| services::locate(&base, "bin/mysqld.exe")),
            };
            if let Some(exe) = exe {
                out.push((format!("{} {version}", product.label()), exe));
            }
        }
    }
    out
}

/// Minimum runtime version for this .exe, or `None` if it doesn't need
/// the system runtime.
fn requirement(exe: &Path) -> Option<(u8, u8)> {
    // If the package ships the DLL itself, the system runtime doesn't matter.
    if exe.parent()?.join("vcruntime140.dll").exists() {
        return None;
    }
    let meta = fs::metadata(exe).ok()?;
    let key = (exe.to_path_buf(), meta.len(), meta.modified().ok());

    // Scanning large binaries (mysqld.exe ~ 60 MB) is cached.
    static CACHE: OnceLock<Mutex<HashMap<(PathBuf, u64, Option<SystemTime>), Option<(u8, u8)>>>> =
        OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(hit) = cache.lock().unwrap().get(&key) {
        return *hit;
    }

    let bytes = fs::read(exe).ok()?;
    let result = if imports_vcruntime(&bytes) {
        linker_version(&bytes)
    } else {
        None
    };
    cache.lock().unwrap().insert(key, result);
    result
}

fn imports_vcruntime(bytes: &[u8]) -> bool {
    const NEEDLE: &[u8] = b"vcruntime140";
    bytes
        .windows(NEEDLE.len())
        .any(|w| w.eq_ignore_ascii_case(NEEDLE))
}

/// Reads `MajorLinkerVersion`/`MinorLinkerVersion` from the PE optional header.
fn linker_version(bytes: &[u8]) -> Option<(u8, u8)> {
    if bytes.get(0..2)? != b"MZ" {
        return None;
    }
    let pe = u32::from_le_bytes(bytes.get(0x3c..0x40)?.try_into().ok()?) as usize;
    if bytes.get(pe..pe + 4)? != b"PE\0\0" {
        return None;
    }
    let optional = pe + 24; // signature (4) + COFF header (20)
    Some((*bytes.get(optional + 2)?, *bytes.get(optional + 3)?))
}

/// File version of `System32\vcruntime140.dll`
fn installed_version() -> Option<(u16, u16, u16, u16)> {
    use windows_sys::Win32::Storage::FileSystem::{
        GetFileVersionInfoSizeW, GetFileVersionInfoW, VS_FIXEDFILEINFO, VerQueryValueW,
    };

    let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let dll = Path::new(&root).join("System32").join("vcruntime140.dll");
    if !dll.exists() {
        return None;
    }
    let wide: Vec<u16> = dll.as_os_str().encode_wide().chain(Some(0)).collect();

    unsafe {
        let size = GetFileVersionInfoSizeW(wide.as_ptr(), std::ptr::null_mut());
        if size == 0 {
            return None;
        }
        let mut data = vec![0u8; size as usize];
        if GetFileVersionInfoW(wide.as_ptr(), 0, size, data.as_mut_ptr().cast()) == 0 {
            return None;
        }
        let root_block: Vec<u16> = "\\".encode_utf16().chain(Some(0)).collect();
        let mut info: *mut VS_FIXEDFILEINFO = std::ptr::null_mut();
        let mut len = 0u32;
        if VerQueryValueW(
            data.as_ptr().cast(),
            root_block.as_ptr(),
            (&mut info as *mut *mut VS_FIXEDFILEINFO).cast(),
            &mut len,
        ) == 0
            || info.is_null()
        {
            return None;
        }
        let info = &*info;
        Some((
            (info.dwFileVersionMS >> 16) as u16,
            (info.dwFileVersionMS & 0xffff) as u16,
            (info.dwFileVersionLS >> 16) as u16,
            (info.dwFileVersionLS & 0xffff) as u16,
        ))
    }
}

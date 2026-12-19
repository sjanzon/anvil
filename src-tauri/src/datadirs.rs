//! Data directories of the databases: `data/<engine>-<major.minor>/`.
//! Each version series has its own folder, because the formats differ.
//! Deleting one gives the next start an empty database, e.g. to go back
//! to an older patch version of the same series.

use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use serde::Serialize;
use windows_sys::Win32::UI::Shell::{
    FO_DELETE, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, SHFILEOPSTRUCTW,
    SHFileOperationW,
};

use crate::paths::Paths;
use crate::services::{ServiceId, data_series, list_versions};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DataDir {
    /// Folder name, e.g. "mariadb-11.4" or "postgresql-18"
    pub name: String,
    pub engine: ServiceId,
    /// Version series, e.g. "11.4"
    pub series: String,
    pub size: u64,
    /// Installed versions that use this folder
    pub versions: Vec<String>,
}

fn engine_of(name: &str) -> Option<(ServiceId, &str)> {
    ServiceId::ALL
        .into_iter()
        .filter(|id| id.is_database())
        .find_map(|id| name.strip_prefix(&format!("{}-", id.key())).map(|series| (id, series)))
}

fn size_of(dir: &Path) -> u64 {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| match e.metadata() {
            Ok(m) if m.is_dir() => size_of(&e.path()),
            Ok(m) => m.len(),
            Err(_) => 0,
        })
        .sum()
}

pub fn list(paths: &Paths) -> Vec<DataDir> {
    let mut dirs: Vec<DataDir> = fs::read_dir(&paths.data)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            let (engine, series) = engine_of(&name)?;
            let series = series.to_string();
            let versions = list_versions(&paths.bin.join(engine.key()))
                .into_iter()
                .filter(|v| data_series(engine, v) == series)
                .collect();
            Some(DataDir {
                size: size_of(&e.path()),
                engine,
                series,
                versions,
                name,
            })
        })
        .collect();
    dirs.sort_by(|a, b| a.name.cmp(&b.name));
    dirs
}

/// Moves the folder to the recycle bin, so a mistake can be undone.
pub fn delete(paths: &Paths, name: &str) -> Result<(), String> {
    if engine_of(name).is_none() || name.contains(['/', '\\']) || name.contains("..") {
        return Err(tr!("{name} ist kein Datenverzeichnis.", "{name} is not a data directory."));
    }
    let dir = paths.data.join(name);
    if !dir.is_dir() {
        return Err(tr!("data/{name} gibt es nicht.", "data/{name} does not exist."));
    }
    // Double null-terminated list of paths
    let mut from: Vec<u16> = dir.as_os_str().encode_wide().collect();
    from.extend([0, 0]);
    let mut op = SHFILEOPSTRUCTW {
        hwnd: std::ptr::null_mut(),
        wFunc: FO_DELETE,
        pFrom: from.as_ptr(),
        pTo: std::ptr::null(),
        fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI) as u16,
        fAnyOperationsAborted: 0,
        hNameMappings: std::ptr::null_mut(),
        lpszProgressTitle: std::ptr::null(),
    };
    // SAFETY: `op` and `from` live until the call returns; all pointers are valid or null.
    let code = unsafe { SHFileOperationW(&mut op) };
    if code != 0 || op.fAnyOperationsAborted != 0 || dir.exists() {
        return Err(tr!(
            "data/{name} konnte nicht gelöscht werden (Code {code}). Läuft die Datenbank noch?",
            "data/{name} could not be deleted (code {code}). Is the database still running?"
        ));
    }
    Ok(())
}

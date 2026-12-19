//! File browser and editor for the projects in `www/`.
//!
//! Every path from the UI is relative to a project folder and is checked
//! against it after resolving symlinks and junctions, so the UI can never
//! read or write outside `www/<project>/`.

use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, UNIX_EPOCH};

use notify::{RecursiveMode, Watcher};
use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::paths::Paths;
use crate::projects;

/// Larger files are not opened in the editor.
pub const MAX_SIZE: u64 = 2 * 1024 * 1024;

/// Folders that are often huge and rarely edited by hand: shown dimmed
const HEAVY: [&str; 5] = ["node_modules", "vendor", ".git", ".idea", ".vscode"];

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub name: String,
    pub dir: bool,
    pub size: u64,
    /// node_modules, vendor, .git and the like
    pub heavy: bool,
}

#[derive(Serialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Encoding {
    Utf8,
    /// Not valid UTF-8: read byte by byte as ISO-8859-1, which round-trips
    Latin1,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileContent {
    /// Without BOM, line endings as `\n`
    pub text: String,
    /// Last change in milliseconds; sent back on save to detect conflicts
    pub modified: u64,
    pub crlf: bool,
    pub bom: bool,
    pub encoding: Encoding,
}

/// What `write` needs to restore the original format of the file
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Format {
    pub crlf: bool,
    pub bom: bool,
    pub encoding: String,
}

/// Error text the UI recognizes: the file changed since it was read.
pub const CONFLICT: &str = "CONFLICT";

// ---------------------------------------------------------------------------
// Paths
// ---------------------------------------------------------------------------

/// Project folder, canonical (with `\\?\` prefix)
fn root(paths: &Paths, project: &str) -> Result<PathBuf, String> {
    let dir = projects::dir(paths, project)?;
    dir.canonicalize().map_err(|e| format!("www/{project}: {e}"))
}

/// Only plain names separated by `/`: no drive, no root, no `..`
fn relative(rel: &str) -> Result<PathBuf, String> {
    let mut out = PathBuf::new();
    for part in Path::new(rel).components() {
        match part {
            Component::Normal(p) => out.push(p),
            Component::CurDir => {}
            _ => return Err(tr!("Ungültiger Pfad: {rel}", "Invalid path: {rel}")),
        }
    }
    Ok(out)
}

/// An existing file or folder inside the project
fn existing(paths: &Paths, project: &str, rel: &str) -> Result<(PathBuf, PathBuf), String> {
    let root = root(paths, project)?;
    let path = root
        .join(relative(rel)?)
        .canonicalize()
        .map_err(|_| tr!("{rel} gibt es nicht.", "{rel} does not exist."))?;
    if !path.starts_with(&root) {
        return Err(tr!("{rel} liegt außerhalb des Projekts.", "{rel} is outside the project."));
    }
    Ok((root, path))
}

/// A path that does not exist yet; its parent folder must be inside the project.
fn fresh(paths: &Paths, project: &str, rel: &str) -> Result<PathBuf, String> {
    let rel_path = relative(rel)?;
    let name = rel_path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| tr!("Ungültiger Pfad: {rel}", "Invalid path: {rel}"))?;
    check_name(name)?;
    let parent = rel_path.parent().unwrap_or(Path::new(""));
    let (_, dir) = existing(paths, project, &parent.to_string_lossy())?;
    if !dir.is_dir() {
        return Err(tr!("{} ist kein Ordner.", "{} is not a folder.", parent.display()));
    }
    let path = dir.join(name);
    if fs::symlink_metadata(&path).is_ok() {
        return Err(tr!("{rel} gibt es schon.", "{rel} already exists."));
    }
    Ok(path)
}

/// File names Windows accepts
pub fn check_name(name: &str) -> Result<(), String> {
    const RESERVED: [&str; 22] = [
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7",
        "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
    ];
    let stem = name.split('.').next().unwrap_or("").to_ascii_uppercase();
    if name.is_empty()
        || name == "."
        || name == ".."
        || name.ends_with(['.', ' '])
        || name.chars().any(|c| c < ' ' || "<>:\"/\\|?*".contains(c))
        || RESERVED.contains(&stem.as_str())
    {
        return Err(tr!("„{name}“ ist kein gültiger Dateiname.", "“{name}” is not a valid file name."));
    }
    Ok(())
}

fn modified_ms(path: &Path) -> u64 {
    path.metadata()
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// Reading and writing
// ---------------------------------------------------------------------------

pub fn list(paths: &Paths, project: &str, rel: &str) -> Result<Vec<Entry>, String> {
    let (_, dir) = existing(paths, project, rel)?;
    let mut entries: Vec<Entry> = fs::read_dir(&dir)
        .map_err(|e| e.to_string())?
        .flatten()
        .map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            // Follows junctions and symlinks, like Explorer
            let meta = fs::metadata(e.path()).ok();
            let dir = meta.as_ref().is_some_and(|m| m.is_dir());
            Entry {
                heavy: dir && HEAVY.contains(&name.as_str()),
                size: if dir { 0 } else { meta.map_or(0, |m| m.len()) },
                dir,
                name,
            }
        })
        .collect();
    entries.sort_by(|a, b| {
        b.dir
            .cmp(&a.dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(entries)
}

pub fn read(paths: &Paths, project: &str, rel: &str) -> Result<FileContent, String> {
    let (_, path) = existing(paths, project, rel)?;
    let meta = path.metadata().map_err(|e| e.to_string())?;
    if !meta.is_file() {
        return Err(tr!("{rel} ist keine Datei.", "{rel} is not a file."));
    }
    if meta.len() > MAX_SIZE {
        return Err(tr!(
            "{rel} ist zu groß für den Editor ({} MB, höchstens {} MB).",
            "{rel} is too large for the editor ({} MB, at most {} MB).",
            meta.len() / 1024 / 1024,
            MAX_SIZE / 1024 / 1024
        ));
    }
    let bytes = fs::read(&path).map_err(|e| e.to_string())?;
    let mut content = decode(&bytes).ok_or_else(|| tr!("{rel} ist eine Binärdatei.", "{rel} is a binary file."))?;
    content.modified = modified_ms(&path);
    Ok(content)
}

fn decode(bytes: &[u8]) -> Option<FileContent> {
    // A NUL byte near the start: images, archives, fonts …
    if bytes[..bytes.len().min(8192)].contains(&0) {
        return None;
    }
    let (bom, body) = match bytes.strip_prefix(b"\xEF\xBB\xBF") {
        Some(rest) => (true, rest),
        None => (false, bytes),
    };
    let (text, encoding) = match std::str::from_utf8(body) {
        Ok(s) => (s.to_string(), Encoding::Utf8),
        Err(_) => (body.iter().map(|&b| b as char).collect(), Encoding::Latin1),
    };
    let crlf = text.contains("\r\n");
    Some(FileContent {
        text: text.replace("\r\n", "\n"),
        modified: 0,
        crlf,
        bom,
        encoding,
    })
}

fn encode(text: &str, format: &Format) -> Result<Vec<u8>, String> {
    let text = if format.crlf {
        text.replace("\r\n", "\n").replace('\n', "\r\n")
    } else {
        text.to_string()
    };
    let mut out = Vec::with_capacity(text.len() + 3);
    if format.bom {
        out.extend_from_slice(b"\xEF\xBB\xBF");
    }
    if format.encoding == "latin1" {
        for c in text.chars() {
            let code = c as u32;
            if code > 0xFF {
                return Err(tr!(
                    "„{c}“ gibt es in der Kodierung der Datei (Latin-1) nicht.",
                    "“{c}” does not exist in the encoding of the file (Latin-1)."
                ));
            }
            out.push(code as u8);
        }
    } else {
        out.extend_from_slice(text.as_bytes());
    }
    Ok(out)
}

/// Saves the file and returns its new modification time. With `expected`,
/// refuses to overwrite a file that changed since it was read.
pub fn write(
    paths: &Paths,
    project: &str,
    rel: &str,
    text: &str,
    format: &Format,
    expected: Option<u64>,
) -> Result<u64, String> {
    let (_, path) = existing(paths, project, rel)?;
    if !path.is_file() {
        return Err(tr!("{rel} ist keine Datei.", "{rel} is not a file."));
    }
    if let Some(expected) = expected {
        if modified_ms(&path) != expected {
            return Err(CONFLICT.into());
        }
    }
    let bytes = encode(text, format)?;
    fs::write(&path, bytes).map_err(|e| format!("{rel}: {e}"))?;
    Ok(modified_ms(&path))
}

// ---------------------------------------------------------------------------
// File operations
// ---------------------------------------------------------------------------

pub fn create(paths: &Paths, project: &str, rel: &str, dir: bool) -> Result<(), String> {
    let path = fresh(paths, project, rel)?;
    let result = if dir {
        fs::create_dir(&path)
    } else {
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map(|_| ())
    };
    result.map_err(|e| format!("{rel}: {e}"))
}

pub fn rename(paths: &Paths, project: &str, from: &str, to: &str) -> Result<(), String> {
    if relative(from)?.as_os_str().is_empty() {
        return Err(tr!("Der Projektordner selbst wird hier nicht umbenannt.", "The project folder itself cannot be renamed here."));
    }
    let (_, source) = existing(paths, project, from)?;
    let target = if from != to && from.eq_ignore_ascii_case(to) {
        // Only the case changes ("Index.php" → "index.php"): the target already "exists"
        let name = relative(to)?;
        let name = name.file_name().and_then(|n| n.to_str()).unwrap_or_default();
        check_name(name)?;
        source.with_file_name(name)
    } else {
        fresh(paths, project, to)?
    };
    fs::rename(&source, &target).map_err(|e| format!("{from}: {e}"))
}

/// Moves the file or folder to the recycle bin.
pub fn delete(paths: &Paths, project: &str, rel: &str) -> Result<(), String> {
    if relative(rel)?.as_os_str().is_empty() {
        return Err(tr!("Der Projektordner selbst wird hier nicht gelöscht.", "The project folder itself cannot be deleted here."));
    }
    let (_, path) = existing(paths, project, rel)?;
    recycle(&path).map_err(|e| format!("{rel}: {e}"))
}

fn recycle(path: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::{
        FO_DELETE, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT,
        SHFILEOPSTRUCTW, SHFileOperationW,
    };
    // The shell does not understand the `\\?\` prefix of canonical paths
    let plain = path.to_string_lossy();
    let plain = plain.strip_prefix(r"\\?\").unwrap_or(&plain);
    // Double NUL-terminated list of paths
    let mut from: Vec<u16> = std::ffi::OsStr::new(plain).encode_wide().collect();
    from.extend([0, 0]);
    let mut op = SHFILEOPSTRUCTW {
        hwnd: std::ptr::null_mut(),
        wFunc: FO_DELETE,
        pFrom: from.as_ptr(),
        pTo: std::ptr::null(),
        fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_SILENT) as u16,
        fAnyOperationsAborted: 0,
        hNameMappings: std::ptr::null_mut(),
        lpszProgressTitle: std::ptr::null(),
    };
    // SAFETY: `op` and `from` live until the call returns.
    let code = unsafe { SHFileOperationW(&mut op) };
    if code != 0 || op.fAnyOperationsAborted != 0 {
        return Err(tr!("Konnte nicht in den Papierkorb verschoben werden (Code {code}).", "Could not be moved to the recycle bin (code {code})."));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// External editor
// ---------------------------------------------------------------------------

/// VS Code's `code` command, if it is on the PATH
pub fn vscode() -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join("code.cmd"))
        .find(|p| p.is_file())
}

/// Opens the project in VS Code, with `file` as the open file.
pub fn open_in_vscode(paths: &Paths, project: &str, file: Option<&str>) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let code = vscode().ok_or_else(|| tr!("VS Code wurde nicht gefunden (Befehl „code“ fehlt im PATH).", "VS Code was not found (the command “code” is missing from the PATH)."))?;
    let dir = projects::dir(paths, project)?;
    let mut cmd = std::process::Command::new("cmd.exe");
    cmd.arg("/C").arg(&code).arg(&dir);
    if let Some(file) = file {
        let (_, path) = existing(paths, project, file)?;
        let plain = path.to_string_lossy().trim_start_matches(r"\\?\").to_string();
        cmd.arg("--goto").arg(plain);
    }
    cmd.creation_flags(crate::services::CREATE_NO_WINDOW)
        .spawn()
        .map(|_| ())
        .map_err(|e| tr!("VS Code konnte nicht gestartet werden: {e}", "VS Code could not be started: {e}"))
}

// ---------------------------------------------------------------------------
// Watching
// ---------------------------------------------------------------------------

/// Changes in the watched project, relative paths with `/`
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct FilesChanged {
    pub project: String,
    pub paths: Vec<String>,
}

/// The project whose folder is currently watched
#[derive(Default)]
pub struct Watch(Mutex<Option<(String, notify::RecommendedWatcher)>>);

impl Watch {
    /// Watches `project` and emits `files-changed`; replaces the previous watch.
    pub fn start(&self, app: AppHandle, paths: &Paths, project: &str) -> Result<(), String> {
        let mut current = self.0.lock().unwrap();
        if current.as_ref().is_some_and(|(name, _)| name == project) {
            return Ok(());
        }
        *current = None;
        let root = root(paths, project)?;
        let (tx, rx) = mpsc::channel::<notify::Result<notify::Event>>();
        let mut watcher = notify::recommended_watcher(tx).map_err(|e| e.to_string())?;
        watcher
            .watch(&root, RecursiveMode::Recursive)
            .map_err(|e| e.to_string())?;
        let name = project.to_string();
        // Collects events for a moment: npm install or git checkout send thousands
        thread::spawn(move || {
            while let Ok(first) = rx.recv() {
                let mut batch = vec![first];
                while let Ok(next) = rx.recv_timeout(Duration::from_millis(250)) {
                    batch.push(next);
                    if batch.len() > 5000 {
                        break;
                    }
                }
                let mut changed: Vec<String> = batch
                    .into_iter()
                    .flatten()
                    .flat_map(|e| e.paths)
                    .filter_map(|p| relative_to(&root, &p))
                    .collect();
                changed.sort();
                changed.dedup();
                if !changed.is_empty() {
                    let _ = app.emit(
                        "files-changed",
                        FilesChanged {
                            project: name.clone(),
                            paths: changed,
                        },
                    );
                }
            }
            // The channel closes when the watcher is dropped
        });
        *current = Some((project.to_string(), watcher));
        Ok(())
    }

    pub fn stop(&self) {
        *self.0.lock().unwrap() = None;
    }
}

// ---------------------------------------------------------------------------
// Unsaved changes
// ---------------------------------------------------------------------------

/// The editor has unsaved changes: quitting asks first.
#[derive(Default)]
pub struct Unsaved(pub std::sync::atomic::AtomicBool);

/// Quitting would lose changes: shows the window and lets the editor ask.
/// Returns true if quitting was held back.
pub fn hold_quit(app: &AppHandle) -> bool {
    use tauri::Manager;
    let unsaved = app
        .try_state::<Unsaved>()
        .is_some_and(|u| u.0.load(std::sync::atomic::Ordering::Relaxed));
    if unsaved {
        crate::tray::show_window(app);
        let _ = app.emit("quit-held", ());
    }
    unsaved
}

fn relative_to(root: &Path, path: &Path) -> Option<String> {
    let rel = path.strip_prefix(root).ok()?;
    let parts: Vec<String> = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_string())
        .collect();
    Some(parts.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_paths_leaving_the_project() {
        assert!(relative("../secret").is_err());
        assert!(relative("a/../../b").is_err());
        assert!(relative("C:/Windows").is_err());
        assert!(relative("/etc").is_err());
        assert!(relative(r"\\server\share").is_err());
        assert_eq!(relative("a/./b").unwrap(), PathBuf::from("a").join("b"));
        assert!(relative("").unwrap().as_os_str().is_empty());
    }

    #[test]
    fn checks_file_names() {
        assert!(check_name("index.php").is_ok());
        assert!(check_name(".htaccess").is_ok());
        assert!(check_name("a:b").is_err());
        assert!(check_name("con.txt").is_err());
        assert!(check_name("name.").is_err());
        assert!(check_name("").is_err());
    }

    #[test]
    fn keeps_the_file_format() {
        let original = b"\xEF\xBB\xBF<?php\r\necho 1;\r\n";
        let content = decode(original).unwrap();
        assert!(content.bom && content.crlf);
        assert_eq!(content.text, "<?php\necho 1;\n");
        let format = Format { crlf: true, bom: true, encoding: "utf8".into() };
        assert_eq!(encode(&content.text, &format).unwrap(), original);
    }

    #[test]
    fn round_trips_latin1() {
        let original = b"Gr\xFC\xDFe\n";
        let content = decode(original).unwrap();
        assert_eq!(content.encoding, Encoding::Latin1);
        assert_eq!(content.text, "Grüße\n");
        let format = Format { crlf: false, bom: false, encoding: "latin1".into() };
        assert_eq!(encode(&content.text, &format).unwrap(), original);
        assert!(encode("€", &format).is_err());
    }

    #[test]
    fn detects_binary_files() {
        assert!(decode(b"\x89PNG\r\n\x1a\n\0\0").is_none());
    }

    /// Creates a project with a junction pointing outside of it.
    #[test]
    fn stays_inside_the_project() {
        let base = std::env::temp_dir().join(format!("anvil-files-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let paths = Paths::from_root(base.clone());
        fs::create_dir_all(paths.www.join("shop/sub")).unwrap();
        fs::write(paths.www.join("shop/sub/a.txt"), "a").unwrap();
        fs::create_dir_all(base.join("outside")).unwrap();
        fs::write(base.join("outside/secret.txt"), "x").unwrap();
        // Junctions need no admin rights
        let status = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(paths.www.join("shop/link"))
            .arg(base.join("outside"))
            .output()
            .unwrap();

        assert!(read(&paths, "shop", "sub/a.txt").is_ok());
        assert!(read(&paths, "shop", "../outside/secret.txt").is_err());
        if status.status.success() {
            assert!(read(&paths, "shop", "link/secret.txt").is_err());
        }
        assert!(create(&paths, "shop", "sub/new.php", false).is_ok());
        assert!(create(&paths, "shop", "sub/new.php", false).is_err());
        assert!(rename(&paths, "shop", "sub/new.php", "sub/New.php").is_ok());
        assert!(rename(&paths, "shop", "", "x").is_err());
        let _ = fs::remove_dir_all(&base);
    }
}

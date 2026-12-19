//! Live logs: a background thread checks `logs/` for new bytes every 400 ms
//! and sends new lines to the UI as the `log-lines` event.
//! Polling instead of file system events, because Apache and MySQL keep their
//! logs open and Windows then doesn't report changes reliably.

use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter};

const MAX_CHUNK: u64 = 1024 * 1024;

#[derive(Serialize, Clone)]
pub struct LogLines {
    pub file: String,
    pub lines: Vec<String>,
}

#[derive(Serialize)]
pub struct LogFile {
    pub name: String,
    pub size: u64,
}

pub fn spawn_tailer(app: AppHandle, dir: PathBuf) {
    thread::spawn(move || {
        // On startup only report new lines; the GUI fetches old content via `read_log`.
        let mut offsets: HashMap<String, u64> =
            list(&dir).into_iter().map(|f| (f.name, f.size)).collect();
        // Partial lines without a line break, completed on the next pass
        let mut partial: HashMap<String, String> = HashMap::new();

        loop {
            thread::sleep(Duration::from_millis(400));
            for file in list(&dir) {
                let offset = offsets.entry(file.name.clone()).or_insert(0);
                if file.size < *offset {
                    // File was truncated
                    *offset = 0;
                    partial.remove(&file.name);
                }
                if file.size == *offset {
                    continue;
                }
                let start = (*offset).max(file.size.saturating_sub(MAX_CHUNK));
                let Ok(bytes) = read_range(&dir.join(&file.name), start, file.size) else {
                    continue;
                };
                *offset = file.size;

                let buffer = partial.entry(file.name.clone()).or_default();
                buffer.push_str(&String::from_utf8_lossy(&bytes));
                let mut lines: Vec<String> = buffer
                    .split('\n')
                    .map(|l| l.trim_end_matches('\r').to_string())
                    .collect();
                *buffer = lines.pop().unwrap_or_default();
                lines.retain(|l| !l.trim().is_empty());

                if !lines.is_empty() {
                    let _ = app.emit(
                        "log-lines",
                        LogLines {
                            file: file.name,
                            lines,
                        },
                    );
                }
            }
        }
    });
}

pub fn list(dir: &Path) -> Vec<LogFile> {
    let mut files: Vec<LogFile> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "log"))
        .filter_map(|e| {
            let meta = e.metadata().ok()?;
            meta.is_file().then(|| LogFile {
                name: e.file_name().to_string_lossy().to_string(),
                size: meta.len(),
            })
        })
        .collect();
    files.sort_by(|a, b| a.name.cmp(&b.name));
    files
}

pub fn tail(dir: &Path, name: &str, count: usize) -> Result<Vec<String>, String> {
    let path = checked(dir, name)?;
    let size = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
    let bytes = read_range(&path, size.saturating_sub(512 * 1024), size).unwrap_or_default();
    let text = String::from_utf8_lossy(&bytes);
    let lines: Vec<String> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(str::to_string)
        .collect();
    Ok(lines[lines.len().saturating_sub(count)..].to_vec())
}

pub fn clear(dir: &Path, name: &str) -> Result<(), String> {
    let path = checked(dir, name)?;
    OpenOptions::new()
        .write(true)
        .open(&path)
        .and_then(|f| f.set_len(0))
        .map_err(|e| tr!("{name} konnte nicht geleert werden: {e}", "{name} could not be cleared: {e}"))
}

/// Opens the log file in Windows Notepad.
pub fn open_in_editor(dir: &Path, name: &str) -> Result<(), String> {
    let path = checked(dir, name)?;
    if !path.is_file() {
        return Err(tr!("{name} gibt es nicht mehr.", "{name} no longer exists."));
    }
    std::process::Command::new("notepad.exe")
        .arg(&path)
        .spawn()
        .map(|_| ())
        .map_err(|e| tr!("Editor konnte nicht gestartet werden: {e}", "The editor could not be started: {e}"))
}

/// Prevents the UI from reading files outside `logs/`.
fn checked(dir: &Path, name: &str) -> Result<PathBuf, String> {
    if name.contains(['/', '\\']) || name.contains("..") || !name.ends_with(".log") {
        return Err(tr!("Ungültiger Logname: {name}", "Invalid log name: {name}"));
    }
    Ok(dir.join(name))
}

fn read_range(path: &Path, start: u64, end: u64) -> std::io::Result<Vec<u8>> {
    let mut file = File::open(path)?;
    file.seek(SeekFrom::Start(start))?;
    let mut bytes = Vec::with_capacity((end - start) as usize);
    file.take(end - start).read_to_end(&mut bytes)?;
    Ok(bytes)
}

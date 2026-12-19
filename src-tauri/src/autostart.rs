//! "Start with Windows": an entry under HKCU\…\Run, no admin rights needed.
//! Anvil then starts with `--minimized`, i.e. only in the notification area.

use std::os::windows::process::CommandExt;
use std::process::Command;

use crate::services::CREATE_NO_WINDOW;

const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE: &str = "Anvil";
pub const MINIMIZED_ARG: &str = "--minimized";

fn exe() -> Result<String, String> {
    std::env::current_exe()
        .map(|p| p.display().to_string())
        .map_err(|e| e.to_string())
}

fn reg(args: &[&str]) -> Result<std::process::Output, String> {
    Command::new("reg")
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("reg.exe: {e}"))
}

/// Only counts if the entry points to this anvil.exe. A portable folder that
/// was moved leaves a stale entry behind, which is replaced when turned on again.
pub fn enabled() -> bool {
    let Ok(exe) = exe() else { return false };
    reg(&["query", RUN_KEY, "/v", VALUE]).is_ok_and(|out| {
        out.status.success()
            && String::from_utf8_lossy(&out.stdout)
                .to_lowercase()
                .contains(&exe.to_lowercase())
    })
}

pub fn set(enabled: bool) -> Result<(), String> {
    let out = if enabled {
        let command = format!("\"{}\" {MINIMIZED_ARG}", exe()?);
        reg(&["add", RUN_KEY, "/v", VALUE, "/t", "REG_SZ", "/d", &command, "/f"])?
    } else {
        let out = reg(&["delete", RUN_KEY, "/v", VALUE, "/f"])?;
        // Not present is fine as well
        if !out.status.success() && !self::enabled() {
            return Ok(());
        }
        out
    };
    if out.status.success() {
        Ok(())
    } else {
        Err(tr!(
            "Autostart konnte nicht geändert werden: {}",
            "Autostart could not be changed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

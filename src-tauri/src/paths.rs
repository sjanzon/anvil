//! All Anvil paths hang off a single root folder.
//! This makes the app portable: move the folder, start it, done.

use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Paths {
    pub root: PathBuf,
    pub bin: PathBuf,
    pub etc: PathBuf,
    pub data: PathBuf,
    pub www: PathBuf,
    pub logs: PathBuf,
    pub templates: PathBuf,
    pub tmp: PathBuf,
}

impl Paths {
    /// Order:
    /// 1. Environment variable `ANVIL_ROOT` (handy for testing)
    /// 2. In debug builds: `<project>/runtime`, so `target/` stays clean
    /// 3. Otherwise: the folder containing `anvil.exe`
    pub fn resolve() -> Self {
        let root = if let Ok(custom) = std::env::var("ANVIL_ROOT") {
            PathBuf::from(custom)
        } else if cfg!(debug_assertions) {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .expect("project folder")
                .join("runtime")
        } else {
            std::env::current_exe()
                .ok()
                .and_then(|exe| exe.parent().map(Path::to_path_buf))
                .unwrap_or_else(|| PathBuf::from("."))
        };
        Self::from_root(root)
    }

    pub fn from_root(root: PathBuf) -> Self {
        Self {
            bin: root.join("bin"),
            etc: root.join("etc"),
            data: root.join("data"),
            www: root.join("www"),
            logs: root.join("logs"),
            templates: root.join("templates"),
            tmp: root.join("tmp"),
            root,
        }
    }

    /// Creates the folder structure if it doesn't exist yet.
    pub fn ensure(&self) -> io::Result<()> {
        for dir in [
            &self.etc,
            &self.data,
            &self.www,
            &self.logs,
            &self.templates,
            &self.tmp,
        ] {
            std::fs::create_dir_all(dir)?;
        }
        for key in [
            "apache", "php", "mariadb", "mysql", "postgresql", "phpmyadmin", "adminer", "mailpit",
            "composer", "node",
        ] {
            std::fs::create_dir_all(self.bin.join(key))?;
        }
        Ok(())
    }
}

/// On Windows, Apache, PHP and MySQL work best with forward slashes,
/// especially in config files (backslashes would be escape characters there).
pub fn slash(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

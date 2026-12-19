//! A terminal in which PHP, Composer, Node.js and the database clients of the
//! selected versions are on the PATH, without touching the system PATH.

use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::paths::{Paths, slash};
use crate::services::{CREATE_NO_WINDOW, ServiceId, list_versions, locate, pick_version};
use crate::settings::Settings;

/// The selected Composer version: path to composer.phar
pub fn composer_phar(paths: &Paths, s: &Settings) -> Option<(String, PathBuf)> {
    let dir = paths.bin.join("composer");
    let version = pick_version(&list_versions(&dir), s.composer_version.as_deref())?;
    let phar = locate(&dir.join(&version), "composer.phar")?;
    Some((version, phar))
}

/// The selected Node.js version: folder containing node.exe, npm.cmd and npx.cmd
pub fn node_dir(paths: &Paths, s: &Settings) -> Option<(String, PathBuf)> {
    let dir = paths.bin.join("node");
    let version = pick_version(&list_versions(&dir), s.node_version.as_deref())?;
    let exe = locate(&dir.join(&version), "node.exe")?;
    Some((version, exe.parent()?.to_path_buf()))
}

/// Writes `etc/cli/` with wrappers and returns the environment for the terminal.
fn environment(paths: &Paths, s: &Settings) -> Result<(Vec<(String, String)>, Vec<String>), String> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    let mut env: Vec<(String, String)> = Vec::new();
    let mut tools: Vec<String> = Vec::new();

    let cli = paths.etc.join("cli");
    fs::create_dir_all(&cli).map_err(|e| e.to_string())?;
    dirs.push(cli.clone());

    if let Some((version, php_dir)) = crate::php::active(paths, s) {
        let ini_dir = crate::php::write_cli_ini(paths, s, &version, &php_dir)?;
        env.push(("PHPRC".into(), ini_dir.display().to_string()));
        if let Some(cnf) = crate::php::openssl_conf(&php_dir) {
            env.push(("OPENSSL_CONF".into(), cnf.display().to_string()));
        }
        dirs.push(php_dir);
        tools.push(format!("php {version}"));
    }

    let wrapper = cli.join("composer.bat");
    match composer_phar(paths, s) {
        Some((version, phar)) => {
            fs::write(
                &wrapper,
                format!("@php \"{}\" %*\r\n", phar.display()),
            )
            .map_err(|e| e.to_string())?;
            // Cache and global packages stay in the portable folder
            env.push((
                "COMPOSER_HOME".into(),
                paths.data.join("composer").display().to_string(),
            ));
            tools.push(format!("composer {version}"));
        }
        None => {
            let _ = fs::remove_file(&wrapper);
        }
    }

    // Both bring a `mysql` client; the first one on the PATH wins, MariaDB's
    // also talks to MySQL. With the same port it reaches whichever is running.
    for db in [ServiceId::Mariadb, ServiceId::Mysql] {
        let db_dir = paths.bin.join(db.key());
        let Some(version) = pick_version(&list_versions(&db_dir), s.version(db)) else {
            continue;
        };
        let client = locate(&db_dir.join(&version), "bin/mysql.exe")
            .or_else(|| locate(&db_dir.join(&version), "bin/mariadb.exe"));
        if let Some(bin) = client.as_deref().and_then(Path::parent) {
            dirs.push(bin.to_path_buf());
            tools.push(format!("{} {version}", db.key()));
        }
    }

    let pg_dir = paths.bin.join("postgresql");
    if let Some(version) = pick_version(&list_versions(&pg_dir), s.postgresql_version.as_deref()) {
        if let Some(pg) = crate::services::find_postgres(&pg_dir.join(&version)) {
            dirs.push(pg.bin);
            // psql, pg_dump & co. connect to Anvil's server without arguments
            env.push(("PGHOST".into(), "127.0.0.1".into()));
            env.push(("PGPORT".into(), s.pg_port.to_string()));
            env.push(("PGUSER".into(), "postgres".into()));
            tools.push(format!("postgresql {version}"));
        }
    }

    if let Some((version, node)) = node_dir(paths, s) {
        dirs.push(node);
        // Global packages and the cache stay in the portable folder
        let global = paths.data.join("npm");
        fs::create_dir_all(&global).map_err(|e| e.to_string())?;
        env.push(("npm_config_prefix".into(), global.display().to_string()));
        env.push((
            "npm_config_cache".into(),
            paths.data.join("npm-cache").display().to_string(),
        ));
        dirs.push(global);
        tools.push(format!("node {version}"));
    }

    let mut parts: Vec<String> = dirs.iter().map(|d| d.display().to_string()).collect();
    parts.push(std::env::var("PATH").unwrap_or_default());
    env.push(("PATH".into(), parts.join(";")));
    env.push(("ANVIL_ROOT".into(), slash(&paths.root)));
    Ok((env, tools))
}

/// Opens a new console window in `dir`.
pub fn open_terminal(paths: &Paths, s: &Settings, dir: &Path) -> Result<(), String> {
    let (env, tools) = environment(paths, s)?;
    let banner = if tools.is_empty() {
        tr!("Anvil: noch kein PHP installiert.", "Anvil: no PHP installed yet.")
    } else {
        format!("Anvil: {}", tools.join(", "))
    };
    // Via `start`: a console started directly would inherit Anvil's
    // standard handles (a pipe or nothing in the dev build), read end-of-file
    // on stdin and close immediately. `start` gives the new console its own.
    // `title` and `echo` run in the new console, then it stays open (/K).
    Command::new("cmd.exe")
        .raw_arg(format!(
            "/C start \"Anvil\" cmd.exe /K \"title Anvil & echo {banner} & echo.\""
        ))
        .current_dir(dir)
        .envs(env)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map(|_| ())
        .map_err(|e| tr!("Terminal konnte nicht geöffnet werden: {e}", "The terminal could not be opened: {e}"))
}

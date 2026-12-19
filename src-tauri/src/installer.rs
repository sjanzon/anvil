//! Installs packages in three ways:
//! 1. Download from the catalog           -> `download_and_install`
//! 2. Drag & drop a ZIP onto the window   -> `install_file`
//! 3. Drop a ZIP into the `install/` folder -> `spawn_watcher` (automatic)
//!
//! All three end up in `install_zip`, which detects the package type from its contents.
//! Progress is sent to the UI as the `install-progress` event.

use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter};
use zip::ZipArchive;

use crate::catalog::{self, Product, Release};
use crate::paths::Paths;
use crate::runtime;

#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Downloading,
    Verifying,
    Extracting,
    Done,
    Failed,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    /// "php-8.4.28" for downloads, otherwise the file name
    pub id: String,
    pub source: String,
    pub product: Option<Product>,
    pub version: Option<String>,
    pub phase: Phase,
    pub done: u64,
    pub total: u64,
    pub message: Option<String>,
}

struct Reporter {
    app: AppHandle,
    progress: Progress,
    last: Instant,
}

impl Reporter {
    fn new(
        app: &AppHandle,
        id: String,
        source: &str,
        product: Option<Product>,
        version: Option<String>,
    ) -> Self {
        Self {
            app: app.clone(),
            progress: Progress {
                id,
                source: source.into(),
                product,
                version,
                phase: Phase::Downloading,
                done: 0,
                total: 0,
                message: None,
            },
            last: Instant::now() - Duration::from_secs(1),
        }
    }

    fn phase(&mut self, phase: Phase) {
        self.progress.phase = phase;
        self.progress.done = 0;
        self.send();
    }

    /// Send intermediate progress at most every 150 ms, otherwise it floods the GUI.
    fn tick(&mut self, done: u64, total: u64) {
        self.progress.done = done;
        self.progress.total = total;
        if self.last.elapsed() > Duration::from_millis(150) {
            self.send();
        }
    }

    fn finish(&mut self, result: &Result<(Product, String), String>) {
        match result {
            Ok((product, version)) => {
                self.progress.product = Some(*product);
                self.progress.version = Some(version.clone());
                self.progress.phase = Phase::Done;
                self.progress.message = None;
            }
            Err(e) => {
                self.progress.phase = Phase::Failed;
                self.progress.message = Some(e.clone());
            }
        }
        self.send();
    }

    fn send(&mut self) {
        self.last = Instant::now();
        let _ = self.app.emit("install-progress", self.progress.clone());
    }
}

/// After each installation: refresh the GUI and check or install the runtime.
fn after_install(app: &AppHandle, paths: &Paths) {
    let _ = app.emit("packages-changed", ());
    let _ = app.emit("runtime-changed", runtime::status(paths));
    runtime::ensure(app, paths);
}

// ---------------------------------------------------------------------------
// 1. Download
// ---------------------------------------------------------------------------

pub fn download_and_install(app: AppHandle, paths: Paths, release: Release) {
    thread::spawn(move || {
        let id = format!("{}-{}", release.product.key(), release.version);
        let mut report = Reporter::new(
            &app,
            id,
            "download",
            Some(release.product),
            Some(release.version.clone()),
        );
        report.send();
        let result = download(&paths, &release, &mut report);
        report.finish(&result);
        if result.is_ok() {
            after_install(&app, &paths);
        }
    });
}

fn download(
    paths: &Paths,
    release: &Release,
    report: &mut Reporter,
) -> Result<(Product, String), String> {
    catalog::ensure_online()?;
    let target = paths.bin.join(release.product.key()).join(&release.version);
    if target.exists() {
        return Err(tr!(
            "{} {} ist bereits installiert.",
            "{} {} is already installed.",
            release.product.label(),
            release.version
        ));
    }

    let dir = paths.tmp.join("downloads");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let partial = dir.join(format!("{}.part", release.file));
    let zip_path = dir.join(&release.file);

    let response = catalog::agent()
        .get(&release.url)
        .call()
        .map_err(|e| catalog::describe(&release.url, e))?;
    let total = response
        .header("Content-Length")
        .and_then(|s| s.parse().ok())
        .or(release.size)
        .unwrap_or(0);

    let mut reader = response.into_reader();
    let mut file = File::create(&partial).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 256 * 1024];
    let mut done = 0u64;
    loop {
        let n = reader
            .read(&mut buffer)
            .map_err(|e| tr!("Download abgebrochen: {e}", "Download interrupted: {e}"))?;
        if n == 0 {
            break;
        }
        file.write_all(&buffer[..n]).map_err(|e| e.to_string())?;
        hasher.update(&buffer[..n]);
        done += n as u64;
        report.tick(done, total.max(done));
    }
    drop(file);

    report.phase(Phase::Verifying);
    let actual = hex(&hasher.finalize());
    let expected = release.sha256.clone().or_else(|| {
        let url = release.sha256_url.as_ref()?;
        let text = catalog::get_text(&catalog::agent(), url).ok()?;
        checksum_for(&text, &release.file)
    });
    if let Some(expected) = expected {
        if !expected.eq_ignore_ascii_case(&actual) {
            let _ = fs::remove_file(&partial);
            return Err(
                tr!("Die Prüfsumme stimmt nicht. Der Download ist beschädigt, bitte erneut versuchen.", "The checksum does not match. The download is damaged, please try again."),
            );
        }
    }
    fs::rename(&partial, &zip_path).map_err(|e| e.to_string())?;

    // Single files instead of ZIPs
    let single = match release.product {
        Product::Composer => Some("composer.phar"),
        Product::Adminer => Some("adminer.php"),
        _ => None,
    };
    if let Some(name) = single {
        let result = install_single(paths, release.product, &zip_path, &release.version, name);
        let _ = fs::remove_file(&zip_path);
        return result;
    }

    let result = install_zip(
        paths,
        &zip_path,
        Some(release.product),
        Some(&release.version),
        report,
    );
    let _ = fs::remove_file(&zip_path);
    result
}

// ---------------------------------------------------------------------------
// 2. Drag & Drop
// ---------------------------------------------------------------------------

pub fn install_file(app: AppHandle, paths: Paths, file: PathBuf) {
    thread::spawn(move || {
        let name = file
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let mut report = Reporter::new(&app, name, "file", None, None);
        report.phase(Phase::Extracting);
        let result = install_zip(&paths, &file, None, None, &mut report);
        report.finish(&result);
        if result.is_ok() {
            after_install(&app, &paths);
        }
    });
}

// ---------------------------------------------------------------------------
// 3. `install/` folder
// ---------------------------------------------------------------------------

/// Checks `install/` every 2 seconds. A ZIP is only touched once its size
/// stays the same for two passes, i.e. it has finished copying.
/// Successfully installed ZIPs are moved to `install/installiert/`.
pub fn spawn_watcher(app: AppHandle, paths: Paths) {
    thread::spawn(move || {
        let dir = paths.root.join("install");
        let done_dir = dir.join("installiert");
        let mut sizes: HashMap<PathBuf, u64> = HashMap::new();
        let mut failed: HashSet<(PathBuf, u64)> = HashSet::new();

        loop {
            thread::sleep(Duration::from_secs(2));
            let Ok(entries) = fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                let is_zip = path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("zip"));
                let Ok(meta) = entry.metadata() else { continue };
                if !is_zip || !meta.is_file() {
                    continue;
                }
                let size = meta.len();
                let stable = sizes.insert(path.clone(), size) == Some(size);
                if !stable || failed.contains(&(path.clone(), size)) {
                    continue;
                }

                let name = entry.file_name().to_string_lossy().to_string();
                let mut report = Reporter::new(&app, name.clone(), "folder", None, None);
                report.phase(Phase::Extracting);
                let result = install_zip(&paths, &path, None, None, &mut report);
                report.finish(&result);

                if result.is_ok() {
                    let _ = fs::create_dir_all(&done_dir);
                    let target = done_dir.join(&name);
                    let _ = fs::remove_file(&target);
                    let _ = fs::rename(&path, &target);
                    sizes.remove(&path);
                    after_install(&app, &paths);
                } else {
                    // Don't retry endlessly; only once the file changes
                    failed.insert((path, size));
                }
            }
        }
    });
}

// ---------------------------------------------------------------------------
// Extracting
// ---------------------------------------------------------------------------

fn install_zip(
    paths: &Paths,
    zip_path: &Path,
    expected: Option<Product>,
    version: Option<&str>,
    report: &mut Reporter,
) -> Result<(Product, String), String> {
    let file = File::open(zip_path).map_err(|e| format!("{}: {e}", zip_path.display()))?;
    let mut archive = ZipArchive::new(file).map_err(|e| tr!("Keine gültige ZIP-Datei: {e}", "Not a valid ZIP file: {e}"))?;
    let names: Vec<String> = archive.file_names().map(|n| n.replace('\\', "/")).collect();

    let (product, prefix) = detect(&names).ok_or_else(|| tr!("Unbekanntes Paket. Erkannt werden Apache, PHP, MariaDB, MySQL, PostgreSQL, phpMyAdmin, Mailpit und Node.js als ZIP für Windows x64.", "Unknown package. Anvil recognizes Apache, PHP, MariaDB, MySQL, PostgreSQL, phpMyAdmin, Mailpit and Node.js as ZIP files for Windows x64."))?;
    if let Some(expected) = expected {
        if expected != product {
            return Err(tr!(
                "Erwartet war {}, die ZIP enthält aber {}.",
                "Expected {}, but the ZIP file contains {}.",
                expected.label(),
                product.label()
            ));
        }
    }
    if product == Product::Php && !names.iter().any(|n| n.ends_with("apache2_4.dll")) {
        return Err(
            tr!("Das ist die „Non Thread Safe“-Variante von PHP. Für Apache wird die „Thread Safe“-Variante gebraucht.", "This is the “Non Thread Safe” build of PHP. Apache needs the “Thread Safe” build."),
        );
    }

    let stem = zip_path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let version = version
        .map(str::to_string)
        .or_else(|| version_in(&stem))
        .or_else(|| version_in(&prefix))
        .ok_or_else(|| {
            tr!(
                "Version nicht erkennbar. Benenne die Datei z. B. {}-1.2.3.zip.",
                "The version could not be detected. Rename the file, for example to {}-1.2.3.zip.",
                product.key()
            )
        })?;

    report.progress.product = Some(product);
    report.progress.version = Some(version.clone());

    let product_dir = paths.bin.join(product.key());
    let target = product_dir.join(&version);
    if target.exists() {
        return Err(tr!(
            "{} {version} ist bereits installiert.",
            "{} {version} is already installed.",
            product.label()
        ));
    }

    // Extract to a staging folder first, then rename: if anything fails,
    // no half-finished installation is left behind.
    let staging = product_dir.join(format!(".{version}.partial"));
    let _ = fs::remove_dir_all(&staging);
    fs::create_dir_all(&staging).map_err(|e| e.to_string())?;

    let result = (|| -> Result<(), String> {
        let total = archive.len() as u64;
        for i in 0..archive.len() {
            let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
            // `enclosed_name` prevents "Zip Slip" (paths like ../../Windows)
            let Some(path) = entry.enclosed_name() else {
                continue;
            };
            let rel = path.to_string_lossy().replace('\\', "/");
            let Some(rel) = rel.strip_prefix(&prefix) else {
                continue;
            };
            if rel.is_empty() || skipped(product, rel) {
                continue;
            }
            let out = staging.join(rel);
            if entry.is_dir() {
                fs::create_dir_all(&out).map_err(|e| e.to_string())?;
            } else {
                if let Some(parent) = out.parent() {
                    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                }
                let mut file = File::create(&out).map_err(|e| format!("{}: {e}", out.display()))?;
                io::copy(&mut entry, &mut file)
                    .map_err(|e| tr!("Entpacken fehlgeschlagen: {e}", "Extracting failed: {e}"))?;
            }
            report.tick(i as u64 + 1, total);
        }
        Ok(())
    })();

    if let Err(e) = result {
        let _ = fs::remove_dir_all(&staging);
        return Err(e);
    }
    if let Err(e) = rename_retrying(&staging, &target) {
        let _ = fs::remove_dir_all(&staging);
        return Err(tr!(
            "{} {version} konnte nicht abgeschlossen werden: {e}. Vermutlich greift gerade ein anderes Programm (z. B. Virenscanner, Explorer) auf den Ordner zu.",
            "{} {version} could not be completed: {e}. Another program (for example a virus scanner or Explorer) is probably using the folder.",
            product.label()
        ));
    }
    Ok((product, version))
}

/// Parts of a package Anvil never uses. The PostgreSQL ZIP brings pgAdmin along,
/// which alone is over 800 MB; Adminer covers that in the browser.
fn skipped(product: Product, rel: &str) -> bool {
    product == Product::Postgresql
        && ["pgAdmin 4/", "StackBuilder/", "doc/", "include/", "symbols/"]
            .iter()
            .any(|dir| rel.starts_with(dir))
}

/// `SHASUMS256.txt` lists many files (`<hash>  <file>`); a `.sha256` file only one.
fn checksum_for(text: &str, file: &str) -> Option<String> {
    let line = text
        .lines()
        .find(|l| l.split_whitespace().last().is_some_and(|name| name.trim_start_matches('*') == file))
        .or_else(|| text.lines().find(|l| !l.trim().is_empty()))?;
    line.split_whitespace().next().map(str::to_lowercase)
}

/// Composer and Adminer: `bin/<product>/<version>/<name>`
fn install_single(
    paths: &Paths,
    product: Product,
    file: &Path,
    version: &str,
    name: &str,
) -> Result<(Product, String), String> {
    let dir = paths.bin.join(product.key());
    let staging = dir.join(format!(".{version}.partial"));
    let _ = fs::remove_dir_all(&staging);
    fs::create_dir_all(&staging).map_err(|e| e.to_string())?;
    fs::copy(file, staging.join(name)).map_err(|e| e.to_string())?;
    rename_retrying(&staging, &dir.join(version)).map_err(|e| {
        let _ = fs::remove_dir_all(&staging);
        tr!("{} {version} konnte nicht abgeschlossen werden: {e}", "{} {version} could not be completed: {e}", product.label())
    })?;
    Ok((product, version.to_string()))
}

/// Virus scanners and the indexing service briefly open freshly written files;
/// meanwhile renaming the folder fails with "Access denied".
fn rename_retrying(from: &Path, to: &Path) -> io::Result<()> {
    let mut attempt = 0;
    loop {
        match fs::rename(from, to) {
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied && attempt < 20 => {
                attempt += 1;
                std::thread::sleep(std::time::Duration::from_millis(250));
            }
            result => return result,
        }
    }
}

/// Detects the package by a marker file and returns the path prefix
/// that is stripped during extraction (e.g. "Apache24/").
fn detect(names: &[String]) -> Option<(Product, String)> {
    let find = |marker: &str| -> Option<String> {
        names
            .iter()
            .filter_map(|n| n.strip_suffix(marker))
            .filter(|p| p.is_empty() || (p.ends_with('/') && p.matches('/').count() <= 2))
            .min_by_key(|p| p.len())
            .map(str::to_string)
    };

    if let Some(prefix) = find("bin/postgres.exe") {
        return Some((Product::Postgresql, prefix));
    }
    if let Some(prefix) = find("bin/httpd.exe") {
        return Some((Product::Apache, prefix));
    }
    if let Some(prefix) = find("bin/mariadbd.exe") {
        return Some((Product::Mariadb, prefix));
    }
    if let Some(prefix) = find("bin/mysqld.exe") {
        let mariadb = names.iter().any(|n| n.contains("bin/mariadb"));
        return Some((
            if mariadb {
                Product::Mariadb
            } else {
                Product::Mysql
            },
            prefix,
        ));
    }
    if let Some(prefix) = find("config.sample.inc.php") {
        return Some((Product::Phpmyadmin, prefix));
    }
    if let Some(prefix) = find("php.exe") {
        return Some((Product::Php, prefix));
    }
    if let Some(prefix) = find("mailpit.exe") {
        return Some((Product::Mailpit, prefix));
    }
    if let Some(prefix) = find("node.exe") {
        return Some((Product::Node, prefix));
    }
    None
}

/// First version number in a name: "httpd-2.4.71-261112-win64" -> "2.4.71"
fn version_in(text: &str) -> Option<String> {
    let mut current = String::new();
    for c in text.chars().chain(Some(' ')) {
        if c.is_ascii_digit() || (c == '.' && !current.is_empty()) {
            current.push(c);
        } else {
            let candidate = current.trim_end_matches('.');
            if candidate.contains('.') {
                return Some(candidate.to_string());
            }
            current.clear();
        }
    }
    None
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

// ---------------------------------------------------------------------------
// Installed packages
// ---------------------------------------------------------------------------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Installed {
    pub product: Product,
    pub versions: Vec<String>,
}

pub fn installed(paths: &Paths) -> Vec<Installed> {
    Product::ALL
        .iter()
        .map(|p| Installed {
            product: *p,
            versions: crate::services::list_versions(&paths.bin.join(p.key())),
        })
        .collect()
}

pub fn remove(paths: &Paths, product: Product, version: &str) -> Result<(), String> {
    if version.contains(['/', '\\']) || version.contains("..") || version.is_empty() {
        return Err(tr!("Ungültige Version.", "Invalid version."));
    }
    let dir = paths.bin.join(product.key()).join(version);
    if !dir.is_dir() {
        return Err(tr!(
            "{} {version} ist nicht installiert.",
            "{} {version} is not installed.",
            product.label()
        ));
    }
    // A process that was just stopped may hold its files for a moment
    let mut attempt = 0;
    loop {
        match fs::remove_dir_all(&dir) {
            Ok(()) => return Ok(()),
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied && attempt < 20 => {
                attempt += 1;
                thread::sleep(Duration::from_millis(250));
            }
            Err(e) => {
                return Err(tr!(
                    "{} {version} konnte nicht entfernt werden. Nutzt ein anderes Programm die Dateien? ({e})",
                    "{} {version} could not be removed. Is another program using the files? ({e})",
                    product.label()
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn detects_packages_and_prefix() {
        let apache = names(&[
            "ReadMe.txt",
            "Apache24/",
            "Apache24/bin/httpd.exe",
            "Apache24/conf/httpd.conf",
        ]);
        assert_eq!(detect(&apache), Some((Product::Apache, "Apache24/".into())));

        let php = names(&["php.exe", "php8apache2_4.dll", "ext/php_curl.dll"]);
        assert_eq!(detect(&php), Some((Product::Php, String::new())));

        let maria = names(&[
            "mariadb-12.3.4-winx64/bin/mariadbd.exe",
            "mariadb-12.3.4-winx64/bin/mariadb.exe",
        ]);
        assert_eq!(
            detect(&maria),
            Some((Product::Mariadb, "mariadb-12.3.4-winx64/".into()))
        );

        let mysql = names(&[
            "mysql-8.4.13-winx64/bin/mysqld.exe",
            "mysql-8.4.13-winx64/bin/mysql.exe",
        ]);
        assert_eq!(
            detect(&mysql),
            Some((Product::Mysql, "mysql-8.4.13-winx64/".into()))
        );

        let pma = names(&[
            "phpMyAdmin-5.2.3-all-languages/index.php",
            "phpMyAdmin-5.2.3-all-languages/config.sample.inc.php",
        ]);
        assert_eq!(
            detect(&pma),
            Some((
                Product::Phpmyadmin,
                "phpMyAdmin-5.2.3-all-languages/".into()
            ))
        );

        let mailpit = names(&["LICENSE", "README.md", "mailpit.exe"]);
        assert_eq!(detect(&mailpit), Some((Product::Mailpit, String::new())));

        let pg = names(&[
            "pgsql/bin/postgres.exe",
            "pgsql/bin/psql.exe",
            "pgsql/pgAdmin 4/runtime/psql.exe",
        ]);
        assert_eq!(detect(&pg), Some((Product::Postgresql, "pgsql/".into())));
        assert!(skipped(Product::Postgresql, "pgAdmin 4/runtime/psql.exe"));
        assert!(!skipped(Product::Postgresql, "bin/psql.exe"));

        let node = names(&["node-v24.11.1-win-x64/node.exe", "node-v24.11.1-win-x64/npm.cmd"]);
        assert_eq!(detect(&node), Some((Product::Node, "node-v24.11.1-win-x64/".into())));

        assert_eq!(detect(&names(&["foo/bar.txt"])), None);
    }

    #[test]
    fn picks_checksum_of_the_right_file() {
        let sums = "aaa  node-v24.0.0-win-arm64.zip
bbb  node-v24.0.0-win-x64.zip
";
        assert_eq!(checksum_for(sums, "node-v24.0.0-win-x64.zip").as_deref(), Some("bbb"));
        assert_eq!(checksum_for("CCC  composer.phar
", "composer-2.8.1.phar").as_deref(), Some("ccc"));
        assert_eq!(checksum_for("DDD
", "x.zip").as_deref(), Some("ddd"));
    }

    #[test]
    fn reads_versions_from_names() {
        assert_eq!(
            version_in("httpd-2.4.71-261112-Win64-VS18").as_deref(),
            Some("2.4.71")
        );
        assert_eq!(
            version_in("php-8.4.28-Win32-vs17-x64").as_deref(),
            Some("8.4.28")
        );
        assert_eq!(
            version_in("phpMyAdmin-5.2.3-all-languages").as_deref(),
            Some("5.2.3")
        );
        assert_eq!(version_in("mysql-8.4.13-winx64").as_deref(), Some("8.4.13"));
        assert_eq!(
            version_in("postgresql-18.7-2-windows-x64-binaries").as_deref(),
            Some("18.7")
        );
        assert_eq!(version_in("node-v24.11.1-win-x64").as_deref(), Some("24.11.1"));
        assert_eq!(version_in("apache"), None);
    }
}

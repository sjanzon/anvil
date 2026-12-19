//! PHP configuration: which extensions are loaded, the most important
//! php.ini values and Xdebug. Stored in `anvil.json` under `php`,
//! applies to all PHP versions. Extensions missing from a version
//! are simply skipped when writing php.ini.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::catalog;
use crate::paths::{Paths, slash};
use crate::services::{self, ServiceId};
use crate::settings::Settings;

/// Selection used until the user changes anything
pub const DEFAULT_EXTENSIONS: [&str; 15] = [
    "curl",
    "exif",
    "fileinfo",
    "gd",
    "intl",
    "mbstring",
    "mysqli",
    "openssl",
    "pdo_mysql",
    "pdo_pgsql",
    "pdo_sqlite",
    "pgsql",
    "sodium",
    "sqlite3",
    "zip",
];

/// Test modules of the PHP builds and everything handled separately as `zend_extension`
const HIDDEN: [&str; 4] = ["dl_test", "zend_test", "opcache", "xdebug"];

pub const XDEBUG_MODES: [&str; 5] = ["develop", "debug", "coverage", "profile", "trace"];

const XDEBUG_PAGE: &str = "https://xdebug.org/download";

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct PhpConfig {
    /// `None` = default selection ([`DEFAULT_EXTENSIONS`])
    pub extensions: Option<Vec<String>>,
    pub memory_limit: String,
    pub max_execution_time: u32,
    pub post_max_size: String,
    pub upload_max_filesize: String,
    pub display_errors: bool,
    pub timezone: String,
    pub opcache: bool,
    pub xdebug: XdebugConfig,
}

impl Default for PhpConfig {
    fn default() -> Self {
        Self {
            extensions: None,
            memory_limit: "512M".into(),
            // Enough for migrations and imports, but stops infinite loops quickly.
            // With step debugging, render_ini writes 0 instead, see debug_unlimited().
            max_execution_time: 120,
            post_max_size: "512M".into(),
            upload_max_filesize: "256M".into(),
            display_errors: true,
            timezone: "Europe/Berlin".into(),
            opcache: true,
            xdebug: XdebugConfig::default(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum StartWithRequest {
    /// Only with the `XDEBUG_TRIGGER` cookie, GET or POST parameter (browser extension)
    #[default]
    Trigger,
    /// On every request
    Yes,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct XdebugConfig {
    pub enabled: bool,
    pub modes: Vec<String>,
    pub start_with_request: StartWithRequest,
    pub client_host: String,
    pub client_port: u16,
    pub idekey: String,
}

impl Default for XdebugConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            modes: vec!["develop".into(), "debug".into()],
            start_with_request: StartWithRequest::default(),
            client_host: "127.0.0.1".into(),
            client_port: 9003,
            idekey: String::new(),
        }
    }
}

impl PhpConfig {
    pub fn enabled_extensions(&self) -> Vec<String> {
        self.extensions
            .clone()
            .unwrap_or_else(|| DEFAULT_EXTENSIONS.iter().map(|e| e.to_string()).collect())
    }

    /// Everything that goes into php.ini is validated. Otherwise a line break
    /// in a value could inject arbitrary additional directives.
    pub fn validate(&self) -> Result<(), String> {
        for (name, value) in [
            ("memory_limit", &self.memory_limit),
            ("post_max_size", &self.post_max_size),
            ("upload_max_filesize", &self.upload_max_filesize),
        ] {
            if !is_size(value) {
                return Err(tr!(
                    "{name}: „{value}“ ist keine gültige Größe, z. B. 256M, 2G oder -1.",
                    "{name}: “{value}” is not a valid size, for example 256M, 2G or -1."
                ));
            }
        }
        if self.timezone.is_empty() || !only(&self.timezone, "/_+-") {
            return Err(tr!(
                "„{}“ ist keine gültige Zeitzone, z. B. Europe/Berlin.",
                "“{}” is not a valid time zone, for example Europe/Berlin.",
                self.timezone
            ));
        }
        for ext in self.extensions.iter().flatten() {
            if ext.is_empty() || !only(ext, "_") {
                return Err(tr!("Ungültiger Extension-Name: {ext}", "Invalid extension name: {ext}"));
            }
        }
        let x = &self.xdebug;
        if let Some(mode) = x.modes.iter().find(|m| !XDEBUG_MODES.contains(&m.as_str())) {
            return Err(tr!("Unbekannter Xdebug-Modus: {mode}", "Unknown Xdebug mode: {mode}"));
        }
        if x.client_host.is_empty() || !only(&x.client_host, ".-:") {
            return Err(tr!("„{}“ ist kein gültiger Host.", "“{}” is not a valid host.", x.client_host));
        }
        if x.client_port == 0 {
            return Err(tr!("Port 0 ist nicht erlaubt.", "Port 0 is not allowed."));
        }
        if !only(&x.idekey, "._-") {
            return Err(tr!("Der IDE-Key darf nur Buchstaben, Ziffern, Punkt, Binde- und Unterstrich enthalten.", "The IDE key may only contain letters, digits, dots, hyphens and underscores."));
        }
        Ok(())
    }
}

fn only(value: &str, extra: &str) -> bool {
    value
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || extra.contains(c))
}

/// `128M`, `2G`, `1024`, `-1`
fn is_size(value: &str) -> bool {
    if value == "-1" {
        return true;
    }
    let digits = value
        .strip_suffix(['K', 'M', 'G', 'k', 'm', 'g'])
        .unwrap_or(value);
    !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())
}

// ---------------------------------------------------------------------------
// Inspecting the installed PHP version
// ---------------------------------------------------------------------------

/// Selected PHP version and its folder containing php.exe
pub fn active(paths: &Paths, settings: &Settings) -> Option<(String, PathBuf)> {
    let dir = paths.bin.join("php");
    let version = services::pick_version(
        &services::list_versions(&dir),
        settings.php_version.as_deref(),
    )?;
    let php = services::find_php(&dir.join(&version))?;
    Some((version, php.dir))
}

/// All `ext/php_*.dll` except test modules, Opcache and Xdebug
pub fn available_extensions(php_dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(php_dir.join("ext"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_lowercase();
            name.strip_prefix("php_")?
                .strip_suffix(".dll")
                .map(str::to_string)
        })
        .filter(|name| !HIDDEN.iter().any(|h| name.starts_with(h)))
        .collect();
    names.sort();
    names
}

/// Since PHP 8.5 Opcache is built in; before that it is a separate DLL.
fn opcache_dll(php_dir: &Path) -> Option<PathBuf> {
    Some(php_dir.join("ext").join("php_opcache.dll")).filter(|p| p.is_file())
}

/// Xdebug is present as `ext/php_xdebug*.dll`, downloaded by Anvil or placed manually.
pub fn xdebug_dll(php_dir: &Path) -> Option<PathBuf> {
    fs::read_dir(php_dir.join("ext"))
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| {
            let name = p
                .file_name()
                .map(|n| n.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            name.starts_with("php_xdebug") && name.ends_with(".dll")
        })
}

/// "php_xdebug-3.5.3-8.5-ts-vs17-x86_64.dll" and "php_xdebug-3.5.3.dll" -> "3.5.3"
fn xdebug_version(dll: &Path) -> Option<String> {
    let stem = dll.file_stem()?.to_string_lossy().to_string();
    let rest = stem.strip_prefix("php_xdebug-")?;
    let version = rest.split('-').next()?;
    version
        .starts_with(|c: char| c.is_ascii_digit())
        .then(|| version.to_string())
}

// ---------------------------------------------------------------------------
// php.ini
// ---------------------------------------------------------------------------

fn ini_dir(paths: &Paths, version: &str) -> PathBuf {
    paths.etc.join("php").join(version)
}

/// Xdebug doesn't lift `max_execution_time`, it only blocks `set_time_limit()`
/// during a session. On Windows PHP measures wall-clock time for this, so every
/// pause at a breakpoint counts and the limit ends the session.
/// With step debugging active there is therefore no time limit.
pub fn debug_unlimited(c: &PhpConfig, php_dir: &Path) -> bool {
    c.xdebug.enabled && c.xdebug.modes.iter().any(|m| m == "debug") && xdebug_dll(php_dir).is_some()
}

/// Contents of php.ini for this version, from template and settings
fn render_ini(paths: &Paths, settings: &Settings, php_dir: &Path) -> String {
    let c = &settings.php;
    let root = slash(&paths.root);

    let mut extensions = Vec::new();
    if c.opcache && opcache_dll(php_dir).is_some() {
        extensions.push("zend_extension=opcache".to_string());
    }
    let mut loaded = Vec::new();
    for ext in c.enabled_extensions() {
        if php_dir.join("ext").join(format!("php_{ext}.dll")).is_file() {
            extensions.push(format!("extension={ext}"));
            loaded.push(ext);
        }
    }
    let extension_config = extension_settings(&loaded, &root, db_port(paths, settings));

    let exec_time = if debug_unlimited(c, php_dir) {
        "0".to_string()
    } else {
        c.max_execution_time.to_string()
    };

    let xdebug = match xdebug_dll(php_dir) {
        Some(dll) if c.xdebug.enabled => {
            let x = &c.xdebug;
            let mode = if x.modes.is_empty() {
                "off".to_string()
            } else {
                x.modes.join(",")
            };
            let start = match x.start_with_request {
                StartWithRequest::Trigger => "trigger",
                StartWithRequest::Yes => "yes",
            };
            let mut lines = vec![
                format!("zend_extension = \"{}\"", slash(&dll)),
                format!("xdebug.mode = {mode}"),
                format!("xdebug.start_with_request = {start}"),
                format!("xdebug.client_host = {}", x.client_host),
                format!("xdebug.client_port = {}", x.client_port),
                format!("xdebug.output_dir = \"{root}/tmp/xdebug\""),
                format!("xdebug.log = \"{root}/logs/xdebug.log\""),
                // Warnings only, e.g. when no IDE is listening on the port
                "xdebug.log_level = 3".to_string(),
            ];
            if !x.idekey.is_empty() {
                lines.push(format!("xdebug.idekey = {}", x.idekey));
            }
            lines.join("\n")
        }
        Some(_) => "; Xdebug is installed but turned off.".to_string(),
        None => "; Xdebug is not installed.".to_string(),
    };

    let on_off = |b: bool| if b { "On" } else { "Off" }.to_string();
    let display = on_off(c.display_errors);
    let opcache = if c.opcache { "1" } else { "0" }.to_string();
    let ca = match ca_bundle(paths) {
        Some(file) => format!(
            "curl.cainfo = \"{0}\"\nopenssl.cafile = \"{0}\"",
            slash(&file)
        ),
        None => "; No certificate bundle downloaded yet (etc/ssl/cacert.pem).".to_string(),
    };
    let template = services::template(paths, "php.ini.tpl");
    let mut text = services::fill(
        &template,
        &[
            ("ROOT", root.clone()),
            ("PHP_DIR", slash(php_dir)),
            ("EXTENSIONS", extensions.join("\n")),
            ("EXTENSION_CONFIG", extension_config.clone()),
            ("MEMORY_LIMIT", c.memory_limit.clone()),
            ("MAX_EXECUTION_TIME", exec_time.clone()),
            ("MAX_INPUT_TIME", c.max_execution_time.to_string()),
            ("POST_MAX_SIZE", c.post_max_size.clone()),
            ("UPLOAD_MAX_FILESIZE", c.upload_max_filesize.clone()),
            ("DISPLAY_ERRORS", display.clone()),
            ("TIMEZONE", c.timezone.clone()),
            ("OPCACHE", opcache.clone()),
            ("XDEBUG", xdebug.clone()),
            ("CA_BUNDLE", ca.clone()),
            ("SMTP_PORT", settings.smtp_port.to_string()),
        ],
    );

    // Custom templates from older Anvil versions don't know all placeholders.
    // Whatever is missing is appended: later directives override earlier ones.
    let fallback: [(&str, String); 11] = [
        ("EXTENSION_CONFIG", extension_config),
        ("MEMORY_LIMIT", format!("memory_limit = {}", c.memory_limit)),
        (
            "MAX_EXECUTION_TIME",
            format!(
                "max_execution_time = {exec_time}\nmax_input_time = {}",
                c.max_execution_time
            ),
        ),
        (
            "POST_MAX_SIZE",
            format!("post_max_size = {}", c.post_max_size),
        ),
        (
            "UPLOAD_MAX_FILESIZE",
            format!("upload_max_filesize = {}", c.upload_max_filesize),
        ),
        (
            "DISPLAY_ERRORS",
            format!("display_errors = {display}\ndisplay_startup_errors = {display}"),
        ),
        ("TIMEZONE", format!("date.timezone = {}", c.timezone)),
        ("OPCACHE", format!("opcache.enable = {opcache}")),
        ("XDEBUG", xdebug),
        ("CA_BUNDLE", ca),
        (
            "SMTP_PORT",
            format!("SMTP = 127.0.0.1\nsmtp_port = {}", settings.smtp_port),
        ),
    ];
    let missing: Vec<&String> = fallback
        .iter()
        .filter(|(key, _)| !template.contains(&format!("{{{{{key}}}}}")))
        .map(|(_, lines)| lines)
        .collect();
    if !missing.is_empty() {
        text.push_str(
            "\n\n; From the PHP tab – the custom template has no placeholder for these\n[PHP]\n",
        );
        for lines in missing {
            text.push_str(lines);
            text.push('\n');
        }
    }
    text
}

/// Settings for extensions that don't work properly with PHP's defaults on
/// Windows. Only for loaded extensions, so the php.ini stays readable.
fn extension_settings(loaded: &[String], root: &str, db_port: u16) -> String {
    let has = |name: &str| loaded.iter().any(|e| e == name);
    let mut lines = Vec::new();
    if has("ffi") {
        // The default "preload" only allows FFI in preload scripts and the CLI
        lines.push("ffi.enable = true".to_string());
    }
    if has("soap") {
        // The default /tmp doesn't exist on Windows
        lines.push(format!("soap.wsdl_cache_dir = \"{root}/tmp\""));
    }
    if has("mysqli") {
        // new mysqli('127.0.0.1', 'root') reaches Anvil's database without a port
        lines.push(format!("mysqli.default_port = {db_port}"));
    }
    if lines.is_empty() {
        "; No selected extension needs settings here.".to_string()
    } else {
        lines.join("\n")
    }
}

/// Port of the installed database server, MariaDB first (like phpMyAdmin)
fn db_port(paths: &Paths, settings: &Settings) -> u16 {
    [ServiceId::Mariadb, ServiceId::Mysql]
        .into_iter()
        .find(|id| !services::list_versions(&paths.bin.join(id.key())).is_empty())
        .map(|id| settings.port(id))
        .unwrap_or(settings.mariadb_port)
}

/// openssl.cnf of the PHP build. Without it (env `OPENSSL_CONF`)
/// openssl_pkey_new() and openssl_csr_new() fail on Windows.
pub fn openssl_conf(php_dir: &Path) -> Option<PathBuf> {
    Some(php_dir.join("extras").join("ssl").join("openssl.cnf")).filter(|f| f.is_file())
}

// ---------------------------------------------------------------------------
// Certificates
// ---------------------------------------------------------------------------

const CA_URL: &str = "https://curl.se/ca/cacert.pem";

fn ca_file(paths: &Paths) -> PathBuf {
    paths.etc.join("ssl").join("cacert.pem")
}

pub fn ca_bundle(paths: &Paths) -> Option<PathBuf> {
    Some(ca_file(paths)).filter(|p| p.is_file())
}

/// Downloads the certificate bundle from curl.se (Mozilla list) once in the background.
/// Without network access it is simply missing; PHP still runs.
pub fn spawn_ca_download(paths: Paths) {
    if ca_bundle(&paths).is_some() || catalog::is_offline() {
        return;
    }
    std::thread::spawn(move || {
        let Ok(text) = catalog::get_text(&catalog::agent(), CA_URL) else {
            return;
        };
        if !text.contains("BEGIN CERTIFICATE") {
            return;
        }
        let file = ca_file(&paths);
        if let Some(dir) = file.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let partial = file.with_extension("partial");
        if fs::write(&partial, text).is_ok() {
            let _ = fs::rename(&partial, &file);
        }
    });
}

/// Writes `etc/php/<version>/php.ini` and returns the folder (for `PHPIniDir`).
pub fn write_ini(
    paths: &Paths,
    settings: &Settings,
    version: &str,
    php_dir: &Path,
) -> Result<PathBuf, String> {
    let dir = ini_dir(paths, version);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(paths.tmp.join("xdebug")).map_err(|e| e.to_string())?;
    let file = dir.join("php.ini");
    fs::write(&file, render_ini(paths, settings, php_dir))
        .map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(dir)
}

/// Opens the last written php.ini of the selected PHP version in Windows Notepad.
pub fn open_ini(paths: &Paths, settings: &Settings) -> Result<(), String> {
    let (version, _) = active(paths, settings).ok_or_else(|| tr!("Keine PHP-Version installiert.", "No PHP version is installed."))?;
    let file = ini_dir(paths, &version).join("php.ini");
    if !file.is_file() {
        return Err(tr!("Die php.ini entsteht beim ersten Start von Apache.", "php.ini is created when Apache starts for the first time."));
    }
    std::process::Command::new("notepad.exe")
        .arg(&file)
        .spawn()
        .map(|_| ())
        .map_err(|e| tr!("Editor konnte nicht gestartet werden: {e}", "The editor could not be started: {e}"))
}

/// php.ini for the command line (terminal, Composer). Kept separately so
/// writing it doesn't hide that a running Apache still uses an older php.ini.
pub fn write_cli_ini(
    paths: &Paths,
    settings: &Settings,
    version: &str,
    php_dir: &Path,
) -> Result<PathBuf, String> {
    let dir = paths.etc.join("php-cli").join(version);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let file = dir.join("php.ini");
    fs::write(&file, render_ini(paths, settings, php_dir))
        .map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(dir)
}

/// Does the written php.ini differ from what the settings produce?
/// If so, a running Apache is still using the old state.
pub fn is_stale(paths: &Paths, settings: &Settings) -> bool {
    let Some((version, php_dir)) = active(paths, settings) else {
        return false;
    };
    let current = fs::read_to_string(ini_dir(paths, &version).join("php.ini")).unwrap_or_default();
    current != render_ini(paths, settings, &php_dir)
}

// ---------------------------------------------------------------------------
// For the UI
// ---------------------------------------------------------------------------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionInfo {
    pub name: String,
    pub enabled: bool,
    /// Part of the default selection
    pub default: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct XdebugInstall {
    pub file: String,
    pub version: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PhpOverview {
    pub versions: Vec<String>,
    pub version: Option<String>,
    pub extensions: Vec<ExtensionInfo>,
    /// Opcache is built in (PHP 8.5+) or present as a DLL
    pub opcache_dll: bool,
    pub xdebug: Option<XdebugInstall>,
    pub config: PhpConfig,
    /// Built-in values for the reset buttons
    pub defaults: PhpConfig,
    /// Apache is running with an outdated php.ini
    pub pending: bool,
}

pub fn overview(paths: &Paths, settings: &Settings, apache_running: bool) -> PhpOverview {
    let versions = services::list_versions(&paths.bin.join("php"));
    let active = active(paths, settings);
    let enabled = settings.php.enabled_extensions();
    let (extensions, opcache, xdebug) = match &active {
        None => (Vec::new(), false, None),
        Some((_, dir)) => (
            available_extensions(dir)
                .into_iter()
                .map(|name| ExtensionInfo {
                    enabled: enabled.contains(&name),
                    default: DEFAULT_EXTENSIONS.contains(&name.as_str()),
                    name,
                })
                .collect(),
            opcache_dll(dir).is_some(),
            xdebug_dll(dir).map(|dll| XdebugInstall {
                file: dll
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string(),
                version: xdebug_version(&dll),
            }),
        ),
    };
    PhpOverview {
        versions,
        version: active.map(|(v, _)| v),
        extensions,
        opcache_dll: opcache,
        xdebug,
        config: settings.php.clone(),
        defaults: PhpConfig::default(),
        pending: apache_running && is_stale(paths, settings),
    }
}

// ---------------------------------------------------------------------------
// Downloading Xdebug
// ---------------------------------------------------------------------------

#[derive(Debug, PartialEq)]
struct XdebugBuild {
    file: String,
    version: String,
    stable: bool,
}

/// Finds the matching thread-safe x64 build on the download page.
/// Stable versions take precedence over alpha, beta and RC.
fn pick_xdebug(html: &str, php_mm: &str) -> Option<XdebugBuild> {
    let mut builds: Vec<XdebugBuild> = html
        .match_indices("php_xdebug-")
        .filter_map(|(start, _)| {
            let rest = &html[start..];
            let file = &rest[..rest.find(".dll")? + 4];
            let parts: Vec<&str> = file
                .strip_prefix("php_xdebug-")?
                .strip_suffix(".dll")?
                .split('-')
                .collect();
            match parts.as_slice() {
                [version, mm, "ts", _vs, "x86_64"] if *mm == php_mm => Some(XdebugBuild {
                    file: file.to_string(),
                    version: version.to_string(),
                    stable: version.chars().all(|c| c.is_ascii_digit() || c == '.'),
                }),
                _ => None,
            }
        })
        .collect();
    builds.sort_by_key(|b| {
        (
            std::cmp::Reverse(b.stable),
            std::cmp::Reverse(catalog::version_key(&b.version)),
        )
    });
    builds.into_iter().next()
}

/// Downloads Xdebug for the selected PHP version into `ext/` and returns the version.
pub fn install_xdebug(paths: &Paths, settings: &Settings) -> Result<String, String> {
    let (version, php_dir) =
        active(paths, settings).ok_or_else(|| tr!("Es ist keine PHP-Version installiert.", "No PHP version is installed."))?;
    let mm = services::major_minor(&version);

    catalog::ensure_online()?;
    let agent = catalog::agent();
    let html = catalog::get_text(&agent, XDEBUG_PAGE)?;
    let build = pick_xdebug(&html, &mm).ok_or_else(|| {
        tr!("xdebug.org bietet noch kein Xdebug für PHP {mm} (Thread Safe, x64) an.", "xdebug.org does not offer Xdebug for PHP {mm} (Thread Safe, x64) yet.")
    })?;

    let url = format!("https://xdebug.org/files/{}", build.file);
    let response = agent
        .get(&url)
        .call()
        .map_err(|e| catalog::describe(&url, e))?;
    let mut bytes = Vec::new();
    response
        .into_reader()
        .take(64 * 1024 * 1024)
        .read_to_end(&mut bytes)
        .map_err(|e| tr!("Download abgebrochen: {e}", "Download interrupted: {e}"))?;
    if !bytes.starts_with(b"MZ") {
        return Err(tr!("{url} hat keine DLL geliefert.", "{url} did not return a DLL."));
    }

    let ext = php_dir.join("ext");
    let partial = ext.join(".php_xdebug.partial");
    fs::write(&partial, &bytes).map_err(|e| format!("{}: {e}", partial.display()))?;

    // Remove older Xdebug DLLs so only one can be loaded
    while let Some(old) = xdebug_dll(&php_dir) {
        if let Err(e) = fs::remove_file(&old) {
            let _ = fs::remove_file(&partial);
            return Err(tr!(
                "{} lässt sich nicht ersetzen ({e}). Stoppe Apache und versuche es erneut.",
                "{} cannot be replaced ({e}). Stop Apache and try again.",
                old.display()
            ));
        }
    }
    let target = ext.join(format!("php_xdebug-{}.dll", build.version));
    fs::rename(&partial, &target).map_err(|e| format!("{}: {e}", target.display()))?;
    Ok(build.version)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_stable_ts_build() {
        let html = r#"
            <a href="/files/php_xdebug-3.6.0alpha1-8.5-ts-vs17-x86_64.dll">a</a>
            <a href="/files/php_xdebug-3.5.3-8.5-nts-vs17-x86_64.dll">b</a>
            <a href="/files/php_xdebug-3.5.3-8.5-ts-vs17-x86_64.dll">c</a>
            <a href="/files/php_xdebug-3.5.3-8.4-ts-vs17-x86_64.dll">d</a>
        "#;
        let build = pick_xdebug(html, "8.5").unwrap();
        assert_eq!(build.file, "php_xdebug-3.5.3-8.5-ts-vs17-x86_64.dll");
        assert!(pick_xdebug(html, "8.6").is_none());
    }

    #[test]
    fn falls_back_to_prerelease() {
        let html = "files/php_xdebug-3.6.0alpha1-8.6-ts-vs17-x86_64.dll";
        assert_eq!(pick_xdebug(html, "8.6").unwrap().version, "3.6.0alpha1");
    }

    #[test]
    fn validates_ini_values() {
        let mut c = PhpConfig::default();
        assert!(c.validate().is_ok());
        c.memory_limit = "512M\nextension=evil".into();
        assert!(c.validate().is_err());
        c.memory_limit = "-1".into();
        assert!(c.validate().is_ok());
        c.xdebug.modes = vec!["debug".into(), "hack".into()];
        assert!(c.validate().is_err());
    }

    #[test]
    fn renders_ini_and_fills_gaps_of_old_templates() {
        let root = std::env::temp_dir().join(format!("anvil-php-test-{}", std::process::id()));
        let paths = Paths::from_root(root.clone());
        let php_dir = root.join("bin/php/8.5.0");
        fs::create_dir_all(php_dir.join("ext")).unwrap();
        fs::create_dir_all(&paths.templates).unwrap();
        for dll in ["php_curl.dll", "php_gd.dll", "php_xdebug-3.5.3.dll"] {
            fs::write(php_dir.join("ext").join(dll), b"MZ").unwrap();
        }

        let mut settings = Settings::default();
        settings.php.memory_limit = "1G".into();
        settings.php.xdebug.enabled = true;

        let ini = render_ini(&paths, &settings, &php_dir);
        assert!(ini.contains("memory_limit = 1G"));
        assert!(ini.contains("extension=curl\nextension=gd"));
        assert!(
            !ini.contains("extension=intl"),
            "missing DLLs are skipped"
        );
        assert!(ini.contains("xdebug.mode = develop,debug"));
        assert!(
            ini.contains("max_execution_time = 0"),
            "no time limit while step debugging"
        );
        assert!(ini.contains("max_input_time = 120"));

        settings.php.xdebug.modes = vec!["develop".into()];
        let ini = render_ini(&paths, &settings, &php_dir);
        assert!(ini.contains("max_execution_time = 120"));
        settings.php.xdebug.modes = vec!["develop".into(), "debug".into()];
        assert!(!ini.contains("From the PHP tab"));

        // Old custom template without the new placeholders
        fs::write(
            paths.templates.join("php.ini.tpl"),
            "[PHP]\nmemory_limit = 512M\n{{EXTENSIONS}}\n",
        )
        .unwrap();
        let ini = render_ini(&paths, &settings, &php_dir);
        let tail = &ini[ini.find("From the PHP tab").expect("fallback section")..];
        assert!(tail.contains("memory_limit = 1G"));
        assert!(tail.contains("zend_extension = "));

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn configures_only_loaded_extensions() {
        let names = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let cfg = extension_settings(&names(&["ffi", "soap", "mysqli"]), "C:/anvil", 3307);
        assert!(cfg.contains("ffi.enable = true"));
        assert!(cfg.contains("soap.wsdl_cache_dir = \"C:/anvil/tmp\""));
        assert!(cfg.contains("mysqli.default_port = 3307"));
        let cfg = extension_settings(&names(&["curl"]), "C:/anvil", 3306);
        assert!(cfg.starts_with(';'), "only a comment: {cfg}");
    }

    #[test]
    fn reads_xdebug_version() {
        assert_eq!(
            xdebug_version(Path::new("php_xdebug-3.5.3-8.5-ts-vs17-x86_64.dll")).as_deref(),
            Some("3.5.3")
        );
        assert_eq!(xdebug_version(Path::new("php_xdebug.dll")), None);
    }
}

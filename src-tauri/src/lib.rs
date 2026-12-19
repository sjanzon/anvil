// First, so the `tr!` macro is available in all modules
#[macro_use]
mod i18n;
mod apache;
mod database;
mod autostart;
mod catalog;
mod datadirs;
mod files;
mod installer;
mod job;
mod logs;
mod paths;
mod php;
mod projects;
mod rig;
mod runtime;
mod services;
mod settings;
mod shell;
mod tls;
mod tray;

use std::path::PathBuf;
use std::process::Command;
use std::sync::Mutex;

use tauri::{AppHandle, Manager, State};

use crate::catalog::{Catalog, Product, Release};
use crate::rig::{Overview, Rig, Status};
use crate::services::ServiceId;
use crate::settings::{Language, PortKind, Preferences, Theme};

// ---------------------------------------------------------------------------
// Commands: everything the UI can call via `invoke(...)`
// ---------------------------------------------------------------------------

#[tauri::command]
fn overview(rig: State<'_, Rig>) -> Overview {
    rig.overview()
}

#[tauri::command]
fn start_service(rig: State<'_, Rig>, id: ServiceId) {
    rig.start(id);
}

#[tauri::command]
fn stop_service(rig: State<'_, Rig>, id: ServiceId) {
    rig.stop(id);
}

#[tauri::command]
fn restart_service(rig: State<'_, Rig>, id: ServiceId) {
    rig.restart(id);
}

#[tauri::command]
fn start_all(rig: State<'_, Rig>) {
    rig.start_all();
}

#[tauri::command]
fn stop_all(rig: State<'_, Rig>) {
    rig.stop_all();
}

/// `target` is a product key such as "apache", "php" or "postgresql".
#[tauri::command]
fn set_version(rig: State<'_, Rig>, target: String, version: String) -> Result<(), String> {
    rig.update_settings(|s| {
        let slot = match target.as_str() {
            "apache" => &mut s.apache_version,
            "php" => &mut s.php_version,
            "mariadb" => &mut s.mariadb_version,
            "mysql" => &mut s.mysql_version,
            "phpmyadmin" => &mut s.phpmyadmin_version,
            "mailpit" => &mut s.mailpit_version,
            "composer" => &mut s.composer_version,
            "postgresql" => &mut s.postgresql_version,
            "adminer" => &mut s.adminer_version,
            "node" => &mut s.node_version,
            _ => return,
        };
        *slot = Some(version);
    })
}

/// `kind`: main port (default), Mailpit web interface or HTTPS
#[tauri::command]
fn set_port(
    rig: State<'_, Rig>,
    id: ServiceId,
    kind: Option<PortKind>,
    port: u16,
) -> Result<(), String> {
    let kind = kind.unwrap_or(PortKind::Main);
    if port == 0 {
        return Err(tr!("Port 0 ist nicht erlaubt.", "Port 0 is not allowed."));
    }
    let settings = rig.settings();
    // MariaDB and MySQL may share a port (3306 by default); the start reports
    // if the other one is running on it. All other services need their own.
    let shareable = |a: ServiceId, b: ServiceId| {
        a != b && [a, b].iter().all(|x| matches!(x, ServiceId::Mariadb | ServiceId::Mysql))
    };
    let clash = ServiceId::ALL
        .iter()
        .flat_map(|other| settings.ports(*other).into_iter().map(move |(k, p)| (*other, k, p)))
        .find(|(other, k, p)| {
            *p == port && !(*other == id && *k == kind) && !(kind == PortKind::Main && shareable(id, *other))
        });
    if let Some((other, _, _)) = clash {
        return Err(tr!("Port {port} nutzt schon {}.", "Port {port} is already used by {}.", other.label()));
    }
    let mut result = Ok(());
    rig.update_settings(|s| result = s.set_port(id, kind, port))?;
    result
}

#[tauri::command]
fn get_preferences(rig: State<'_, Rig>) -> Preferences {
    let s = rig.settings();
    Preferences {
        theme: s.theme,
        language: s.language,
        offline: s.offline,
        close_to_tray: s.close_to_tray,
        autostart_services: s.autostart_services,
        https: s.https,
        animations: s.animations,
        onboarded: s.onboarded,
        hidden_units: s.hidden_units.clone(),
    }
}

#[tauri::command]
fn set_hidden_units(rig: State<'_, Rig>, units: Vec<String>) -> Result<(), String> {
    rig.update_settings(|s| s.hidden_units = units)
}

#[tauri::command]
fn set_close_to_tray(rig: State<'_, Rig>, enabled: bool) -> Result<(), String> {
    rig.update_settings(|s| s.close_to_tray = enabled)
}

#[tauri::command]
fn set_autostart_services(rig: State<'_, Rig>, enabled: bool) -> Result<(), String> {
    rig.update_settings(|s| s.autostart_services = enabled)
}

#[tauri::command]
fn launch_at_login() -> bool {
    autostart::enabled()
}

#[tauri::command]
fn set_launch_at_login(enabled: bool) -> Result<(), String> {
    autostart::set(enabled)
}

/// Texts for the tray menu (the UI knows the language) and the tooltip
#[tauri::command]
fn set_tray(app: AppHandle, labels: tray::Labels, tooltip: String) -> Result<(), String> {
    tray::update(&app, labels, &tooltip)
}

#[tauri::command]
fn set_offline(rig: State<'_, Rig>, offline: bool) -> Result<(), String> {
    rig.update_settings(|s| s.offline = offline)?;
    catalog::set_offline(offline);
    if !offline {
        // Back online: fetch what was skipped while offline
        php::spawn_ca_download(rig.paths().clone());
    }
    Ok(())
}

#[tauri::command]
fn set_animations(rig: State<'_, Rig>, enabled: bool) -> Result<(), String> {
    rig.update_settings(|s| s.animations = enabled)
}

#[tauri::command]
fn set_onboarded(rig: State<'_, Rig>, done: bool) -> Result<(), String> {
    rig.update_settings(|s| s.onboarded = done)
}

#[tauri::command]
fn set_language(rig: State<'_, Rig>, language: Language) -> Result<(), String> {
    rig.update_settings(|s| s.language = language)?;
    i18n::set(language);
    Ok(())
}

#[tauri::command]
fn set_theme(app: AppHandle, rig: State<'_, Rig>, theme: Theme) -> Result<(), String> {
    rig.update_settings(|s| s.theme = theme)?;
    apply_theme(&app, theme);
    Ok(())
}

#[tauri::command]
fn list_logs(rig: State<'_, Rig>) -> Vec<logs::LogFile> {
    logs::list(&rig.paths().logs)
}

#[tauri::command]
fn read_log(rig: State<'_, Rig>, name: String, lines: usize) -> Result<Vec<String>, String> {
    logs::tail(&rig.paths().logs, &name, lines)
}

#[tauri::command]
fn clear_log(rig: State<'_, Rig>, name: String) -> Result<(), String> {
    logs::clear(&rig.paths().logs, &name)
}

#[tauri::command]
fn open_log(rig: State<'_, Rig>, name: String) -> Result<(), String> {
    logs::open_in_editor(&rig.paths().logs, &name)
}

/// Opens an Anvil folder in Explorer, e.g. "www" or "bin:apache".
#[tauri::command]
fn open_folder(rig: State<'_, Rig>, which: String) -> Result<(), String> {
    let p = rig.paths();
    let dir = match which.as_str() {
        "root" => p.root.clone(),
        "www" => p.www.clone(),
        "logs" => p.logs.clone(),
        "etc" => p.etc.clone(),
        "data" => p.data.clone(),
        "templates" => p.templates.clone(),
        "bin" => p.bin.clone(),
        "install" => p.root.join("install"),
        other => match other.strip_prefix("bin:") {
            Some(key) if Product::ALL.iter().any(|p| p.key() == key) => p.bin.join(key),
            _ => return Err(tr!("Unbekannter Ordner: {which}", "Unknown folder: {which}")),
        },
    };
    Command::new("explorer")
        .arg(dir)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

// ---------------------------------------------------------------------------
// Projects and terminal
// ---------------------------------------------------------------------------

#[tauri::command]
fn list_projects(rig: State<'_, Rig>) -> Vec<projects::Project> {
    projects::list(rig.paths())
}

#[tauri::command]
fn create_project(rig: State<'_, Rig>, name: String) -> Result<(), String> {
    projects::create(rig.paths(), &name)
}

#[tauri::command]
fn open_project(rig: State<'_, Rig>, name: String) -> Result<(), String> {
    let dir = projects::dir(rig.paths(), &name)?;
    Command::new("explorer")
        .arg(dir)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Terminal in a project folder, or in www/ without a project
#[tauri::command]
fn open_terminal(rig: State<'_, Rig>, project: Option<String>) -> Result<(), String> {
    let dir = match project {
        Some(name) => projects::dir(rig.paths(), &name)?,
        None => rig.paths().www.clone(),
    };
    shell::open_terminal(rig.paths(), &rig.settings(), &dir)
}

// ---------------------------------------------------------------------------
// Files in projects
// ---------------------------------------------------------------------------

#[tauri::command]
async fn list_files(rig: State<'_, Rig>, project: String, path: String) -> Result<Vec<files::Entry>, String> {
    let paths = rig.paths().clone();
    tauri::async_runtime::spawn_blocking(move || files::list(&paths, &project, &path))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn read_file(rig: State<'_, Rig>, project: String, path: String) -> Result<files::FileContent, String> {
    let paths = rig.paths().clone();
    tauri::async_runtime::spawn_blocking(move || files::read(&paths, &project, &path))
        .await
        .map_err(|e| e.to_string())?
}

/// Returns the new modification time; fails with `CONFLICT` if the file
/// changed since `expected`.
#[tauri::command]
fn write_file(
    rig: State<'_, Rig>,
    project: String,
    path: String,
    text: String,
    format: files::Format,
    expected: Option<u64>,
) -> Result<u64, String> {
    files::write(rig.paths(), &project, &path, &text, &format, expected)
}

#[tauri::command]
fn create_file(rig: State<'_, Rig>, project: String, path: String, dir: bool) -> Result<(), String> {
    files::create(rig.paths(), &project, &path, dir)
}

#[tauri::command]
fn rename_file(rig: State<'_, Rig>, project: String, from: String, to: String) -> Result<(), String> {
    files::rename(rig.paths(), &project, &from, &to)
}

/// Into the recycle bin
#[tauri::command]
async fn delete_file(rig: State<'_, Rig>, project: String, path: String) -> Result<(), String> {
    let paths = rig.paths().clone();
    tauri::async_runtime::spawn_blocking(move || files::delete(&paths, &project, &path))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn watch_project(app: AppHandle, rig: State<'_, Rig>, watch: State<'_, files::Watch>, project: Option<String>) -> Result<(), String> {
    match project {
        Some(name) => watch.start(app, rig.paths(), &name),
        None => {
            watch.stop();
            Ok(())
        }
    }
}

#[tauri::command]
fn has_vscode() -> bool {
    files::vscode().is_some()
}

#[tauri::command]
fn open_in_vscode(rig: State<'_, Rig>, project: String, file: Option<String>) -> Result<(), String> {
    files::open_in_vscode(rig.paths(), &project, file.as_deref())
}

#[tauri::command]
fn set_unsaved(unsaved: State<'_, files::Unsaved>, value: bool) {
    unsaved.0.store(value, std::sync::atomic::Ordering::Relaxed);
}

/// After the editor asked about unsaved changes
#[tauri::command]
fn quit_app(app: AppHandle) {
    app.exit(0);
}

// ---------------------------------------------------------------------------
// HTTPS
// ---------------------------------------------------------------------------

/// Takes effect on the next Apache (re)start.
#[tauri::command]
fn set_https(rig: State<'_, Rig>, enabled: bool) -> Result<(), String> {
    rig.update_settings(|s| s.https = enabled)
}

#[tauri::command]
async fn tls_status(rig: State<'_, Rig>) -> Result<tls::TlsStatus, String> {
    let paths = rig.paths().clone();
    tauri::async_runtime::spawn_blocking(move || tls::status(&paths))
        .await
        .map_err(|e| e.to_string())
}

/// Windows asks for confirmation; the call returns once it was answered.
#[tauri::command]
async fn trust_ca(rig: State<'_, Rig>) -> Result<(), String> {
    let paths = rig.paths().clone();
    tauri::async_runtime::spawn_blocking(move || tls::trust(&paths))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn untrust_ca(rig: State<'_, Rig>) -> Result<(), String> {
    let paths = rig.paths().clone();
    tauri::async_runtime::spawn_blocking(move || tls::untrust(&paths))
        .await
        .map_err(|e| e.to_string())?
}

// ---------------------------------------------------------------------------
// PHP
// ---------------------------------------------------------------------------

#[tauri::command]
fn php_overview(rig: State<'_, Rig>) -> php::PhpOverview {
    let running = rig.status(ServiceId::Apache) == Status::Running;
    php::overview(rig.paths(), &rig.settings(), running)
}

/// Saves the PHP settings. They take effect on the next Apache (re)start.
#[tauri::command]
fn set_php_config(rig: State<'_, Rig>, config: php::PhpConfig) -> Result<(), String> {
    config.validate()?;
    rig.update_settings(|s| s.php = config)
}

#[tauri::command]
fn open_php_ini(rig: State<'_, Rig>) -> Result<(), String> {
    php::open_ini(rig.paths(), &rig.settings())
}

/// Downloads Xdebug matching the selected PHP version and enables it.
#[tauri::command]
async fn install_xdebug(rig: State<'_, Rig>) -> Result<String, String> {
    let paths = rig.paths().clone();
    let settings = rig.settings();
    let version =
        tauri::async_runtime::spawn_blocking(move || php::install_xdebug(&paths, &settings))
            .await
            .map_err(|e| e.to_string())??;
    rig.update_settings(|s| s.php.xdebug.enabled = true)?;
    Ok(version)
}

// ---------------------------------------------------------------------------
// Apache
// ---------------------------------------------------------------------------

#[tauri::command]
fn apache_overview(rig: State<'_, Rig>) -> apache::ApacheOverview {
    let running = rig.status(ServiceId::Apache) == Status::Running;
    apache::overview(rig.paths(), &rig.settings(), running)
}

/// Saves the Apache settings. They take effect on the next Apache (re)start.
#[tauri::command]
fn set_apache_config(rig: State<'_, Rig>, config: apache::ApacheConfig) -> Result<(), String> {
    config.validate()?;
    rig.update_settings(|s| s.apache = config)
}

#[tauri::command]
fn open_apache_conf(rig: State<'_, Rig>) -> Result<(), String> {
    apache::open_conf(rig.paths())
}

// ---------------------------------------------------------------------------
// Databases
// ---------------------------------------------------------------------------

#[tauri::command]
fn database_overview(rig: State<'_, Rig>) -> database::DatabaseOverview {
    let running: Vec<ServiceId> = [ServiceId::Mariadb, ServiceId::Mysql, ServiceId::Postgresql]
        .into_iter()
        .filter(|id| rig.status(*id) == Status::Running)
        .collect();
    database::overview(rig.paths(), &rig.settings(), &running)
}

/// Saves the database settings. They take effect on the next (re)start of the database.
#[tauri::command]
fn set_database_config(rig: State<'_, Rig>, config: database::DatabaseConfig) -> Result<(), String> {
    config.validate()?;
    rig.update_settings(|s| s.database = config)
}

#[tauri::command]
fn open_database_conf(rig: State<'_, Rig>, id: ServiceId) -> Result<(), String> {
    database::open_conf(rig.paths(), id)
}

// ---------------------------------------------------------------------------
// Packages
// ---------------------------------------------------------------------------

/// The online catalog, cached in memory and in `etc/catalog.json`.
#[derive(Default)]
struct CatalogCache(Mutex<Option<Catalog>>);

/// Without `refresh`: memory, then disk, and only online if the list was never loaded.
/// With `refresh`: online if the internet is reachable; failed sources keep their
/// entries from the previous list. Offline (mode or no connection) the saved list is
/// returned with `offline` set.
/// `async` so that several seconds of network access don't block the window
#[tauri::command]
async fn catalog(
    rig: State<'_, Rig>,
    cache: State<'_, CatalogCache>,
    refresh: bool,
) -> Result<Catalog, String> {
    let file = rig.paths().etc.join("catalog.json");
    let previous = {
        let mut guard = cache.0.lock().unwrap();
        if guard.is_none() {
            *guard = catalog::load_cached(&file);
        }
        guard.clone()
    };
    let saved = |error: String| {
        let mut old = previous.clone().unwrap_or_default();
        old.offline = true;
        old.errors = vec![error];
        old
    };
    if catalog::is_offline() {
        return Ok(saved(catalog::offline_error()));
    }
    if !refresh {
        if let Some(hit) = previous.clone() {
            return Ok(hit);
        }
    }
    // Quick connectivity check first, so offline doesn't mean waiting for every source
    let online = tauri::async_runtime::spawn_blocking(catalog::reachable)
        .await
        .map_err(|e| e.to_string())?;
    if !online {
        return Ok(saved(tr!(
            "Keine Internetverbindung. Angezeigt wird die zuletzt gespeicherte Liste.",
            "No internet connection. Showing the last saved list."
        )));
    }
    let mut fresh: Catalog = tauri::async_runtime::spawn_blocking(catalog::fetch_all)
        .await
        .map_err(|e| e.to_string())?;
    if !fresh.any_success() {
        // Offline: keep showing the old list, together with the errors
        if let Some(mut old) = previous {
            old.errors = fresh.errors;
            old.offline = true;
            return Ok(old);
        }
        return Ok(fresh);
    }
    if let Some(old) = &previous {
        fresh.merge_failed_from(old);
    }
    if let Err(e) = catalog::save_cached(&file, &fresh) {
        eprintln!("catalog cache: {e}");
    }
    *cache.0.lock().unwrap() = Some(fresh.clone());
    Ok(fresh)
}

#[tauri::command]
fn packages(rig: State<'_, Rig>) -> Vec<installer::Installed> {
    installer::installed(rig.paths())
}

#[tauri::command]
fn install_release(app: AppHandle, rig: State<'_, Rig>, release: Release) {
    installer::download_and_install(app, rig.paths().clone(), release);
}

#[tauri::command]
fn install_file(app: AppHandle, rig: State<'_, Rig>, path: PathBuf) {
    installer::install_file(app, rig.paths().clone(), path);
}

#[tauri::command]
async fn list_data_dirs(rig: State<'_, Rig>) -> Result<Vec<datadirs::DataDir>, String> {
    let paths = rig.paths().clone();
    tauri::async_runtime::spawn_blocking(move || datadirs::list(&paths))
        .await
        .map_err(|e| e.to_string())
}

/// Moves a data directory to the recycle bin. If the database is running
/// on exactly this folder, it is stopped first.
#[tauri::command]
async fn delete_data_dir(rig: State<'_, Rig>, name: String) -> Result<(), String> {
    let rig = rig.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let info = rig.overview();
        for s in info.services.iter().filter(|s| {
            s.id.is_database() && !matches!(s.status, Status::Stopped | Status::Error)
        }) {
            let uses = s
                .version
                .as_deref()
                .is_some_and(|v| name == services::data_dir_name(s.id, v));
            if uses {
                rig.stop_and_wait(s.id);
            }
        }
        datadirs::delete(rig.paths(), &name)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Which service runs this package version right now? PHP runs inside Apache.
fn service_using(rig: &Rig, product: Product, version: &str) -> Option<ServiceId> {
    let overview = rig.overview();
    overview
        .services
        .iter()
        .filter(|s| matches!(s.status, Status::Running | Status::Starting))
        .find(|s| {
            let uses = if product == Product::Php {
                s.php.as_ref().and_then(|p| p.version.as_deref()) == Some(version)
            } else {
                s.id.key() == product.key() && s.version.as_deref() == Some(version)
            };
            uses
        })
        .map(|s| s.id)
}

/// A running version is stopped first. If another version is installed,
/// the service starts again with it right away.
#[tauri::command]
async fn remove_package(rig: State<'_, Rig>, product: Product, version: String) -> Result<(), String> {
    let rig = rig.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let service = service_using(&rig, product, &version);
        if let Some(id) = service {
            rig.stop_and_wait(id);
        }
        let result = installer::remove(rig.paths(), product, &version);
        if let Some(id) = service {
            if rig.info(id).installed {
                rig.start(id);
            }
        }
        result
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn runtime_status(rig: State<'_, Rig>) -> runtime::RuntimeStatus {
    runtime::status(rig.paths())
}

#[tauri::command]
fn install_runtime(app: AppHandle, rig: State<'_, Rig>) {
    runtime::install(app, rig.paths().clone());
}

// ---------------------------------------------------------------------------
// Window
// ---------------------------------------------------------------------------

/// Applies the color scheme to the title bar and window background,
/// so nothing flashes in the wrong color on startup or when switching.
fn apply_theme(app: &AppHandle, theme: Theme) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let _ = window.set_theme(match theme {
        Theme::System => None,
        Theme::Light => Some(tauri::Theme::Light),
        Theme::Dark => Some(tauri::Theme::Dark),
    });
    // Must match `--chassis` in src/app.css.
    let background = match window.theme() {
        Ok(tauri::Theme::Light) => tauri::window::Color(0xe8, 0xeb, 0xf1, 0xff),
        _ => tauri::window::Color(0x14, 0x19, 0x25, 0xff),
    };
    let _ = window.set_background_color(Some(background));
}

/// Fits the window to small screens: at most 90 % of the area.
/// `show`: false when started minimized (autostart with Windows).
fn fit_window(app: &tauri::App, show: bool) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    if let Ok(Some(monitor)) = window
        .current_monitor()
        .or_else(|_| window.primary_monitor())
    {
        let scale = monitor.scale_factor();
        let screen = monitor.work_area().size.to_logical::<f64>(scale);
        if let Ok(size) = window.inner_size() {
            let size = size.to_logical::<f64>(scale);
            let width = size.width.min(screen.width * 0.9);
            let height = size.height.min(screen.height * 0.9);
            let _ = window.set_size(tauri::LogicalSize::new(width, height));
        }
    }
    let _ = window.center();
    if show {
        let _ = window.show();
    }
}

// ---------------------------------------------------------------------------
// App startup
// ---------------------------------------------------------------------------

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let paths = paths::Paths::resolve();
            paths.ensure()?;
            services::ensure_defaults(&paths)?;
            logs::spawn_tailer(app.handle().clone(), paths.logs.clone());
            installer::spawn_watcher(app.handle().clone(), paths.clone());
            let rig = Rig::new(app.handle().clone(), paths);
            // Before anything creates a message
            i18n::set(rig.settings().language);
            // Before anything goes online
            catalog::set_offline(rig.settings().offline);
            php::spawn_ca_download(rig.paths().clone());
            apply_theme(app.handle(), rig.settings().theme);
            app.manage(rig.clone());
            app.manage(CatalogCache::default());
            app.manage(files::Watch::default());
            app.manage(files::Unsaved::default());
            tray::create(app.handle())?;
            let minimized = std::env::args().any(|a| a == autostart::MINIMIZED_ARG);
            fit_window(app, !minimized);
            if rig.settings().autostart_services {
                rig.start_all();
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            // Closing only hides the window; the tray menu quits Anvil.
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let keep = window
                    .app_handle()
                    .try_state::<Rig>()
                    .is_some_and(|rig| rig.settings().close_to_tray);
                if keep {
                    api.prevent_close();
                    let _ = window.hide();
                } else if files::hold_quit(window.app_handle()) {
                    api.prevent_close();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            overview,
            start_service,
            stop_service,
            restart_service,
            start_all,
            stop_all,
            set_version,
            set_port,
            get_preferences,
            set_language,
            set_theme,
            set_animations,
            set_onboarded,
            set_hidden_units,
            set_offline,
            set_close_to_tray,
            set_autostart_services,
            launch_at_login,
            set_launch_at_login,
            set_tray,
            list_projects,
            create_project,
            open_project,
            open_terminal,
            list_files,
            read_file,
            write_file,
            create_file,
            rename_file,
            delete_file,
            watch_project,
            has_vscode,
            open_in_vscode,
            set_unsaved,
            quit_app,
            set_https,
            tls_status,
            trust_ca,
            untrust_ca,
            list_logs,
            read_log,
            clear_log,
            open_log,
            open_folder,
            php_overview,
            set_php_config,
            open_php_ini,
            install_xdebug,
            apache_overview,
            set_apache_config,
            open_apache_conf,
            database_overview,
            set_database_config,
            open_database_conf,
            catalog,
            packages,
            install_release,
            install_file,
            remove_package,
            list_data_dirs,
            delete_data_dir,
            runtime_status,
            install_runtime,
        ])
        .build(tauri::generate_context!())
        .expect("Anvil could not be started");

    app.run(|handle, event| {
        // Shut down databases cleanly before the window disappears.
        // Anything left over after that is cleaned up by the job object.
        if let tauri::RunEvent::Exit = event {
            if let Some(rig) = handle.try_state::<Rig>() {
                rig.shutdown_all();
            }
        }
    });
}

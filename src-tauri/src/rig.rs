//! The service manager: starts and stops services, tracks their state
//! and reports every change to the UI as the `service-changed` event.
//!
//! State sequence: stopped -> starting -> running -> stopping -> stopped
//!                                  \-> error (with message)

use std::collections::HashMap;
use std::fs::OpenOptions;
use std::io::Write;
use std::net::{SocketAddr, TcpStream};
use std::os::windows::process::CommandExt;
use std::process::{Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::job::Job;
use crate::paths::{Paths, slash};
use crate::services::{self, CREATE_NO_WINDOW, ServiceId, Step};
use crate::settings::{PortKind, Settings};

#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    #[default]
    Stopped,
    Starting,
    Running,
    Stopping,
    Error,
}

#[derive(Default)]
struct Slot {
    status: Status,
    message: Option<String>,
    job: Option<Arc<Job>>,
    pid: Option<u32>,
    started_at: Option<u64>,
    conflict: Option<PortConflict>,
}

/// The last start failed because a port was taken
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PortConflict {
    pub kind: PortKind,
    pub port: u16,
    /// A free port the UI offers instead
    pub suggestion: Option<u16>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PhpInfo {
    pub versions: Vec<String>,
    pub version: Option<String>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ServiceInfo {
    pub id: ServiceId,
    pub name: &'static str,
    pub installed: bool,
    pub versions: Vec<String>,
    pub version: Option<String>,
    pub port: u16,
    /// Mailpit: web interface
    pub ui_port: Option<u16>,
    /// Apache: only when HTTPS is turned on
    pub https_port: Option<u16>,
    pub status: Status,
    pub message: Option<String>,
    pub conflict: Option<PortConflict>,
    pub pid: Option<u32>,
    pub started_at: Option<u64>,
    pub php: Option<PhpInfo>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub root: String,
    /// All services, in display order
    pub services: Vec<ServiceInfo>,
    /// phpMyAdmin version, if installed
    pub phpmyadmin: Option<String>,
    pub phpmyadmin_versions: Vec<String>,
    /// httpd.conf includes the selected phpMyAdmin version
    pub phpmyadmin_linked: bool,
    pub https: bool,
    /// Selected Composer version, if installed
    pub composer: Option<String>,
    /// Adminer version, if installed
    pub adminer: Option<String>,
    pub adminer_versions: Vec<String>,
    /// httpd.conf mounts Adminer at /adminer
    pub adminer_linked: bool,
    /// Selected Node.js version, if installed
    pub node: Option<String>,
}

#[derive(Clone)]
pub struct Rig {
    inner: Arc<Inner>,
}

struct Inner {
    app: AppHandle,
    paths: Paths,
    settings: Mutex<Settings>,
    slots: Mutex<HashMap<ServiceId, Slot>>,
}

impl Rig {
    pub fn new(app: AppHandle, paths: Paths) -> Self {
        let settings = Settings::load(&paths);
        Self {
            inner: Arc::new(Inner {
                app,
                paths,
                settings: Mutex::new(settings),
                slots: Mutex::new(HashMap::new()),
            }),
        }
    }

    pub fn paths(&self) -> &Paths {
        &self.inner.paths
    }

    pub fn settings(&self) -> Settings {
        self.inner.settings.lock().unwrap().clone()
    }

    pub fn update_settings(&self, change: impl FnOnce(&mut Settings)) -> Result<(), String> {
        let mut settings = self.inner.settings.lock().unwrap();
        change(&mut settings);
        settings.save(&self.inner.paths)?;
        // Adminer's login list follows versions, ports and the database right away
        if let Err(e) = services::write_adminer(&self.inner.paths, &settings) {
            eprintln!("adminer: {e}");
        }
        Ok(())
    }

    fn slots(&self) -> MutexGuard<'_, HashMap<ServiceId, Slot>> {
        self.inner.slots.lock().unwrap()
    }

    pub fn status(&self, id: ServiceId) -> Status {
        self.slots().get(&id).map(|s| s.status).unwrap_or_default()
    }

    // -----------------------------------------------------------------------
    // Queries
    // -----------------------------------------------------------------------

    pub fn info(&self, id: ServiceId) -> ServiceInfo {
        let s = self.settings();
        let bin = &self.inner.paths.bin;
        let versions = services::list_versions(&bin.join(id.key()));
        let version = services::pick_version(&versions, s.version(id));
        let php = (id == ServiceId::Apache).then(|| {
            let versions = services::list_versions(&bin.join("php"));
            PhpInfo {
                version: services::pick_version(&versions, s.php_version.as_deref()),
                versions,
            }
        });

        let slots = self.slots();
        let slot = slots.get(&id);
        ServiceInfo {
            id,
            name: id.label(),
            installed: version.is_some(),
            versions,
            version,
            port: s.port(id),
            ui_port: s.port_of(id, PortKind::Ui),
            https_port: s.port_of(id, PortKind::Https),
            status: slot.map(|s| s.status).unwrap_or_default(),
            message: slot.and_then(|s| s.message.clone()),
            conflict: slot.and_then(|s| s.conflict.clone()),
            pid: slot.and_then(|s| s.pid),
            started_at: slot.and_then(|s| s.started_at),
            php,
        }
    }

    pub fn overview(&self) -> Overview {
        let settings = self.settings();
        let pma_versions = services::list_versions(&self.inner.paths.bin.join("phpmyadmin"));
        let adminer_versions = services::list_versions(&self.inner.paths.bin.join("adminer"));
        Overview {
            root: slash(&self.inner.paths.root),
            services: settings
                .services()
                .iter()
                .map(|id| self.info(*id))
                .collect(),
            phpmyadmin: services::pick_version(
                &pma_versions,
                settings.phpmyadmin_version.as_deref(),
            ),
            phpmyadmin_versions: pma_versions,
            phpmyadmin_linked: services::phpmyadmin_in_apache_conf(&self.inner.paths, &settings),
            https: settings.https,
            composer: crate::shell::composer_phar(&self.inner.paths, &settings).map(|(v, _)| v),
            adminer: services::adminer_file(&self.inner.paths, &settings).map(|(v, _)| v),
            adminer_versions,
            adminer_linked: services::adminer_in_apache_conf(&self.inner.paths),
            node: crate::shell::node_dir(&self.inner.paths, &settings).map(|(v, _)| v),
        }
    }

    /// Changes a slot and then notifies the UI.
    /// Important: the event is only sent after the lock has been released.
    fn update(&self, id: ServiceId, change: impl FnOnce(&mut Slot)) {
        {
            let mut slots = self.slots();
            change(slots.entry(id).or_default());
        }
        let _ = self.inner.app.emit("service-changed", self.info(id));
    }

    fn fail(&self, id: ServiceId, message: String) {
        self.update(id, |slot| {
            slot.job = None;
            slot.pid = None;
            slot.started_at = None;
            if slot.status == Status::Stopping {
                // Clicking "Stop" during startup should not show an error.
                slot.status = Status::Stopped;
                slot.message = None;
            } else {
                slot.status = Status::Error;
                slot.message = Some(message);
            }
        });
    }

    // -----------------------------------------------------------------------
    // Starting
    // -----------------------------------------------------------------------

    pub fn start(&self, id: ServiceId) {
        if !self.claim_start(id) {
            return;
        }
        let rig = self.clone();
        thread::spawn(move || rig.run(id));
    }

    /// Atomically sets `starting` if the service is not currently running.
    fn claim_start(&self, id: ServiceId) -> bool {
        {
            let mut slots = self.slots();
            let slot = slots.entry(id).or_default();
            if matches!(
                slot.status,
                Status::Starting | Status::Running | Status::Stopping
            ) {
                return false;
            }
            slot.status = Status::Starting;
            slot.message = None;
            slot.conflict = None;
        }
        let _ = self.inner.app.emit("service-changed", self.info(id));
        true
    }

    fn run(&self, id: ServiceId) {
        if let Err(message) = self.run_blocking(id) {
            self.fail(id, message);
        }
    }

    /// Runs in its own thread for as long as the service runs.
    fn run_blocking(&self, id: ServiceId) -> Result<(), String> {
        let settings = self.settings();
        let plan = services::prepare(id, &self.inner.paths, &settings)?;

        let runtime = crate::runtime::status(&self.inner.paths);
        if !runtime.ok {
            return Err(tr!(
                "Die Visual C++ Runtime fehlt oder ist zu alt (gefunden: {}, benötigt: {}). \
                 Unter „Pakete“ installiert Anvil sie mit einem Klick.",
                "The Visual C++ Runtime is missing or too old (found: {}, required: {}). \
                 Anvil can install it with one click under “Packages”.",
                runtime.installed.clone().unwrap_or_else(|| tr!("keine", "none")),
                runtime.required.as_deref().unwrap_or("?")
            ));
        }

        for (kind, port) in &plan.ports {
            // Another Anvil service on the same port, typically MariaDB and MySQL on 3306
            let sibling = ServiceId::ALL.into_iter().find(|other| {
                *other != id
                    && !matches!(self.status(*other), Status::Stopped | Status::Error)
                    && settings.ports(*other).iter().any(|(_, p)| p == port)
            });
            let message = match (sibling, services::port_blocker(*port)) {
                (Some(other), _) => tr!(
                    "Port {port} nutzt gerade {}. Stoppe {} zuerst oder gib {} einen anderen Port.",
                    "Port {port} is currently used by {}. Stop {} first or give {} a different port.",
                    other.label(),
                    other.label(),
                    plan.label
                ),
                (None, Some(owner)) => tr!(
                    "Port {port} ist bereits belegt ({owner}). Beende das Programm oder wähle einen anderen Port.",
                    "Port {port} is already in use ({owner}). Quit that program or choose a different port."
                ),
                (None, None) => continue,
            };
            let taken: Vec<u16> = ServiceId::ALL
                .iter()
                .flat_map(|id| settings.ports(*id))
                .map(|(_, p)| p)
                .collect();
            let suggestion = services::suggest_port(*port, &taken);
            self.slots().entry(id).or_default().conflict = Some(PortConflict {
                kind: *kind,
                port: *port,
                suggestion,
            });
            return Err(message);
        }

        if let Some(check) = &plan.check {
            let out = command(check, &plan.env)
                .output()
                .map_err(|e| e.to_string())?;
            if !out.status.success() {
                let text = format!(
                    "{}{}",
                    String::from_utf8_lossy(&out.stderr),
                    String::from_utf8_lossy(&out.stdout)
                );
                let first = text
                    .lines()
                    .map(str::trim)
                    .find(|l| !l.is_empty())
                    .map(str::to_string)
                    .unwrap_or_else(|| tr!("unbekannter Fehler", "unknown error"));
                return Err(tr!("Konfiguration fehlerhaft: {first}", "Invalid configuration: {first}"));
            }
        }

        if let Some(init) = &plan.init {
            note(
                &plan.console_log,
                &tr!(
                    "Anvil: Datenverzeichnis wird angelegt ({})",
                    "Anvil: creating the data directory ({})",
                    init.program.display()
                ),
            );
            let status = logged(init, &plan.env, &plan.console_log)?
                .status()
                .map_err(|e| e.to_string())?;
            if !status.success() {
                return Err(tr!(
                    "Datenverzeichnis konnte nicht angelegt werden ({}). Details im Konsolen-Log.",
                    "The data directory could not be created ({}). See the console log for details.",
                    code(&status)
                ));
            }
        }

        let job = Arc::new(Job::new().map_err(|e| format!("Job Object: {e}"))?);
        let mut child = logged(&plan.main, &plan.env, &plan.console_log)?
            .spawn()
            .map_err(|e| tr!("{} konnte nicht gestartet werden: {e}", "{} could not be started: {e}", plan.label))?;
        let _ = job.assign(&child);

        self.update(id, |slot| {
            slot.job = Some(job.clone());
            slot.pid = Some(child.id());
        });

        // A service only counts as "running" once its port accepts connections.
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            if let Ok(Some(status)) = child.try_wait() {
                return Err(tr!(
                    "{} wurde direkt nach dem Start beendet ({}). Details im Log.",
                    "{} exited right after starting ({}). See the log for details.",
                    plan.label,
                    code(&status)
                ));
            }
            if self.status(id) == Status::Stopping {
                job.terminate();
            } else if port_open(plan.port) {
                break;
            } else if Instant::now() > deadline {
                job.terminate();
                let _ = child.wait();
                return Err(tr!(
                    "{} antwortet nicht auf Port {}.",
                    "{} is not responding on port {}.",
                    plan.label, plan.port
                ));
            }
            thread::sleep(Duration::from_millis(200));
        }

        self.update(id, |slot| {
            if slot.status == Status::Starting {
                slot.status = Status::Running;
                slot.started_at = Some(now());
            }
        });

        let exit = child.wait();
        self.update(id, |slot| {
            let expected = slot.status == Status::Stopping;
            slot.job = None;
            slot.pid = None;
            slot.started_at = None;
            if expected {
                slot.status = Status::Stopped;
                slot.message = None;
            } else {
                slot.status = Status::Error;
                slot.message = Some(tr!(
                    "Unerwartet beendet ({}). Details im Log.",
                    "Exited unexpectedly ({}). See the log for details.",
                    exit.as_ref().map(code).unwrap_or_else(|e| e.to_string())
                ));
            }
        });
        Ok(())
    }

    // -----------------------------------------------------------------------
    // Stopping
    // -----------------------------------------------------------------------

    pub fn stop(&self, id: ServiceId) {
        let rig = self.clone();
        thread::spawn(move || rig.stop_blocking(id));
    }

    pub fn restart(&self, id: ServiceId) {
        let rig = self.clone();
        thread::spawn(move || {
            rig.stop_blocking(id);
            if rig.claim_start(id) {
                rig.run(id);
            }
        });
    }

    /// Stops the service and waits until it has really stopped.
    pub fn stop_and_wait(&self, id: ServiceId) {
        self.stop_blocking(id);
    }

    /// Only returns once the service has really stopped.
    fn stop_blocking(&self, id: ServiceId) {
        let job = {
            let mut slots = self.slots();
            let slot = slots.entry(id).or_default();
            match slot.status {
                Status::Running | Status::Starting => slot.status = Status::Stopping,
                Status::Stopping => {}
                Status::Stopped | Status::Error => {
                    slot.status = Status::Stopped;
                    slot.message = None;
                    slot.conflict = None;
                    drop(slots);
                    let _ = self.inner.app.emit("service-changed", self.info(id));
                    return;
                }
            }
            slot.job.clone()
        };
        let _ = self.inner.app.emit("service-changed", self.info(id));

        // Gracefully first (e.g. `mariadb-admin shutdown`), then forcefully.
        let settings = self.settings();
        if let Some(step) = services::shutdown_step(id, &self.inner.paths, &settings) {
            let log = services::console_log(&self.inner.paths, id);
            if let Ok(mut cmd) = logged(&step, &[], &log) {
                run_with_timeout(&mut cmd, Duration::from_secs(8));
            }
            if self.wait_for_stop(id, Duration::from_secs(10)) {
                return;
            }
        }
        if let Some(job) = job {
            job.terminate();
        }
        self.wait_for_stop(id, Duration::from_secs(5));
    }

    fn wait_for_stop(&self, id: ServiceId, timeout: Duration) -> bool {
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            if matches!(self.status(id), Status::Stopped | Status::Error) {
                return true;
            }
            thread::sleep(Duration::from_millis(150));
        }
        false
    }

    /// Starts all installed services. Services sharing a port (MariaDB and MySQL
    /// on 3306) can't run together: only the first is started, or none if
    /// another one is already running on the port.
    pub fn start_all(&self) {
        let services = self.overview().services;
        let mut claimed: Vec<u16> = services
            .iter()
            .filter(|s| !matches!(s.status, Status::Stopped | Status::Error))
            .map(|s| s.port)
            .collect();
        for service in services.iter().filter(|s| s.installed) {
            if matches!(service.status, Status::Stopped | Status::Error) {
                if claimed.contains(&service.port) {
                    continue;
                }
                claimed.push(service.port);
            }
            self.start(service.id);
        }
    }

    pub fn stop_all(&self) {
        for id in ServiceId::ALL {
            if !matches!(self.status(id), Status::Stopped) {
                self.stop(id);
            }
        }
    }

    /// Called when the app exits: stops all services in parallel.
    pub fn shutdown_all(&self) {
        let handles: Vec<_> = ServiceId::ALL
            .iter()
            .filter(|id| matches!(self.status(**id), Status::Running | Status::Starting))
            .map(|id| {
                let rig = self.clone();
                let id = *id;
                thread::spawn(move || rig.stop_blocking(id))
            })
            .collect();
        for handle in handles {
            let _ = handle.join();
        }
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn command(step: &Step, env: &[(String, String)]) -> Command {
    let mut cmd = Command::new(&step.program);
    cmd.args(&step.args)
        .current_dir(&step.cwd)
        .envs(env.iter().map(|(k, v)| (k, v)))
        .stdin(Stdio::null())
        // No black console windows for httpd.exe & co.
        .creation_flags(CREATE_NO_WINDOW);
    cmd
}

/// Like `command`, but stdout and stderr are appended to a log file.
fn logged(step: &Step, env: &[(String, String)], log: &std::path::Path) -> Result<Command, String> {
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log)
        .map_err(|e| format!("{}: {e}", log.display()))?;
    let copy = file.try_clone().map_err(|e| e.to_string())?;
    let mut cmd = command(step, env);
    cmd.stdout(file).stderr(copy);
    Ok(cmd)
}

fn note(log: &std::path::Path, text: &str) {
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(log) {
        let _ = writeln!(file, "{text}");
    }
}

fn run_with_timeout(cmd: &mut Command, timeout: Duration) {
    let Ok(mut child) = cmd.spawn() else { return };
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if let Ok(Some(_)) = child.try_wait() {
            return;
        }
        thread::sleep(Duration::from_millis(100));
    }
    let _ = child.kill();
}

fn port_open(port: u16) -> bool {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    TcpStream::connect_timeout(&addr, Duration::from_millis(300)).is_ok()
}

fn code(status: &ExitStatus) -> String {
    match status.code() {
        Some(c) => format!("Code {c}"),
        None => tr!("ohne Code", "no exit code"),
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

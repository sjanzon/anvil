//! Settings, stored as `anvil.json` in the root folder.

use serde::{Deserialize, Serialize};

use crate::apache::ApacheConfig;
use crate::database::DatabaseConfig;
use crate::paths::Paths;
use crate::php::PhpConfig;
use crate::services::ServiceId;

/// UI color scheme. `System` follows the Windows setting.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

/// UI language. `System` follows the Windows language.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    System,
    De,
    En,
}

/// The ports of a service: the main port plus the Mailpit web interface
/// and the HTTPS port of Apache
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PortKind {
    Main,
    Ui,
    Https,
}

/// What the UI needs on startup to render
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Preferences {
    pub theme: Theme,
    pub language: Language,
    pub offline: bool,
    pub close_to_tray: bool,
    pub autostart_services: bool,
    pub https: bool,
    pub animations: bool,
    pub onboarded: bool,
    pub hidden_units: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub http_port: u16,
    /// MariaDB and MySQL both default to 3306, the port clients expect.
    /// Then only one of them can run at a time; the start reports the clash.
    pub mariadb_port: u16,
    pub mysql_port: u16,
    pub apache_version: Option<String>,
    pub php_version: Option<String>,
    pub mariadb_version: Option<String>,
    pub mysql_version: Option<String>,
    pub phpmyadmin_version: Option<String>,
    pub mailpit_version: Option<String>,
    pub composer_version: Option<String>,
    pub postgresql_version: Option<String>,
    pub adminer_version: Option<String>,
    pub node_version: Option<String>,
    /// PostgreSQL runs next to MariaDB/MySQL, so it has a port of its own
    pub pg_port: u16,
    /// Mailpit: SMTP port (php.ini points here) and web interface
    pub smtp_port: u16,
    pub mail_ui_port: u16,
    /// Serve the sites additionally via HTTPS with a local certificate authority
    pub https: bool,
    pub https_port: u16,
    /// Closing the window keeps Anvil running in the notification area
    pub close_to_tray: bool,
    /// Start all installed services when Anvil starts
    pub autostart_services: bool,
    /// Key for phpMyAdmin's cookies, generated once
    pub pma_secret: String,
    pub theme: Theme,
    pub language: Language,
    /// Sparks, glow and transitions in the UI; off = a calm, static interface
    pub animations: bool,
    /// Offline mode: no internet access at all (no downloads, no catalog refresh).
    /// Otherwise the catalog is refreshed on startup if the internet is reachable.
    pub offline: bool,
    /// The welcome tour was shown (or skipped) once
    pub onboarded: bool,
    /// Units hidden on the services page (service ids plus "phpmyadmin" and "adminer")
    pub hidden_units: Vec<String>,
    /// Extensions, php.ini values and Xdebug
    pub php: PhpConfig,
    /// Modules and httpd.conf values
    pub apache: ApacheConfig,
    /// MariaDB/MySQL (my.ini) and PostgreSQL server values
    pub database: DatabaseConfig,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            http_port: 80,
            mariadb_port: 3306,
            mysql_port: 3306,
            apache_version: None,
            php_version: None,
            mariadb_version: None,
            mysql_version: None,
            phpmyadmin_version: None,
            mailpit_version: None,
            composer_version: None,
            postgresql_version: None,
            adminer_version: None,
            node_version: None,
            pg_port: 5432,
            smtp_port: 1025,
            mail_ui_port: 8025,
            https: false,
            https_port: 443,
            close_to_tray: true,
            autostart_services: false,
            pma_secret: String::new(),
            theme: Theme::default(),
            language: Language::default(),
            animations: true,
            offline: false,
            onboarded: false,
            hidden_units: Vec::new(),
            php: PhpConfig::default(),
            apache: ApacheConfig::default(),
            database: DatabaseConfig::default(),
        }
    }
}

impl Settings {
    fn file(paths: &Paths) -> std::path::PathBuf {
        paths.root.join("anvil.json")
    }

    pub fn load(paths: &Paths) -> Self {
        let mut settings: Self = std::fs::read_to_string(Self::file(paths))
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        if settings.pma_secret.len() != 32 {
            settings.pma_secret = random_hex(32);
            let _ = settings.save(paths);
        }
        settings
    }

    pub fn save(&self, paths: &Paths) -> Result<(), String> {
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(Self::file(paths), text).map_err(|e| format!("anvil.json: {e}"))
    }

    /// Main port: HTTP, database or SMTP
    pub fn port(&self, id: ServiceId) -> u16 {
        self.port_of(id, PortKind::Main).unwrap_or(0)
    }

    /// `None` if the service has no port of this kind (or HTTPS is off)
    pub fn port_of(&self, id: ServiceId, kind: PortKind) -> Option<u16> {
        match (id, kind) {
            (ServiceId::Apache, PortKind::Main) => Some(self.http_port),
            (ServiceId::Apache, PortKind::Https) => self.https.then_some(self.https_port),
            (ServiceId::Mariadb, PortKind::Main) => Some(self.mariadb_port),
            (ServiceId::Mysql, PortKind::Main) => Some(self.mysql_port),
            (ServiceId::Postgresql, PortKind::Main) => Some(self.pg_port),
            (ServiceId::Mailpit, PortKind::Main) => Some(self.smtp_port),
            (ServiceId::Mailpit, PortKind::Ui) => Some(self.mail_ui_port),
            _ => None,
        }
    }

    pub fn set_port(&mut self, id: ServiceId, kind: PortKind, port: u16) -> Result<(), String> {
        let slot = match (id, kind) {
            (ServiceId::Apache, PortKind::Main) => &mut self.http_port,
            (ServiceId::Apache, PortKind::Https) => &mut self.https_port,
            (ServiceId::Mariadb, PortKind::Main) => &mut self.mariadb_port,
            (ServiceId::Mysql, PortKind::Main) => &mut self.mysql_port,
            (ServiceId::Postgresql, PortKind::Main) => &mut self.pg_port,
            (ServiceId::Mailpit, PortKind::Main) => &mut self.smtp_port,
            (ServiceId::Mailpit, PortKind::Ui) => &mut self.mail_ui_port,
            _ => return Err(tr!("{} hat keinen solchen Port.", "{} has no such port.", id.label())),
        };
        *slot = port;
        Ok(())
    }

    /// All ports a service opens, main port first
    pub fn ports(&self, id: ServiceId) -> Vec<(PortKind, u16)> {
        [PortKind::Main, PortKind::Ui, PortKind::Https]
            .into_iter()
            .filter_map(|k| self.port_of(id, k).map(|p| (k, p)))
            .collect()
    }

    /// All services, in the order the UI shows them
    pub fn services(&self) -> [ServiceId; 5] {
        ServiceId::ALL
    }

    pub fn version(&self, id: ServiceId) -> Option<&str> {
        match id {
            ServiceId::Apache => self.apache_version.as_deref(),
            ServiceId::Mariadb => self.mariadb_version.as_deref(),
            ServiceId::Mysql => self.mysql_version.as_deref(),
            ServiceId::Postgresql => self.postgresql_version.as_deref(),
            ServiceId::Mailpit => self.mailpit_version.as_deref(),
        }
    }
}

/// Random hex characters without an extra crate: `RandomState` is seeded
/// randomly by the OS, which is good enough for a local cookie secret.
pub fn random_hex(len: usize) -> String {
    use std::hash::{BuildHasher, Hasher};
    let mut out = String::new();
    while out.len() < len {
        let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
        hasher.write_usize(out.len());
        out.push_str(&format!("{:016x}", hasher.finish()));
    }
    out.truncate(len);
    out
}

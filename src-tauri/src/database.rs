//! Database configuration: the most important server values of MariaDB/MySQL
//! (written to my.ini) and PostgreSQL (passed as `-c` options on start).
//! Stored in `anvil.json` under `database`. MariaDB and MySQL share one set of
//! values, they use the same my.ini template.

use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::paths::Paths;
use crate::services::{self, ServiceId};
use crate::settings::Settings;

/// How strictly MariaDB/MySQL check the data they are given
pub const SQL_MODES: [&str; 3] = ["default", "strict", "relaxed"];
pub const LOG_STATEMENTS: [&str; 4] = ["none", "ddl", "mod", "all"];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct MysqlConfig {
    pub buffer_pool_mb: u32,
    pub max_allowed_packet_mb: u32,
    pub max_connections: u32,
    /// One of [`SQL_MODES`]; "default" leaves the engine's own default
    pub sql_mode: String,
    pub slow_query_log: bool,
    /// Seconds, fractions allowed
    pub long_query_time: f64,
    /// Every query goes to logs/<engine>_query.log
    pub general_log: bool,
}

impl Default for MysqlConfig {
    fn default() -> Self {
        Self {
            buffer_pool_mb: 256,
            max_allowed_packet_mb: 256,
            max_connections: 151,
            sql_mode: "default".into(),
            slow_query_log: false,
            long_query_time: 2.0,
            general_log: false,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct PostgresConfig {
    pub shared_buffers_mb: u32,
    pub work_mem_mb: u32,
    pub max_connections: u32,
    /// One of [`LOG_STATEMENTS`]
    pub log_statement: String,
    pub slow_query_log: bool,
    /// Threshold for the slow query log; kept while the log is off
    pub slow_query_threshold_ms: u32,
}

impl Default for PostgresConfig {
    fn default() -> Self {
        Self {
            shared_buffers_mb: 128,
            work_mem_mb: 4,
            max_connections: 100,
            log_statement: "none".into(),
            slow_query_log: false,
            slow_query_threshold_ms: 500,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct DatabaseConfig {
    pub mysql: MysqlConfig,
    pub postgresql: PostgresConfig,
}

fn range(name: &str, value: u32, min: u32, max: u32) -> Result<(), String> {
    if (min..=max).contains(&value) {
        Ok(())
    } else {
        Err(tr!("{name}: bitte {min} bis {max}.", "{name}: please enter {min} to {max}."))
    }
}

impl DatabaseConfig {
    /// Everything ends up in my.ini or on the command line, so only known values pass.
    pub fn validate(&self) -> Result<(), String> {
        let m = &self.mysql;
        range("Buffer Pool (MB)", m.buffer_pool_mb, 8, 65536)?;
        range("max_allowed_packet (MB)", m.max_allowed_packet_mb, 1, 1024)?;
        range(&tr!("Max. Verbindungen", "Max. connections"), m.max_connections, 1, 10000)?;
        if !SQL_MODES.contains(&m.sql_mode.as_str()) {
            return Err(tr!("Unbekannter SQL-Modus: {}", "Unknown SQL mode: {}", m.sql_mode));
        }
        if !m.long_query_time.is_finite() || !(0.0..=3600.0).contains(&m.long_query_time) {
            return Err(tr!("Langsame Abfragen: bitte 0 bis 3600 Sekunden.", "Slow queries: please enter 0 to 3600 seconds."));
        }
        let p = &self.postgresql;
        range("shared_buffers (MB)", p.shared_buffers_mb, 16, 65536)?;
        range("work_mem (MB)", p.work_mem_mb, 1, 4096)?;
        range(&tr!("Max. Verbindungen", "Max. connections"), p.max_connections, 1, 10000)?;
        if !LOG_STATEMENTS.contains(&p.log_statement.as_str()) {
            return Err(tr!("Unbekannter Wert für log_statement: {}", "Unknown value for log_statement: {}", p.log_statement));
        }
        range(&tr!("Langsame Abfragen (ms)", "Slow queries (ms)"), p.slow_query_threshold_ms, 0, 3_600_000)?;
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// MariaDB / MySQL
// ---------------------------------------------------------------------------

pub const PLACEHOLDER: &str = "DB_SETTINGS";

/// The [mysqld] lines for the template placeholder `{{DB_SETTINGS}}`
pub fn mysql_block(c: &MysqlConfig, id: ServiceId, root: &str) -> String {
    let key = id.key();
    let mut lines = vec![
        format!("innodb_buffer_pool_size = {}M", c.buffer_pool_mb),
        format!("max_allowed_packet = {}M", c.max_allowed_packet_mb),
        format!("max_connections = {}", c.max_connections),
    ];
    match c.sql_mode.as_str() {
        // Strict like MySQL 8, without ONLY_FULL_GROUP_BY, which breaks many older apps
        "strict" => lines.push(
            "sql_mode = \"STRICT_TRANS_TABLES,NO_ZERO_IN_DATE,NO_ZERO_DATE,ERROR_FOR_DIVISION_BY_ZERO,NO_ENGINE_SUBSTITUTION\"".into(),
        ),
        // Forgiving like MySQL 5.6: invalid values are adjusted with a warning
        "relaxed" => lines.push("sql_mode = \"NO_ENGINE_SUBSTITUTION\"".into()),
        _ => {}
    }
    lines.push(format!("slow_query_log = {}", u8::from(c.slow_query_log)));
    if c.slow_query_log {
        lines.push(format!("slow_query_log_file = \"{root}/logs/{key}_slow.log\""));
        lines.push(format!("long_query_time = {}", c.long_query_time));
    }
    lines.push(format!("general_log = {}", u8::from(c.general_log)));
    if c.general_log {
        lines.push(format!("general_log_file = \"{root}/logs/{key}_query.log\""));
    }
    lines.join("\n")
}

/// Fills the my.ini template. A custom template without `{{DB_SETTINGS}}` gets
/// the values appended in a [mysqld] section of their own (later values win).
pub fn render_my_ini(template: &str, vars: &[(&str, String)], block: &str) -> String {
    let mut all = vars.to_vec();
    all.push((PLACEHOLDER, block.to_string()));
    let mut text = services::fill(template, &all);
    if !has_placeholder(template) {
        text.push_str("\n\n# From the databases tab – the custom template has no {{DB_SETTINGS}}\n[mysqld]\n");
        text.push_str(block);
        text.push('\n');
    }
    text
}

pub fn has_placeholder(template: &str) -> bool {
    template.contains(&format!("{{{{{PLACEHOLDER}}}}}"))
}

pub fn my_ini(paths: &Paths, id: ServiceId) -> PathBuf {
    paths.etc.join(id.key()).join("my.ini")
}

// ---------------------------------------------------------------------------
// PostgreSQL
// ---------------------------------------------------------------------------

/// `name=value` pairs, each passed as `-c name=value`
pub fn postgres_options(c: &PostgresConfig) -> Vec<String> {
    vec![
        format!("shared_buffers={}MB", c.shared_buffers_mb),
        format!("work_mem={}MB", c.work_mem_mb),
        format!("max_connections={}", c.max_connections),
        format!("log_statement={}", c.log_statement),
        format!(
            "log_min_duration_statement={}",
            if c.slow_query_log { c.slow_query_threshold_ms as i64 } else { -1 }
        ),
    ]
}

/// Record of the options of the last start: for the "restart needed" hint
/// and so you can look up what PostgreSQL was started with.
pub fn postgres_record(paths: &Paths) -> PathBuf {
    paths.etc.join("postgresql").join("anvil-options.conf")
}

pub fn write_postgres_record(paths: &Paths, options: &[String]) -> Result<(), String> {
    let file = postgres_record(paths);
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let text = format!(
        "# Written by Anvil on every PostgreSQL start – passed as -c options.\n# Change the values in the databases tab.\n{}\n",
        options.join("\n")
    );
    fs::write(&file, text).map_err(|e| format!("{}: {e}", file.display()))
}

// ---------------------------------------------------------------------------
// For the UI
// ---------------------------------------------------------------------------

/// Does the running service still use an older configuration?
pub fn is_stale(paths: &Paths, settings: &Settings, id: ServiceId) -> bool {
    match id {
        ServiceId::Mariadb | ServiceId::Mysql => {
            let Ok(ini) = fs::read_to_string(my_ini(paths, id)) else {
                return false;
            };
            let root = crate::paths::slash(&paths.root);
            !ini.contains(&mysql_block(&settings.database.mysql, id, &root))
        }
        ServiceId::Postgresql => {
            let Ok(record) = fs::read_to_string(postgres_record(paths)) else {
                return false;
            };
            let applied: Vec<&str> = record.lines().filter(|l| !l.starts_with('#')).collect();
            applied != postgres_options(&settings.database.postgresql)
        }
        _ => false,
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DatabaseOverview {
    pub config: DatabaseConfig,
    /// templates/my.ini.tpl replaces the built-in template but lacks {{DB_SETTINGS}}
    pub missing_placeholder: bool,
    /// Running services that still use the old configuration
    pub pending: Vec<ServiceId>,
}

pub fn overview(paths: &Paths, settings: &Settings, running: &[ServiceId]) -> DatabaseOverview {
    let template = services::template(paths, "my.ini.tpl");
    DatabaseOverview {
        config: settings.database.clone(),
        missing_placeholder: !has_placeholder(&template),
        pending: running
            .iter()
            .copied()
            .filter(|id| is_stale(paths, settings, *id))
            .collect(),
    }
}

/// Opens the last written my.ini, or PostgreSQL's option record, in Notepad.
pub fn open_conf(paths: &Paths, id: ServiceId) -> Result<(), String> {
    let file = match id {
        ServiceId::Mariadb | ServiceId::Mysql => my_ini(paths, id),
        ServiceId::Postgresql => postgres_record(paths),
        _ => return Err(tr!("Keine Datenbank.", "Not a database.")),
    };
    if !file.is_file() {
        return Err(tr!("Die Datei entsteht beim ersten Start von {}.", "The file is created when {} starts for the first time.", id.label()));
    }
    std::process::Command::new("notepad.exe")
        .arg(&file)
        .spawn()
        .map(|_| ())
        .map_err(|e| tr!("Editor konnte nicht gestartet werden: {e}", "The editor could not be started: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_block_keeps_previous_values() {
        let block = mysql_block(&MysqlConfig::default(), ServiceId::Mariadb, "C:/anvil");
        assert!(block.contains("innodb_buffer_pool_size = 256M"));
        assert!(block.contains("max_allowed_packet = 256M"));
        assert!(!block.contains("sql_mode"));
        assert!(!block.contains("slow_query_log_file"));
    }

    #[test]
    fn logs_go_to_engine_files() {
        let c = MysqlConfig { slow_query_log: true, general_log: true, long_query_time: 0.5, ..Default::default() };
        let block = mysql_block(&c, ServiceId::Mysql, "C:/anvil");
        assert!(block.contains("C:/anvil/logs/mysql_slow.log"));
        assert!(block.contains("C:/anvil/logs/mysql_query.log"));
        assert!(block.contains("long_query_time = 0.5"));
    }

    #[test]
    fn custom_template_without_placeholder_gets_section() {
        let text = render_my_ini("[mysqld]\nport = 1\n\n[client]\n", &[], "max_connections = 5");
        let tail = text.rsplit("[mysqld]").next().unwrap();
        assert!(tail.contains("max_connections = 5"));
        assert!(!tail.contains("[client]"));
    }

    #[test]
    fn rejects_unknown_values() {
        let mut c = DatabaseConfig::default();
        assert!(c.validate().is_ok());
        c.mysql.sql_mode = "x\ninit_file=evil".into();
        assert!(c.validate().is_err());
        c = DatabaseConfig::default();
        c.postgresql.log_statement = "all; x".into();
        assert!(c.validate().is_err());
        c = DatabaseConfig::default();
        c.mysql.long_query_time = f64::NAN;
        assert!(c.validate().is_err());
    }

    #[test]
    fn postgres_off_means_minus_one() {
        let opts = postgres_options(&PostgresConfig::default());
        assert!(opts.contains(&"log_min_duration_statement=-1".to_string()));
    }
}

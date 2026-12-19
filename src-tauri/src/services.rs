//! Knowledge about the individual services: where are the binaries, which config
//! do they need, which arguments are they started with?
//!
//! Expected layout (one level of nesting such as `Apache24/` is allowed):
//!   bin/apache/2.4.62/bin/httpd.exe
//!   bin/php/8.4.1/php.exe            (thread-safe build with php8apache2_4.dll)
//!   bin/mariadb/11.4.4/bin/mariadbd.exe
//!   bin/mysql/8.4.3/bin/mysqld.exe
//!   bin/postgresql/18.7/bin/postgres.exe

use std::fs;
use std::net::TcpListener;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::paths::{Paths, slash};
use crate::settings::{PortKind, Settings, Theme};

pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[serde(rename_all = "lowercase")]
pub enum ServiceId {
    Apache,
    Mariadb,
    Mysql,
    Postgresql,
    Mailpit,
}

impl ServiceId {
    pub const ALL: [ServiceId; 5] = [
        ServiceId::Apache,
        ServiceId::Mariadb,
        ServiceId::Mysql,
        ServiceId::Postgresql,
        ServiceId::Mailpit,
    ];

    pub fn key(self) -> &'static str {
        match self {
            ServiceId::Apache => "apache",
            ServiceId::Mariadb => "mariadb",
            ServiceId::Mysql => "mysql",
            ServiceId::Postgresql => "postgresql",
            ServiceId::Mailpit => "mailpit",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ServiceId::Apache => "Apache",
            ServiceId::Mariadb => "MariaDB",
            ServiceId::Mysql => "MySQL",
            ServiceId::Postgresql => "PostgreSQL",
            ServiceId::Mailpit => "Mailpit",
        }
    }

    /// Databases keep their data in `data/<key>-<series>/`
    pub fn is_database(self) -> bool {
        matches!(self, ServiceId::Mariadb | ServiceId::Mysql | ServiceId::Postgresql)
    }
}

/// Stdout and stderr of the service process. For PostgreSQL this is the server log itself.
pub fn console_log(paths: &Paths, id: ServiceId) -> PathBuf {
    match id {
        ServiceId::Postgresql => paths.logs.join("postgresql.log"),
        _ => paths.logs.join(format!("{}_console.log", id.key())),
    }
}

/// Version series that shares a data directory. MariaDB and MySQL change their format
/// between minor versions (11.4 -> 11.8), PostgreSQL only between major versions (17 -> 18).
pub fn data_series(id: ServiceId, version: &str) -> String {
    match id {
        ServiceId::Postgresql => version_key(version)
            .first()
            .map(u64::to_string)
            .unwrap_or_else(|| version.to_string()),
        _ => major_minor(version),
    }
}

/// e.g. "mariadb-11.4" or "postgresql-18"
pub fn data_dir_name(id: ServiceId, version: &str) -> String {
    format!("{}-{}", id.key(), data_series(id, version))
}

// ---------------------------------------------------------------------------
// Launch plan
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct Step {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub cwd: PathBuf,
}

#[derive(Debug)]
pub struct LaunchPlan {
    pub label: &'static str,
    pub main: Step,
    pub env: Vec<(String, String)>,
    /// Counts as running once this port accepts connections
    pub port: u16,
    /// All ports the service opens; they must be free before the start
    pub ports: Vec<(PortKind, u16)>,
    /// The process's stdout/stderr end up here
    pub console_log: PathBuf,
    /// Config test, must exit with code 0 (e.g. `httpd -t`)
    pub check: Option<Step>,
    /// One-time initialization (e.g. creating an empty data directory)
    pub init: Option<Step>,
}

pub fn prepare(id: ServiceId, paths: &Paths, settings: &Settings) -> Result<LaunchPlan, String> {
    match id {
        ServiceId::Apache => prepare_apache(paths, settings),
        ServiceId::Mariadb | ServiceId::Mysql => prepare_db(id, paths, settings),
        ServiceId::Postgresql => prepare_postgres(paths, settings),
        ServiceId::Mailpit => prepare_mailpit(paths, settings),
    }
}

/// Clean database shutdown so InnoDB doesn't need recovery on the next
/// start. Apache can simply be killed.
pub fn shutdown_step(id: ServiceId, paths: &Paths, settings: &Settings) -> Option<Step> {
    if id == ServiceId::Postgresql {
        let dir = paths.bin.join(id.key());
        let version = pick_version(&list_versions(&dir), settings.version(id))?;
        let pg = find_postgres(&dir.join(&version))?;
        // "fast": disconnects clients and shuts down cleanly, without crash recovery later
        return Some(Step {
            program: pg.bin.join("pg_ctl.exe"),
            args: vec![
                "stop".into(),
                "-D".into(),
                paths.data.join(data_dir_name(id, &version)).display().to_string(),
                "-m".into(),
                "fast".into(),
                "-w".into(),
                "-t".into(),
                "8".into(),
            ],
            cwd: pg.home,
        });
    }
    if !matches!(id, ServiceId::Mariadb | ServiceId::Mysql) {
        return None;
    }
    let dir = paths.bin.join(id.key());
    let version = pick_version(&list_versions(&dir), settings.version(id))?;
    let db = find_db(&dir.join(version))?;
    Some(Step {
        program: db.admin?,
        args: vec![
            "--protocol=tcp".into(),
            "--host=127.0.0.1".into(),
            format!("--port={}", settings.port(id)),
            "--user=root".into(),
            "shutdown".into(),
        ],
        cwd: db.home,
    })
}

fn not_installed(label: &str, key: &str) -> String {
    tr!("{label} ist nicht installiert. Entpacke es nach bin/{key}/<version>.", "{label} is not installed. Extract it to bin/{key}/<version>.")
}

fn prepare_apache(paths: &Paths, s: &Settings) -> Result<LaunchPlan, String> {
    let dir = paths.bin.join("apache");
    let version = pick_version(&list_versions(&dir), s.apache_version.as_deref())
        .ok_or_else(|| not_installed("Apache", "apache"))?;
    let apache = find_apache(&dir.join(&version))
        .ok_or_else(|| tr!("In bin/apache/{version} fehlt bin/httpd.exe.", "bin/httpd.exe is missing in bin/apache/{version}."))?;

    let mut path_dirs = vec![apache.home.join("bin")];
    let mut env = Vec::new();

    let php_dir = paths.bin.join("php");
    let php_block = match pick_version(&list_versions(&php_dir), s.php_version.as_deref()) {
        None => "# No PHP found: Apache serves static files only.".to_string(),
        Some(pv) => {
            let php = find_php(&php_dir.join(&pv))
                .ok_or_else(|| tr!("In bin/php/{pv} fehlt php.exe.", "php.exe is missing in bin/php/{pv}."))?;
            let module = php.module.clone().ok_or_else(|| {
                tr!(
                    "PHP {pv} hat kein Apache-Modul (php8apache2_4.dll). \
                     Lade die „Thread Safe“-Variante von windows.php.net.",
                    "PHP {pv} has no Apache module (php8apache2_4.dll). \
                     Download the “Thread Safe” build from windows.php.net."
                )
            })?;

            let ini_dir = crate::php::write_ini(paths, s, &pv, &php.dir)?;

            // PHP extensions such as openssl or intl load DLLs from the PHP folder,
            // so it must be on the PATH of the Apache process.
            path_dirs.insert(0, php.dir.clone());
            if let Some(cnf) = crate::php::openssl_conf(&php.dir) {
                env.push(("OPENSSL_CONF".to_string(), cnf.display().to_string()));
            }

            format!(
                "LoadModule php_module \"{}\"\nPHPIniDir \"{}\"\n<FilesMatch \"\\.php$\">\n    SetHandler application/x-httpd-php\n</FilesMatch>",
                slash(&module),
                slash(&ini_dir)
            )
        }
    };

    // Adminer shares the placeholder, so custom templates from older versions get it too
    let pma_block = format!("{}\n\n{}", phpmyadmin_block(paths, s)?, adminer_block(paths, s)?);

    let https_block = if s.https {
        if !apache.home.join("modules").join("mod_ssl.so").is_file() {
            return Err(tr!(
                "Apache {version} enthält kein mod_ssl. Für HTTPS wird ein Build mit mod_ssl gebraucht (z. B. von Apache Lounge).",
                "Apache {version} does not include mod_ssl. HTTPS needs a build with mod_ssl (for example from Apache Lounge)."
            ));
        }
        let cert = crate::tls::ensure_server_cert(paths)?;
        crate::tls::apache_block(paths, s.https_port, &cert)
    } else {
        "# HTTPS is turned off in the settings.".to_string()
    };

    let conf = paths.etc.join("apache").join("httpd.conf");
    let tpl = template(paths, "httpd.conf.tpl");
    let root = slash(&paths.root);
    let directives = crate::apache::directives(&s.apache, s.https, &tpl, &apache.home, &root);
    let mut text = crate::apache::render(
        &tpl,
        &[
            ("ROOT", root.clone()),
            ("APACHE_DIR", slash(&apache.home)),
            ("HTTP_PORT", s.http_port.to_string()),
            ("PHP_BLOCK", php_block),
            ("PMA_BLOCK", pma_block),
            ("HTTPS_BLOCK", https_block.clone()),
        ],
        &directives,
    );
    // Custom templates from older Anvil versions have no placeholder for HTTPS
    if s.https && !tpl.contains("{{HTTPS_BLOCK}}") {
        text.push_str("\n\n# HTTPS – the custom template has no {{HTTPS_BLOCK}} placeholder\n");
        text.push_str(&https_block);
        text.push('\n');
    }
    write_config(&conf, &text, &[])?;

    let step = |args: &[&str]| Step {
        program: apache.httpd.clone(),
        args: args.iter().map(|a| a.to_string()).collect(),
        cwd: apache.home.clone(),
    };
    let conf = conf.to_string_lossy().to_string();

    Ok(LaunchPlan {
        label: "Apache",
        main: step(&["-f", &conf]),
        check: Some(step(&["-t", "-f", &conf])),
        init: None,
        env: {
            env.push(path_env(&path_dirs));
            env
        },
        port: s.http_port,
        ports: s.ports(ServiceId::Apache),
        console_log: paths.logs.join("apache_console.log"),
    })
}

fn prepare_db(id: ServiceId, paths: &Paths, s: &Settings) -> Result<LaunchPlan, String> {
    let key = id.key();
    let label = id.label();
    let dir = paths.bin.join(key);
    let version = pick_version(&list_versions(&dir), s.version(id))
        .ok_or_else(|| not_installed(label, key))?;
    let db = find_db(&dir.join(&version)).ok_or_else(|| {
        tr!("In bin/{key}/{version} fehlt bin/mariadbd.exe bzw. bin/mysqld.exe.", "bin/mariadbd.exe or bin/mysqld.exe is missing in bin/{key}/{version}.")
    })?;
    let port = s.port(id);

    // A separate data directory per engine and major version. The formats
    // are incompatible; a shared folder could destroy data.
    let data_dir = paths.data.join(data_dir_name(id, &version));

    let ini = crate::database::my_ini(paths, id);
    let block = crate::database::mysql_block(&s.database.mysql, id, &slash(&paths.root));
    let text = crate::database::render_my_ini(
        &template(paths, "my.ini.tpl"),
        &[
            ("ROOT", slash(&paths.root)),
            ("DB_DIR", slash(&db.home)),
            ("DATA_DIR", slash(&data_dir)),
            ("DB_PORT", port.to_string()),
            ("DB_KEY", key.to_string()),
            // Otherwise MySQL additionally opens the X Protocol on port 33060.
            // MariaDB doesn't know the option and would refuse to start.
            (
                "ENGINE_EXTRA",
                if id == ServiceId::Mysql {
                    "mysqlx = OFF".into()
                } else {
                    String::new()
                },
            ),
        ],
        &block,
    );
    write_config(&ini, &text, &[])?;
    let defaults = format!("--defaults-file={}", ini.display());

    let init = if data_dir.join("mysql").is_dir() {
        None
    } else if id == ServiceId::Mariadb {
        let tool = db
            .install_db
            .clone()
            .ok_or_else(|| tr!("Im MariaDB-Paket fehlt mariadb-install-db.exe.", "mariadb-install-db.exe is missing in the MariaDB package."))?;
        Some(Step {
            program: tool,
            args: vec![
                format!("--datadir={}", data_dir.display()),
                format!("--port={port}"),
            ],
            cwd: db.home.clone(),
        })
    } else {
        Some(Step {
            program: db.server.clone(),
            args: vec![
                defaults.clone(),
                "--initialize-insecure".into(),
                "--console".into(),
            ],
            cwd: db.home.clone(),
        })
    };

    Ok(LaunchPlan {
        label,
        main: Step {
            program: db.server.clone(),
            args: vec![defaults],
            cwd: db.home.clone(),
        },
        check: None,
        init,
        env: vec![path_env(&[db.home.join("bin")])],
        port,
        ports: s.ports(id),
        console_log: console_log(paths, id),
    })
}

/// PostgreSQL runs next to MariaDB/MySQL on its own port. Its data directory is
/// created by initdb with the superuser `postgres` and passwordless access
/// ("trust"); the server only listens on 127.0.0.1.
fn prepare_postgres(paths: &Paths, s: &Settings) -> Result<LaunchPlan, String> {
    let id = ServiceId::Postgresql;
    let dir = paths.bin.join(id.key());
    let version = pick_version(&list_versions(&dir), s.version(id))
        .ok_or_else(|| not_installed("PostgreSQL", id.key()))?;
    let pg = find_postgres(&dir.join(&version))
        .ok_or_else(|| tr!("In bin/postgresql/{version} fehlt bin/postgres.exe.", "bin/postgres.exe is missing in bin/postgresql/{version}."))?;
    let port = s.port(id);
    let data_dir = paths.data.join(data_dir_name(id, &version));
    let data = data_dir.display().to_string();

    let init = if data_dir.join("PG_VERSION").is_file() {
        None
    } else {
        let initdb = pg.bin.join("initdb.exe");
        if !initdb.is_file() {
            return Err(tr!("In bin/postgresql/{version} fehlt bin/initdb.exe.", "bin/initdb.exe is missing in bin/postgresql/{version}."));
        }
        Some(Step {
            program: initdb,
            args: [
                "-D", &data, "-U", "postgres", "-A", "trust", "-E", "UTF8", "--no-locale",
            ]
            .map(str::to_string)
            .to_vec(),
            cwd: pg.home.clone(),
        })
    };

    let mut args: Vec<String> = vec![
        "-D".into(),
        data,
        "-p".into(),
        port.to_string(),
        "-c".into(),
        "listen_addresses=127.0.0.1".into(),
        // Everything goes to stderr, which Anvil writes to logs/postgresql.log
        "-c".into(),
        "logging_collector=off".into(),
    ];
    // Values from the databases tab
    let options = crate::database::postgres_options(&s.database.postgresql);
    for option in &options {
        args.push("-c".into());
        args.push(option.clone());
    }
    crate::database::write_postgres_record(paths, &options)?;

    Ok(LaunchPlan {
        label: "PostgreSQL",
        main: Step {
            program: pg.server.clone(),
            args,
            cwd: pg.home.clone(),
        },
        check: None,
        init,
        env: vec![path_env(&[pg.bin.clone()])],
        port,
        ports: s.ports(id),
        console_log: console_log(paths, id),
    })
}

/// Mailpit catches all mail PHP sends (php.ini points SMTP to it)
/// and shows it in a web interface.
fn prepare_mailpit(paths: &Paths, s: &Settings) -> Result<LaunchPlan, String> {
    let dir = paths.bin.join("mailpit");
    let version = pick_version(&list_versions(&dir), s.mailpit_version.as_deref())
        .ok_or_else(|| not_installed("Mailpit", "mailpit"))?;
    let exe = locate(&dir.join(&version), "mailpit.exe")
        .ok_or_else(|| tr!("In bin/mailpit/{version} fehlt mailpit.exe.", "mailpit.exe is missing in bin/mailpit/{version}."))?;
    let data = paths.data.join("mailpit");
    fs::create_dir_all(&data).map_err(|e| e.to_string())?;
    let cwd = exe.parent().map(Path::to_path_buf).unwrap_or_else(|| dir.clone());

    Ok(LaunchPlan {
        label: "Mailpit",
        main: Step {
            program: exe,
            args: vec![
                "--smtp".into(),
                format!("127.0.0.1:{}", s.smtp_port),
                "--listen".into(),
                format!("127.0.0.1:{}", s.mail_ui_port),
                "--database".into(),
                data.join("mailpit.db").display().to_string(),
            ],
            cwd,
        },
        check: None,
        init: None,
        env: Vec::new(),
        port: s.mail_ui_port,
        ports: s.ports(ServiceId::Mailpit),
        console_log: console_log(paths, ServiceId::Mailpit),
    })
}

/// Mounts phpMyAdmin at /phpmyadmin and writes its config:
/// automatic login as root, one server entry each for MariaDB and MySQL.
/// PHP rereads the config on every request, so Apache doesn't need to restart.
pub fn phpmyadmin_block(paths: &Paths, s: &Settings) -> Result<String, String> {
    let dir = paths.bin.join("phpmyadmin");
    let Some(version) = pick_version(&list_versions(&dir), s.phpmyadmin_version.as_deref()) else {
        return Ok("# phpMyAdmin is not installed.".into());
    };
    let Some(home) = phpmyadmin_home(paths, s) else {
        return Ok(format!("# index.php is missing in bin/phpmyadmin/{version}."));
    };

    let mut servers = Vec::new();
    for id in [ServiceId::Mariadb, ServiceId::Mysql] {
        if list_versions(&paths.bin.join(id.key())).is_empty() {
            continue;
        }
        servers.push(format!("$i++;"));
        servers.push(format!(
            "$cfg['Servers'][$i]['verbose'] = '{}';",
            id.label()
        ));
        servers.push("$cfg['Servers'][$i]['host'] = '127.0.0.1';".into());
        servers.push(format!("$cfg['Servers'][$i]['port'] = '{}';", s.port(id)));
        servers.push("$cfg['Servers'][$i]['auth_type'] = 'config';".into());
        servers.push("$cfg['Servers'][$i]['user'] = 'root';".into());
        servers.push("$cfg['Servers'][$i]['password'] = '';".into());
        servers.push("$cfg['Servers'][$i]['AllowNoPassword'] = true;".into());
        servers.push(String::new());
    }

    let temp = paths.tmp.join("phpmyadmin");
    fs::create_dir_all(&temp).map_err(|e| e.to_string())?;
    write_config(
        &home.join("config.inc.php"),
        &template(paths, "config.inc.php.tpl"),
        &[
            ("SECRET", s.pma_secret.clone()),
            ("TEMP_DIR", slash(&temp)),
            ("SERVERS", servers.join("\n")),
        ],
    )?;

    Ok([
        phpmyadmin_alias(&home),
        format!("<Directory \"{}\">", slash(&home)),
        "    Options FollowSymLinks".into(),
        "    AllowOverride All".into(),
        "    Require local".into(),
        "    DirectoryIndex index.php".into(),
        "    <IfModule php_module>".into(),
        "        # phpMyAdmin emits deprecation notices with newer PHP versions".into(),
        "        php_admin_flag display_errors Off".into(),
        "    </IfModule>".into(),
        "</Directory>".into(),
    ]
    .join("\n"))
}

/// Folder containing index.php of the selected phpMyAdmin version
pub fn phpmyadmin_home(paths: &Paths, s: &Settings) -> Option<PathBuf> {
    let dir = paths.bin.join("phpmyadmin");
    let version = pick_version(&list_versions(&dir), s.phpmyadmin_version.as_deref())?;
    let index = locate(&dir.join(version), "index.php")?;
    index.parent().map(Path::to_path_buf)
}

fn phpmyadmin_alias(home: &Path) -> String {
    format!("Alias /phpmyadmin \"{}\"", slash(home))
}

/// Does the last written httpd.conf include the selected phpMyAdmin version?
/// After installing or switching versions, that is only the case after an Apache restart.
pub fn phpmyadmin_in_apache_conf(paths: &Paths, s: &Settings) -> bool {
    let Some(home) = phpmyadmin_home(paths, s) else {
        return false;
    };
    fs::read_to_string(paths.etc.join("apache").join("httpd.conf"))
        .is_ok_and(|conf| conf.lines().any(|l| l.trim() == phpmyadmin_alias(&home)))
}

// ---------------------------------------------------------------------------
// Adminer
// ---------------------------------------------------------------------------

/// Adminer is a single PHP file. Apache serves `etc/adminer/`, where Anvil writes
/// an index.php that loads the selected version and logs in without a password.
/// Switching versions only rewrites this file, so Apache doesn't need a restart.
fn adminer_dir(paths: &Paths) -> PathBuf {
    paths.etc.join("adminer")
}

pub fn adminer_file(paths: &Paths, s: &Settings) -> Option<(String, PathBuf)> {
    let dir = paths.bin.join("adminer");
    let version = pick_version(&list_versions(&dir), s.adminer_version.as_deref())?;
    let file = locate(&dir.join(&version), "adminer.php")?;
    Some((version, file))
}

/// Writes `etc/adminer/index.php` and the Forge stylesheet `anvil.css` next to it.
/// Returns `false` if Adminer is not installed.
pub fn write_adminer(paths: &Paths, s: &Settings) -> Result<bool, String> {
    let Some((_, file)) = adminer_file(paths, s) else {
        return Ok(false);
    };
    let mut servers = Vec::new();
    for db in [ServiceId::Mariadb, ServiceId::Mysql] {
        if list_versions(&paths.bin.join(db.key())).is_empty() {
            continue;
        }
        servers.push(format!(
            "    '{}' => ['driver' => 'server', 'server' => '127.0.0.1:{}', 'username' => 'root'],",
            db.key(),
            s.port(db)
        ));
    }
    if !list_versions(&paths.bin.join("postgresql")).is_empty() {
        servers.push(format!(
            "    'postgresql' => ['driver' => 'pgsql', 'server' => '127.0.0.1:{}', 'username' => 'postgres'],",
            s.pg_port
        ));
    }
    write_config(
        &adminer_dir(paths).join("index.php"),
        &template(paths, "adminer.php.tpl"),
        &[
            ("ADMINER_FILE", slash(&file)),
            ("SERVERS", servers.join("\n")),
            // Adminer follows Anvil's color scheme; "system" leaves it to the browser
            (
                "THEME",
                match s.theme {
                    Theme::System => "system",
                    Theme::Light => "light",
                    Theme::Dark => "dark",
                }
                .into(),
            ),
        ],
    )?;
    write_config(
        &adminer_dir(paths).join("anvil.css"),
        &template(paths, "adminer.css.tpl"),
        &[],
    )?;
    Ok(true)
}

/// Mounts Adminer at /adminer
pub fn adminer_block(paths: &Paths, s: &Settings) -> Result<String, String> {
    if !write_adminer(paths, s)? {
        return Ok("# Adminer is not installed.".into());
    }
    let dir = slash(&adminer_dir(paths));
    Ok([
        adminer_alias(paths),
        format!("<Directory \"{dir}\">"),
        "    Require local".into(),
        "    DirectoryIndex index.php".into(),
        "    <IfModule php_module>".into(),
        "        php_admin_flag display_errors Off".into(),
        "    </IfModule>".into(),
        "</Directory>".into(),
    ]
    .join("\n"))
}

fn adminer_alias(paths: &Paths) -> String {
    format!("Alias /adminer \"{}\"", slash(&adminer_dir(paths)))
}

/// Does the last written httpd.conf mount Adminer? Only after an Apache restart
/// following the first installation.
pub fn adminer_in_apache_conf(paths: &Paths) -> bool {
    fs::read_to_string(paths.etc.join("apache").join("httpd.conf"))
        .is_ok_and(|conf| conf.lines().any(|l| l.trim() == adminer_alias(paths)))
}

// ---------------------------------------------------------------------------
// Templates
// ---------------------------------------------------------------------------

pub const TEMPLATES: [(&str, &str); 6] = [
    (
        "httpd.conf.tpl",
        include_str!("../templates/httpd.conf.tpl"),
    ),
    ("php.ini.tpl", include_str!("../templates/php.ini.tpl")),
    ("my.ini.tpl", include_str!("../templates/my.ini.tpl")),
    (
        "config.inc.php.tpl",
        include_str!("../templates/config.inc.php.tpl"),
    ),
    ("adminer.php.tpl", include_str!("../templates/adminer.php.tpl")),
    ("adminer.css.tpl", include_str!("../templates/adminer.css.tpl")),
];

/// A template in `templates/` takes precedence over the built-in one.
/// The built-in ones are placed in `templates/_standard/` for reference and copying.
pub fn template(paths: &Paths, name: &str) -> String {
    fs::read_to_string(paths.templates.join(name)).unwrap_or_else(|_| {
        TEMPLATES
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, t)| t.to_string())
            .unwrap_or_default()
    })
}

/// Replaces `{{NAME}}` in the template with the values.
pub fn fill(template: &str, vars: &[(&str, String)]) -> String {
    let mut text = template.to_string();
    for (key, value) in vars {
        text = text.replace(&format!("{{{{{key}}}}}"), value);
    }
    text
}

pub fn write_config(target: &Path, template: &str, vars: &[(&str, String)]) -> Result<(), String> {
    let text = fill(template, vars);
    if let Some(dir) = target.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    fs::write(target, text).map_err(|e| format!("{}: {e}", target.display()))
}

/// First start: place templates and a start page so you can see what works.
pub fn ensure_defaults(paths: &Paths) -> std::io::Result<()> {
    // Always refresh so new Anvil versions bring along their defaults.
    // Custom changes live one level up and are never overwritten.
    let defaults = paths.templates.join("_standard");
    fs::create_dir_all(&defaults)?;
    for (name, content) in TEMPLATES {
        fs::write(defaults.join(name), content)?;
    }
    fs::write(
        paths.templates.join("README.txt"),
        concat!(
            "Your own templates: copy a file from _standard/ to this folder and change it.\r\n",
            "Anvil then uses it instead of the built-in one. _standard/ is rewritten on every start.\r\n",
            "\r\n",
            "Eigene Vorlagen: Datei aus _standard/ hierher kopieren und anpassen.\r\n",
            "Anvil nutzt dann diese statt der eingebauten. _standard/ wird bei jedem Start neu geschrieben.\r\n",
        ),
    )?;
    fs::create_dir_all(paths.root.join("install"))?;
    if fs::read_dir(&paths.www)?.next().is_none() {
        fs::write(
            paths.www.join("index.php"),
            include_str!("../templates/index.php"),
        )?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Finding binaries
// ---------------------------------------------------------------------------

/// Subfolders, sorted by version number in descending order (8.10 > 8.9).
pub fn list_versions(dir: &Path) -> Vec<String> {
    let mut versions: Vec<String> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().to_string())
        // ".8.4.1.partial" = installation in progress
        .filter(|name| !name.starts_with('.'))
        .collect();
    versions.sort_by_key(|v| std::cmp::Reverse(version_key(v)));
    versions
}

pub fn pick_version(versions: &[String], preferred: Option<&str>) -> Option<String> {
    preferred
        .filter(|p| versions.iter().any(|v| v == p))
        .map(str::to_string)
        .or_else(|| versions.first().cloned())
}

fn version_key(s: &str) -> Vec<u64> {
    s.split(|c: char| !c.is_ascii_digit())
        .filter(|p| !p.is_empty())
        .filter_map(|p| p.parse().ok())
        .collect()
}

pub fn major_minor(version: &str) -> String {
    let parts = version_key(version);
    match parts.as_slice() {
        [a, b, ..] => format!("{a}.{b}"),
        [a] => a.to_string(),
        [] => version.to_string(),
    }
}

/// Looks for `rel` directly in `base` or one level deeper (e.g. `Apache24/bin/httpd.exe`).
pub fn locate(base: &Path, rel: &str) -> Option<PathBuf> {
    let direct = base.join(rel);
    if direct.is_file() {
        return Some(direct);
    }
    fs::read_dir(base)
        .ok()?
        .flatten()
        .map(|e| e.path().join(rel))
        .find(|p| p.is_file())
}

fn first_existing(dir: &Path, names: &[&str]) -> Option<PathBuf> {
    names.iter().map(|n| dir.join(n)).find(|p| p.is_file())
}

struct ApacheInstall {
    home: PathBuf,
    httpd: PathBuf,
}

/// Folder containing `bin/httpd.exe` and `modules/`
pub fn apache_home(base: &Path) -> Option<PathBuf> {
    find_apache(base).map(|a| a.home)
}

fn find_apache(base: &Path) -> Option<ApacheInstall> {
    let httpd = locate(base, "bin/httpd.exe")?;
    let home = httpd.parent()?.parent()?.to_path_buf();
    Some(ApacheInstall { home, httpd })
}

pub struct PhpInstall {
    pub dir: PathBuf,
    pub module: Option<PathBuf>,
}

pub fn find_php(base: &Path) -> Option<PhpInstall> {
    let exe = locate(base, "php.exe")?;
    let dir = exe.parent()?.to_path_buf();
    let module = first_existing(&dir, &["php8apache2_4.dll", "php7apache2_4.dll"]);
    Some(PhpInstall { dir, module })
}

struct DbInstall {
    home: PathBuf,
    server: PathBuf,
    install_db: Option<PathBuf>,
    admin: Option<PathBuf>,
}

fn find_db(base: &Path) -> Option<DbInstall> {
    let server = locate(base, "bin/mariadbd.exe").or_else(|| locate(base, "bin/mysqld.exe"))?;
    let bin = server.parent()?.to_path_buf();
    Some(DbInstall {
        home: bin.parent()?.to_path_buf(),
        install_db: first_existing(&bin, &["mariadb-install-db.exe", "mysql_install_db.exe"]),
        admin: first_existing(&bin, &["mariadb-admin.exe", "mysqladmin.exe"]),
        server,
    })
}

pub struct PgInstall {
    pub home: PathBuf,
    pub bin: PathBuf,
    pub server: PathBuf,
}

pub fn find_postgres(base: &Path) -> Option<PgInstall> {
    let server = locate(base, "bin/postgres.exe")?;
    let bin = server.parent()?.to_path_buf();
    Some(PgInstall {
        home: bin.parent()?.to_path_buf(),
        bin,
        server,
    })
}

fn path_env(dirs: &[PathBuf]) -> (String, String) {
    let mut parts: Vec<String> = dirs.iter().map(|d| d.display().to_string()).collect();
    parts.push(std::env::var("PATH").unwrap_or_default());
    ("PATH".into(), parts.join(";"))
}

// ---------------------------------------------------------------------------
// Ports
// ---------------------------------------------------------------------------

/// `None` if the port is free, otherwise a description of the program using it.
pub fn port_blocker(port: u16) -> Option<String> {
    let free = TcpListener::bind(("0.0.0.0", port)).is_ok()
        && TcpListener::bind(("127.0.0.1", port)).is_ok();
    if free {
        return None;
    }
    Some(port_owner(port).unwrap_or_else(|| "unbekanntes Programm".into()))
}

/// A free port near the taken one: 80 -> 8080…, 443 -> 8443…, otherwise port+1…
/// `taken`: ports of other Anvil services, which may just be stopped.
pub fn suggest_port(port: u16, taken: &[u16]) -> Option<u16> {
    let start = match port {
        80 => 8080,
        443 => 8443,
        p => p.saturating_add(1),
    };
    (start..start.saturating_add(50))
        .filter(|p| *p != 0 && !taken.contains(p))
        .find(|p| port_free(*p))
}

fn port_free(port: u16) -> bool {
    TcpListener::bind(("0.0.0.0", port)).is_ok() && TcpListener::bind(("127.0.0.1", port)).is_ok()
}

/// Determines the process via `netstat`. We deliberately don't compare the
/// state text ("LISTENING" or "ABHÖREN" depending on the Windows language) but
/// the foreign address `…:0`, which only listening sockets have.
fn port_owner(port: u16) -> Option<String> {
    let out = Command::new("netstat")
        .args(["-ano", "-p", "TCP"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let suffix = format!(":{port}");
    let pid = text.lines().find_map(|line| {
        let cols: Vec<&str> = line.split_whitespace().collect();
        (cols.len() >= 5 && cols[1].ends_with(&suffix) && cols[2].ends_with(":0"))
            .then(|| cols[4].to_string())
    })?;

    let out = Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let name = text.split(',').next()?.trim().trim_matches('"');
    if name.is_empty() || name.starts_with("INFO") {
        Some(format!("PID {pid}"))
    } else {
        Some(format!("{name}, PID {pid}"))
    }
}

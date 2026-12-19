// Typed bridge to the Rust backend (src-tauri/src/lib.rs)
import { invoke } from "@tauri-apps/api/core";

export type ServiceId = "apache" | "mariadb" | "mysql" | "postgresql" | "mailpit";
export type PortKind = "main" | "ui" | "https";
export type Theme = "system" | "light" | "dark";
export type Language = "system" | "de" | "en";

export interface Preferences {
  theme: Theme;
  language: Language;
  /** Offline mode: no internet access at all */
  offline: boolean;
  /** Closing the window keeps Anvil in the notification area */
  closeToTray: boolean;
  /** Start all installed services when Anvil starts */
  autostartServices: boolean;
  https: boolean;
  /** Sparks, glow and transitions in the UI */
  animations: boolean;
  /** The welcome tour was shown once */
  onboarded: boolean;
  /** Units hidden on the services page */
  hiddenUnits: UnitId[];
}

/** Everything that can appear as a unit on the services page */
export type UnitId = ServiceId | "phpmyadmin" | "adminer";

export interface PortConflict {
  kind: PortKind;
  port: number;
  /** A free port Anvil suggests instead */
  suggestion: number | null;
}

export interface Project {
  name: string;
  /** Works as name.localhost */
  valid: boolean;
  modified: number | null;
  hasIndex: boolean;
}

/** One entry in a project folder (file browser) */
export interface FileEntry {
  name: string;
  dir: boolean;
  size: number;
  /** node_modules, vendor, .git and the like: shown dimmed */
  heavy: boolean;
}

/** How a file is stored on disk; sent back on save so nothing changes by accident */
export interface FileFormat {
  crlf: boolean;
  bom: boolean;
  encoding: "utf8" | "latin1";
}

export interface FileContent extends FileFormat {
  /** Without BOM, line endings as 
 */
  text: string;
  /** Last change in ms, sent back on save to detect conflicts */
  modified: number;
}

/** Error of writeFile when the file changed on disk since it was read */
export const FILE_CONFLICT = "CONFLICT";

/** Event `files-changed`: relative paths with / */
export interface FilesChanged {
  project: string;
  paths: string[];
}

export interface TlsStatus {
  ca: boolean;
  trusted: boolean;
  names: string[];
  caFile: string;
}

export interface DataDir {
  /** Folder name, e.g. "mariadb-11.4" or "postgresql-18" */
  name: string;
  engine: ServiceId;
  /** Version series, e.g. "11.4" */
  series: string;
  size: number;
  /** Installed versions that use this folder */
  versions: string[];
}

export interface TrayLabels {
  show: string;
  startAll: string;
  stopAll: string;
  openSite: string;
  openPma: string;
  openAdminer: string;
  openMail: string;
  quit: string;
}
export type Status = "stopped" | "starting" | "running" | "stopping" | "error";

export interface PhpInfo {
  versions: string[];
  version: string | null;
}

export interface ServiceInfo {
  id: ServiceId;
  name: string;
  installed: boolean;
  versions: string[];
  version: string | null;
  port: number;
  /** Mailpit: web interface */
  uiPort: number | null;
  /** Apache: only with HTTPS turned on */
  httpsPort: number | null;
  status: Status;
  message: string | null;
  conflict: PortConflict | null;
  pid: number | null;
  startedAt: number | null;
  php: PhpInfo | null;
}

export interface Overview {
  root: string;
  /** Apache, the selected database, PostgreSQL and Mailpit */
  services: ServiceInfo[];
  phpmyadmin: string | null;
  phpmyadminVersions: string[];
  /** httpd.conf includes the selected phpMyAdmin version */
  phpmyadminLinked: boolean;
  https: boolean;
  /** Selected Composer version, if installed */
  composer: string | null;
  adminer: string | null;
  adminerVersions: string[];
  /** httpd.conf mounts Adminer at /adminer */
  adminerLinked: boolean;
  /** Selected Node.js version, if installed */
  node: string | null;
}

export interface LogFile {
  name: string;
  size: number;
}

export interface LogLines {
  file: string;
  lines: string[];
}

export type XdebugMode = "develop" | "debug" | "coverage" | "profile" | "trace";
export const XDEBUG_MODES: XdebugMode[] = ["develop", "debug", "coverage", "profile", "trace"];

/** Must match `DEFAULT_EXTENSIONS` in src-tauri/src/php.rs */
export const DEFAULT_EXTENSIONS = [
  "curl", "exif", "fileinfo", "gd", "intl", "mbstring", "mysqli", "openssl",
  "pdo_mysql", "pdo_pgsql", "pdo_sqlite", "pgsql", "sodium", "sqlite3", "zip",
];

export interface XdebugConfig {
  enabled: boolean;
  modes: XdebugMode[];
  startWithRequest: "trigger" | "yes";
  clientHost: string;
  clientPort: number;
  idekey: string;
}

export interface PhpConfig {
  /** `null` = default selection */
  extensions: string[] | null;
  memoryLimit: string;
  maxExecutionTime: number;
  postMaxSize: string;
  uploadMaxFilesize: string;
  displayErrors: boolean;
  timezone: string;
  opcache: boolean;
  xdebug: XdebugConfig;
}

export interface PhpExtension {
  name: string;
  enabled: boolean;
  default: boolean;
}

export interface PhpOverview {
  versions: string[];
  version: string | null;
  extensions: PhpExtension[];
  opcacheDll: boolean;
  xdebug: { file: string; version: string | null } | null;
  config: PhpConfig;
  /** Built-in values for the reset buttons */
  defaults: PhpConfig;
  /** Apache is still running with the old php.ini */
  pending: boolean;
}

/** Must match `DEFAULT_MODULES` in src-tauri/src/apache.rs */
export const DEFAULT_MODULES = [
  "access_compat", "actions", "alias", "auth_basic", "authn_core", "authn_file", "authz_core",
  "authz_host", "authz_user", "autoindex", "deflate", "dir", "env", "expires", "filter",
  "headers", "log_config", "mime", "rewrite", "setenvif", "vhost_alias",
];

export const LOG_LEVELS = ["crit", "error", "warn", "notice", "info", "debug", "trace1"] as const;
export type LogLevel = (typeof LOG_LEVELS)[number];

export interface ApacheConfig {
  /** `null` = default selection */
  modules: string[] | null;
  logLevel: LogLevel;
  timeout: number;
  threadsPerChild: number;
  directoryIndex: string;
  directoryListing: boolean;
  accessLog: boolean;
}

export interface ApacheModule {
  name: string;
  /** Chosen by the user */
  enabled: boolean;
  /** Actually loaded */
  loaded: boolean;
  default: boolean;
  /** httpd.conf does not start without this module */
  essential: boolean;
  /** The custom template loads it explicitly */
  fromTemplate: boolean;
  neededBy: string[];
  requires: string[];
}

export interface ApacheOverview {
  versions: string[];
  version: string | null;
  modules: ApacheModule[];
  config: ApacheConfig;
  /** Built-in values for the reset buttons */
  defaults: ApacheConfig;
  customTemplate: boolean;
  missingPlaceholders: string[];
  /** Apache is still running with the old httpd.conf */
  pending: boolean;
}

export const SQL_MODES = ["default", "strict", "relaxed"] as const;
export type SqlMode = (typeof SQL_MODES)[number];
export const LOG_STATEMENTS = ["none", "ddl", "mod", "all"] as const;
export type LogStatement = (typeof LOG_STATEMENTS)[number];

/** Shared by MariaDB and MySQL, written to my.ini */
export interface MysqlConfig {
  bufferPoolMb: number;
  maxAllowedPacketMb: number;
  maxConnections: number;
  sqlMode: SqlMode;
  slowQueryLog: boolean;
  /** Seconds, fractions allowed */
  longQueryTime: number;
  generalLog: boolean;
}

/** Passed to postgres.exe as -c options */
export interface PostgresConfig {
  sharedBuffersMb: number;
  workMemMb: number;
  maxConnections: number;
  logStatement: LogStatement;
  slowQueryLog: boolean;
  /** Kept while the log is off */
  slowQueryThresholdMs: number;
}

export interface DatabaseConfig {
  mysql: MysqlConfig;
  postgresql: PostgresConfig;
}

export interface DatabaseOverview {
  config: DatabaseConfig;
  /** templates/my.ini.tpl lacks {{DB_SETTINGS}} */
  missingPlaceholder: boolean;
  /** Running databases that still use the old configuration */
  pending: ServiceId[];
}

export const api = {
  overview: () => invoke<Overview>("overview"),
  start: (id: ServiceId) => invoke<void>("start_service", { id }),
  stop: (id: ServiceId) => invoke<void>("stop_service", { id }),
  restart: (id: ServiceId) => invoke<void>("restart_service", { id }),
  startAll: () => invoke<void>("start_all"),
  stopAll: () => invoke<void>("stop_all"),
  setVersion: (target: ServiceId | Product, version: string) =>
    invoke<void>("set_version", { target, version }),
  setPort: (id: ServiceId, port: number, kind: PortKind = "main") => invoke<void>("set_port", { id, kind, port }),
  getPreferences: () => invoke<Preferences>("get_preferences"),
  setTheme: (theme: Theme) => invoke<void>("set_theme", { theme }),
  setAnimations: (enabled: boolean) => invoke<void>("set_animations", { enabled }),
  setOnboarded: (done: boolean) => invoke<void>("set_onboarded", { done }),
  setHiddenUnits: (units: UnitId[]) => invoke<void>("set_hidden_units", { units }),
  setLanguage: (language: Language) => invoke<void>("set_language", { language }),
  setOffline: (offline: boolean) => invoke<void>("set_offline", { offline }),
  setCloseToTray: (enabled: boolean) => invoke<void>("set_close_to_tray", { enabled }),
  setAutostartServices: (enabled: boolean) => invoke<void>("set_autostart_services", { enabled }),
  launchAtLogin: () => invoke<boolean>("launch_at_login"),
  setLaunchAtLogin: (enabled: boolean) => invoke<void>("set_launch_at_login", { enabled }),
  setTray: (labels: TrayLabels, tooltip: string) => invoke<void>("set_tray", { labels, tooltip }),
  listProjects: () => invoke<Project[]>("list_projects"),
  createProject: (name: string) => invoke<void>("create_project", { name }),
  openProject: (name: string) => invoke<void>("open_project", { name }),
  openTerminal: (project: string | null = null) => invoke<void>("open_terminal", { project }),
  listFiles: (project: string, path: string) => invoke<FileEntry[]>("list_files", { project, path }),
  readFile: (project: string, path: string) => invoke<FileContent>("read_file", { project, path }),
  writeFile: (project: string, path: string, text: string, format: FileFormat, expected: number | null) =>
    invoke<number>("write_file", { project, path, text, format, expected }),
  createFile: (project: string, path: string, dir: boolean) => invoke<void>("create_file", { project, path, dir }),
  renameFile: (project: string, from: string, to: string) => invoke<void>("rename_file", { project, from, to }),
  deleteFile: (project: string, path: string) => invoke<void>("delete_file", { project, path }),
  /** Emits `files-changed` for this project; null stops watching */
  watchProject: (project: string | null) => invoke<void>("watch_project", { project }),
  hasVscode: () => invoke<boolean>("has_vscode"),
  openInVscode: (project: string, file: string | null = null) => invoke<void>("open_in_vscode", { project, file }),
  setUnsaved: (value: boolean) => invoke<void>("set_unsaved", { value }),
  quitApp: () => invoke<void>("quit_app"),
  setHttps: (enabled: boolean) => invoke<void>("set_https", { enabled }),
  tlsStatus: () => invoke<TlsStatus>("tls_status"),
  trustCa: () => invoke<void>("trust_ca"),
  untrustCa: () => invoke<void>("untrust_ca"),
  listDataDirs: () => invoke<DataDir[]>("list_data_dirs"),
  deleteDataDir: (name: string) => invoke<void>("delete_data_dir", { name }),
  listLogs: () => invoke<LogFile[]>("list_logs"),
  readLog: (name: string, lines = 500) => invoke<string[]>("read_log", { name, lines }),
  clearLog: (name: string) => invoke<void>("clear_log", { name }),
  openLog: (name: string) => invoke<void>("open_log", { name }),
  openFolder: (which: string) => invoke<void>("open_folder", { which }),
  phpOverview: () => invoke<PhpOverview>("php_overview"),
  setPhpConfig: (config: PhpConfig) => invoke<void>("set_php_config", { config }),
  installXdebug: () => invoke<string>("install_xdebug"),
  openPhpIni: () => invoke<void>("open_php_ini"),
  apacheOverview: () => invoke<ApacheOverview>("apache_overview"),
  setApacheConfig: (config: ApacheConfig) => invoke<void>("set_apache_config", { config }),
  openApacheConf: () => invoke<void>("open_apache_conf"),
  databaseOverview: () => invoke<DatabaseOverview>("database_overview"),
  setDatabaseConfig: (config: DatabaseConfig) => invoke<void>("set_database_config", { config }),
  openDatabaseConf: (id: ServiceId) => invoke<void>("open_database_conf", { id }),
};

// ---------------------------------------------------------------------------
// Packages
// ---------------------------------------------------------------------------

export type Product =
  | "apache"
  | "php"
  | "mariadb"
  | "mysql"
  | "postgresql"
  | "phpmyadmin"
  | "adminer"
  | "mailpit"
  | "composer"
  | "node";

/** `homepage`: the project's own website, linked next to the name in the packages view */
export const PRODUCTS: { id: Product; name: string; homepage: string }[] = [
  { id: "apache", name: "Apache", homepage: "https://httpd.apache.org/" },
  { id: "php", name: "PHP", homepage: "https://www.php.net/" },
  { id: "mariadb", name: "MariaDB", homepage: "https://mariadb.org/" },
  { id: "mysql", name: "MySQL", homepage: "https://www.mysql.com/" },
  { id: "postgresql", name: "PostgreSQL", homepage: "https://www.postgresql.org/" },
  { id: "phpmyadmin", name: "phpMyAdmin", homepage: "https://www.phpmyadmin.net/" },
  { id: "adminer", name: "Adminer", homepage: "https://www.adminer.org/" },
  { id: "mailpit", name: "Mailpit", homepage: "https://mailpit.axllent.org/" },
  { id: "composer", name: "Composer", homepage: "https://getcomposer.org/" },
  { id: "node", name: "Node.js", homepage: "https://nodejs.org/" },
];

export interface Release {
  product: Product;
  version: string;
  label: string | null;
  url: string;
  file: string;
  size: number | null;
  sha256: string | null;
  sha256Url: string | null;
  /** Currently offered by the vendor; `false` = older version from the archive */
  current: boolean;
}

export interface Catalog {
  releases: Release[];
  errors: string[];
  /** Last successful online fetch (Unix seconds) */
  fetchedAt: number | null;
  /** Served from the saved list: offline mode or no connection */
  offline: boolean;
}

export interface Installed {
  product: Product;
  versions: string[];
}

export type Phase = "downloading" | "verifying" | "extracting" | "done" | "failed";

export interface Progress {
  id: string;
  source: "download" | "file" | "folder";
  product: Product | null;
  version: string | null;
  phase: Phase;
  done: number;
  total: number;
  message: string | null;
}

export interface RuntimeStatus {
  installed: string | null;
  required: string | null;
  requiredBy: string[];
  ok: boolean;
  installing: boolean;
  message: string | null;
}

export const packagesApi = {
  catalog: (refresh = false) => invoke<Catalog>("catalog", { refresh }),
  installed: () => invoke<Installed[]>("packages"),
  install: (release: Release) => invoke<void>("install_release", { release }),
  installFile: (path: string) => invoke<void>("install_file", { path }),
  remove: (product: Product, version: string) => invoke<void>("remove_package", { product, version }),
  runtime: () => invoke<RuntimeStatus>("runtime_status"),
  installRuntime: () => invoke<void>("install_runtime"),
};

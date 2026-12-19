//! Catalog: which versions are available online?
//!
//! Sources (all verified, as of November 2026):
//! - PHP:        windows.php.net releases.json (current versions, with SHA-256)
//!               + archive directory for older versions (without SHA-256)
//! - Apache:     Apache Lounge download pages (only the latest build per compiler)
//! - MariaDB:    downloads.mariadb.org REST API (all releases, with SHA-256)
//! - MySQL:      Git tags of the official repo + cdn.mysql.com
//!               (the download page itself blocks automated requests)
//! - phpMyAdmin: phpmyadmin.net version.json (current branches)
//!               + files page for older 5.x versions (with SHA-256)
//! - Mailpit:    GitHub releases API (asset digest = SHA-256)
//! - Composer:   getcomposer.org/versions (stable and LTS, .sha256sum per file)
//! - PostgreSQL: postgresql.org/versions.json + EDB binary ZIPs (HEAD check, no checksum)
//! - Adminer:    GitHub releases API (asset digest = SHA-256)
//! - Node.js:    nodejs.org/dist/index.json (SHASUMS256.txt per version)

use std::collections::HashMap;
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Product {
    Apache,
    Php,
    Mariadb,
    Mysql,
    Phpmyadmin,
    Mailpit,
    Composer,
    Postgresql,
    Adminer,
    Node,
}

impl Product {
    pub const ALL: [Product; 10] = [
        Product::Apache,
        Product::Php,
        Product::Mariadb,
        Product::Mysql,
        Product::Postgresql,
        Product::Phpmyadmin,
        Product::Adminer,
        Product::Mailpit,
        Product::Composer,
        Product::Node,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Product::Apache => "apache",
            Product::Php => "php",
            Product::Mariadb => "mariadb",
            Product::Mysql => "mysql",
            Product::Phpmyadmin => "phpmyadmin",
            Product::Mailpit => "mailpit",
            Product::Composer => "composer",
            Product::Postgresql => "postgresql",
            Product::Adminer => "adminer",
            Product::Node => "node",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Product::Apache => "Apache",
            Product::Php => "PHP",
            Product::Mariadb => "MariaDB",
            Product::Mysql => "MySQL",
            Product::Phpmyadmin => "phpMyAdmin",
            Product::Mailpit => "Mailpit",
            Product::Composer => "Composer",
            Product::Postgresql => "PostgreSQL",
            Product::Adminer => "Adminer",
            Product::Node => "Node.js",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Release {
    pub product: Product,
    pub version: String,
    /// Short tag such as "LTS" or "VS17"
    pub label: Option<String>,
    pub url: String,
    pub file: String,
    pub size: Option<u64>,
    pub sha256: Option<String>,
    /// Some sources provide the checksum as a separate file
    pub sha256_url: Option<String>,
    /// Currently offered by the vendor. `false` = older version from the archive
    #[serde(default)]
    pub current: bool,
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Catalog {
    pub releases: Vec<Release>,
    /// One error message per source that could not be reached
    pub errors: Vec<String>,
    /// When the list was last fetched successfully (Unix seconds)
    #[serde(default)]
    pub fetched_at: Option<u64>,
    /// Served from the saved list because Anvil is offline (mode or no connection)
    #[serde(default)]
    pub offline: bool,
    /// Products whose source failed in this fetch (internal, for merging)
    #[serde(skip)]
    pub failed: Vec<Product>,
}

impl Catalog {
    /// Keeps the releases of failed sources from an earlier fetch,
    /// so an offline moment doesn't empty the list.
    pub fn merge_failed_from(&mut self, previous: &Catalog) {
        for product in &self.failed {
            self.releases
                .extend(previous.releases.iter().filter(|r| r.product == *product).cloned());
        }
    }

    /// Did at least one source answer?
    pub fn any_success(&self) -> bool {
        self.failed.len() < Product::ALL.len()
    }
}

/// Cached catalog on disk, so the list is available offline (e.g. on a USB stick)
pub fn load_cached(path: &std::path::Path) -> Option<Catalog> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn save_cached(path: &std::path::Path, catalog: &Catalog) -> Result<(), String> {
    let json = serde_json::to_string(catalog).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

// ---------------------------------------------------------------------------
// Offline mode
// ---------------------------------------------------------------------------

/// Offline mode from the settings: no network access at all
static OFFLINE: AtomicBool = AtomicBool::new(false);

pub fn offline_error() -> String {
    tr!(
        "Der Offline-Modus ist aktiv. Anvil greift nicht auf das Internet zu.",
        "Offline mode is on. Anvil does not access the internet."
    )
}

pub fn set_offline(offline: bool) {
    OFFLINE.store(offline, Ordering::SeqCst);
}

pub fn is_offline() -> bool {
    OFFLINE.load(Ordering::SeqCst)
}

/// Guard in front of every network access
pub fn ensure_online() -> Result<(), String> {
    if is_offline() {
        Err(offline_error())
    } else {
        Ok(())
    }
}

/// Quick check whether the internet is reachable: a TCP connection to one of a few
/// catalog hosts, all tried in parallel. Avoids waiting for ten sources to time out.
pub fn reachable() -> bool {
    if is_offline() {
        return false;
    }
    const HOSTS: [&str; 3] = ["api.github.com:443", "nodejs.org:443", "windows.php.net:443"];
    std::thread::scope(|scope| {
        let checks: Vec<_> = HOSTS
            .iter()
            .map(|host| {
                scope.spawn(move || {
                    host.to_socket_addrs().ok().into_iter().flatten().any(|addr| {
                        TcpStream::connect_timeout(&addr, Duration::from_secs(3)).is_ok()
                    })
                })
            })
            .collect();
        checks.into_iter().any(|h| h.join().unwrap_or(false))
    })
}

pub fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .user_agent(concat!("Anvil/", env!("CARGO_PKG_VERSION")))
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(60))
        .build()
}

/// Queries all sources in parallel. If one fails, the others still deliver.
pub fn fetch_all() -> Catalog {
    if is_offline() {
        return Catalog {
            errors: vec![offline_error()],
            failed: Product::ALL.to_vec(),
            offline: true,
            ..Catalog::default()
        };
    }
    let results: Vec<(Product, Result<Vec<Release>, String>)> = std::thread::scope(|scope| {
        let handles: Vec<_> = Product::ALL
            .iter()
            .map(|p| {
                let p = *p;
                scope.spawn(move || {
                    let agent = agent();
                    let result = match p {
                        Product::Php => php(&agent),
                        Product::Apache => apache(&agent),
                        Product::Mariadb => mariadb(&agent),
                        Product::Mysql => mysql(&agent),
                        Product::Phpmyadmin => phpmyadmin(&agent),
                        Product::Mailpit => mailpit(&agent),
                        Product::Composer => composer(&agent),
                        Product::Postgresql => postgresql(&agent),
                        Product::Adminer => adminer(&agent),
                        Product::Node => node(&agent),
                    };
                    (p, result)
                })
            })
            .collect();
        handles.into_iter().filter_map(|h| h.join().ok()).collect()
    });

    let mut catalog = Catalog {
        fetched_at: Some(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
        ),
        ..Catalog::default()
    };
    for (product, result) in results {
        match result {
            Ok(mut list) => {
                list.sort_by_key(|r| std::cmp::Reverse(version_key(&r.version)));
                catalog.releases.extend(list);
            }
            Err(e) => {
                catalog.errors.push(format!("{}: {e}", product.label()));
                catalog.failed.push(product);
            }
        }
    }
    catalog
}

// ---------------------------------------------------------------------------
// Sources
// ---------------------------------------------------------------------------

/// Older PHP versions from the archive, PHP 7 and later
const PHP_ARCHIVE: &str = "https://downloads.php.net/~windows/releases/archives/";

fn php(agent: &ureq::Agent) -> Result<Vec<Release>, String> {
    let mut out = php_current(agent)?;
    // If the archive is unavailable, at least the current versions remain
    if let Ok(archive) = php_archive(agent) {
        for release in archive {
            if !out.iter().any(|r| r.version == release.version) {
                out.push(release);
            }
        }
    }
    Ok(out)
}

fn php_current(agent: &ureq::Agent) -> Result<Vec<Release>, String> {
    let data: HashMap<String, serde_json::Value> = get_json(
        agent,
        "https://windows.php.net/downloads/releases/releases.json",
    )?;
    let mut out = Vec::new();
    for entry in data.values() {
        let (Some(version), Some(builds)) = (entry["version"].as_str(), entry.as_object()) else {
            continue;
        };
        // Apache needs the thread-safe variant ("ts-vs17-x64" etc.)
        let Some((build, info)) = builds
            .iter()
            .find(|(k, _)| k.starts_with("ts-") && k.ends_with("-x64"))
        else {
            continue;
        };
        let Some(path) = info["zip"]["path"].as_str() else {
            continue;
        };
        out.push(Release {
            product: Product::Php,
            version: version.to_string(),
            label: build.split('-').nth(1).map(str::to_uppercase),
            url: format!("https://windows.php.net/downloads/releases/{path}"),
            file: path.to_string(),
            size: info["zip"]["size"].as_str().and_then(parse_size),
            sha256: info["zip"]["sha256"].as_str().map(str::to_lowercase),
            sha256_url: None,
            current: true,
        });
    }
    Ok(out)
}

/// Directory listing of the archive: `<a href="php-8.3.1-Win32-vs16-x64.zip">…</a> … <td align="right"> 31M</td>`
fn php_archive(agent: &ureq::Agent) -> Result<Vec<Release>, String> {
    let html = get_text(agent, PHP_ARCHIVE)?;
    let mut out: Vec<Release> = Vec::new();
    for row in html.split("<tr>").skip(1) {
        let Some(file) = row
            .split("href=\"")
            .nth(1)
            .and_then(|s| s.split('"').next())
        else {
            continue;
        };
        // Only thread-safe 64-bit builds: php-<version>-Win32-<vc15|vs16|vs17>-x64.zip
        let Some(rest) = file
            .strip_prefix("php-")
            .and_then(|f| f.strip_suffix("-x64.zip"))
        else {
            continue;
        };
        let mut parts = rest.split('-');
        let (Some(version), Some("Win32"), Some(compiler), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        if !version.chars().all(|c| c.is_ascii_digit() || c == '.')
            || version_key(version).first() < Some(&7)
        {
            continue;
        }
        if out.iter().any(|r| r.version == version) {
            continue;
        }
        let size = row
            .split("<td align=\"right\">")
            .nth(2)
            .and_then(|s| s.split('<').next())
            .and_then(parse_size);
        out.push(Release {
            product: Product::Php,
            version: version.to_string(),
            label: Some(compiler.to_uppercase()),
            url: format!("{PHP_ARCHIVE}{file}"),
            file: file.to_string(),
            size,
            sha256: None,
            sha256_url: None,
            current: false,
        });
    }
    Ok(out)
}

fn apache(agent: &ureq::Agent) -> Result<Vec<Release>, String> {
    let main = get_text(agent, "https://www.apachelounge.com/download/")?;
    // Apache Lounge keeps no old versions, only the last build for the older compiler
    let older = get_text(agent, "https://www.apachelounge.com/download/VS17/").unwrap_or_default();
    let mut out: Vec<Release> = Vec::new();
    for (current, html) in [(true, &main), (false, &older)] {
        for href in html
            .split("href=\"")
            .skip(1)
            .filter_map(|s| s.split('"').next())
        {
            let lower = href.to_lowercase();
            if !lower.contains("/binaries/httpd-")
                || !lower.contains("win64")
                || !lower.ends_with(".zip")
            {
                continue;
            }
            let file = href.rsplit('/').next().unwrap_or(href).to_string();
            let Some(version) = file.split('-').nth(1).map(str::to_string) else {
                continue;
            };
            if out
                .iter()
                .any(|r| r.file.eq_ignore_ascii_case(&file) || r.version == version)
            {
                continue;
            }
            let compiler = lower
                .rsplit("win64-")
                .next()
                .map(|s| s.trim_end_matches(".zip").to_uppercase());
            out.push(Release {
                product: Product::Apache,
                version,
                label: compiler,
                url: format!("https://www.apachelounge.com{href}"),
                file,
                size: None,
                sha256: None,
                sha256_url: None,
                current,
            });
        }
    }
    if out.is_empty() {
        return Err(tr!("Auf der Download-Seite wurde kein Win64-Paket gefunden.", "No Win64 package was found on the download page."));
    }
    Ok(out)
}

#[derive(Deserialize)]
struct MariaMajors {
    major_releases: Vec<MariaMajor>,
}
#[derive(Deserialize)]
struct MariaMajor {
    release_id: String,
    release_status: String,
    release_support_type: Option<String>,
}
#[derive(Deserialize)]
struct MariaReleases {
    releases: HashMap<String, MariaRelease>,
}
#[derive(Deserialize)]
struct MariaRelease {
    files: Vec<MariaFile>,
}
#[derive(Deserialize)]
struct MariaFile {
    file_name: String,
    file_download_url: String,
    checksum: Option<MariaChecksum>,
}
#[derive(Deserialize)]
struct MariaChecksum {
    sha256sum: Option<String>,
}

fn mariadb(agent: &ureq::Agent) -> Result<Vec<Release>, String> {
    let majors: MariaMajors = get_json(agent, "https://downloads.mariadb.org/rest-api/mariadb/")?;
    let stable: Vec<MariaMajor> = majors
        .major_releases
        .into_iter()
        .filter(|m| m.release_status == "Stable")
        .take(10)
        .collect();

    let found: Vec<Vec<Release>> = std::thread::scope(|scope| {
        let handles: Vec<_> = stable
            .iter()
            .map(|major| {
                scope.spawn(move || {
                    let url = format!(
                        "https://downloads.mariadb.org/rest-api/mariadb/{}/",
                        major.release_id
                    );
                    let Ok(data) = get_json::<MariaReleases>(agent, &url) else {
                        return Vec::new();
                    };
                    // All releases of the branch that have a Windows ZIP
                    let mut list: Vec<Release> = data
                        .releases
                        .iter()
                        .filter_map(|(version, release)| {
                            let file = release
                                .files
                                .iter()
                                .find(|f| f.file_name.ends_with("-winx64.zip"))?;
                            Some(Release {
                                product: Product::Mariadb,
                                version: version.clone(),
                                label: match major.release_support_type.as_deref() {
                                    Some("Long Term Support") => Some("LTS".into()),
                                    Some(other) => Some(other.into()),
                                    None => None,
                                },
                                url: file.file_download_url.replacen("http://", "https://", 1),
                                file: file.file_name.clone(),
                                size: None,
                                sha256: file.checksum.as_ref().and_then(|c| c.sha256sum.clone()),
                                sha256_url: None,
                                current: false,
                            })
                        })
                        .collect();
                    mark_newest(&mut list);
                    list
                })
            })
            .collect();
        handles.into_iter().filter_map(|h| h.join().ok()).collect()
    });
    Ok(found.into_iter().flatten().collect())
}

#[derive(Deserialize)]
struct GitRef {
    #[serde(rename = "ref")]
    name: String,
}

/// How many versions are offered per MySQL series
const MYSQL_PER_SERIES: usize = 12;

fn mysql(agent: &ureq::Agent) -> Result<Vec<Release>, String> {
    // (tag prefix, label)
    let series = [
        ("mysql-9", "Innovation"),
        ("mysql-8.4", "LTS"),
        ("mysql-8.0", "End of Life"),
    ];
    let found: Vec<Vec<Release>> = std::thread::scope(|scope| {
        let handles: Vec<_> = series
            .iter()
            .map(|(prefix, label)| {
                scope.spawn(move || {
                    let url = format!("https://api.github.com/repos/mysql/mysql-server/git/matching-refs/tags/{prefix}");
                    let Ok(refs) = get_json::<Vec<GitRef>>(agent, &url) else { return Vec::new() };
                    let mut versions: Vec<String> = refs
                        .iter()
                        .filter_map(|r| r.name.rsplit("mysql-").next())
                        .filter(|v| v.chars().all(|c| c.is_ascii_digit() || c == '.'))
                        .map(str::to_string)
                        .collect();
                    versions.sort_by_key(|v| std::cmp::Reverse(version_key(v)));
                    // The latest versions of the series, checked in parallel via HEAD: a tag can
                    // exist before the binaries are published.
                    std::thread::scope(|inner| {
                        let checks: Vec<_> = versions
                            .iter()
                            .take(MYSQL_PER_SERIES)
                            .map(|v| inner.spawn(move || mysql_release(agent, v, label)))
                            .collect();
                        let mut list: Vec<Release> = checks.into_iter().filter_map(|h| h.join().ok().flatten()).collect();
                        mark_newest(&mut list);
                        list
                    })
                })
            })
            .collect();
        handles.into_iter().filter_map(|h| h.join().ok()).collect()
    });
    let list: Vec<Release> = found.into_iter().flatten().collect();
    if list.is_empty() {
        return Err(tr!("Keine MySQL-Version gefunden (GitHub-Limit erreicht?).", "No MySQL version found (GitHub limit reached?)."));
    }
    Ok(list)
}

fn mysql_release(agent: &ureq::Agent, version: &str, label: &str) -> Option<Release> {
    let parts = version_key(version);
    let series = format!("{}.{}", parts.first()?, parts.get(1)?);
    let file = format!("mysql-{version}-winx64.zip");
    [
        format!("https://cdn.mysql.com/Downloads/MySQL-{series}/{file}"),
        format!("https://cdn.mysql.com/archives/mysql-{series}/{file}"),
    ]
    .into_iter()
    .find_map(|url| {
        let response = agent.head(&url).call().ok()?;
        Some(Release {
            product: Product::Mysql,
            version: version.to_string(),
            label: Some(label.to_string()),
            size: response
                .header("Content-Length")
                .and_then(|s| s.parse().ok()),
            url,
            file: file.clone(),
            sha256: None,
            sha256_url: None,
            current: false,
        })
    })
}

#[derive(Deserialize)]
struct PmaInfo {
    releases: Vec<PmaRelease>,
}
#[derive(Deserialize)]
struct PmaRelease {
    version: String,
    php_versions: Option<String>,
}

fn phpmyadmin(agent: &ureq::Agent) -> Result<Vec<Release>, String> {
    let mut out = phpmyadmin_current(agent)?;
    if let Ok(archive) = phpmyadmin_archive(agent) {
        for release in archive {
            if !out.iter().any(|r| r.version == release.version) {
                out.push(release);
            }
        }
    }
    Ok(out)
}

/// File page: `<a href="https://files.phpmyadmin.net/…/phpMyAdmin-5.2.2-all-languages.zip"
/// title="Download zip compressed release, 15.1 MB" data-sha256="…">`
fn phpmyadmin_archive(agent: &ureq::Agent) -> Result<Vec<Release>, String> {
    let html = get_text(agent, "https://www.phpmyadmin.net/files/")?;
    let mut out: Vec<Release> = Vec::new();
    for tag in html
        .split("<a ")
        .skip(1)
        .filter_map(|s| s.split('>').next())
    {
        let attr = |name: &str| {
            tag.split(&format!("{name}=\""))
                .nth(1)
                .and_then(|s| s.split('"').next())
        };
        let Some(url) = attr("href") else { continue };
        let file = url.rsplit('/').next().unwrap_or(url);
        let Some(version) = file
            .strip_prefix("phpMyAdmin-")
            .and_then(|f| f.strip_suffix("-all-languages.zip"))
        else {
            continue;
        };
        // Only stable 5.x versions, no release candidates
        if !version.chars().all(|c| c.is_ascii_digit() || c == '.')
            || version_key(version).first() < Some(&5)
        {
            continue;
        }
        if out.iter().any(|r| r.version == version) {
            continue;
        }
        out.push(Release {
            product: Product::Phpmyadmin,
            version: version.to_string(),
            label: None,
            url: url.to_string(),
            file: file.to_string(),
            size: attr("title")
                .and_then(|t| t.rsplit(", ").next())
                .and_then(parse_size),
            sha256: attr("data-sha256").map(str::to_lowercase),
            sha256_url: Some(format!("{url}.sha256")),
            current: false,
        });
    }
    Ok(out)
}

fn phpmyadmin_current(agent: &ureq::Agent) -> Result<Vec<Release>, String> {
    let info: PmaInfo = get_json(agent, "https://www.phpmyadmin.net/home_page/version.json")?;
    Ok(info
        .releases
        .into_iter()
        .filter(|r| {
            version_key(&r.version)
                .first()
                .is_some_and(|major| *major >= 5)
        })
        .map(|r| {
            let file = format!("phpMyAdmin-{}-all-languages.zip", r.version);
            let url = format!(
                "https://files.phpmyadmin.net/phpMyAdmin/{}/{file}",
                r.version
            );
            Release {
                product: Product::Phpmyadmin,
                // ">=7.2,<8.4" -> "PHP < 8.4" (the upper bound is what matters)
                label: r.php_versions.and_then(|p| {
                    p.split(',')
                        .find(|x| x.starts_with('<'))
                        .map(|x| format!("PHP < {}", x.trim_start_matches(['<', '='])))
                }),
                sha256_url: Some(format!("{url}.sha256")),
                current: true,
                version: r.version,
                url,
                file,
                size: None,
                sha256: None,
            }
        })
        .collect())
}

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    draft: bool,
    assets: Vec<GithubAsset>,
}
#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
    size: Option<u64>,
    /// "sha256:…", provided by GitHub for newer uploads
    digest: Option<String>,
}

const MAILPIT_ASSET: &str = "mailpit-windows-amd64.zip";

fn mailpit(agent: &ureq::Agent) -> Result<Vec<Release>, String> {
    let list: Vec<GithubRelease> = get_json(
        agent,
        "https://api.github.com/repos/axllent/mailpit/releases?per_page=30",
    )?;
    let mut out: Vec<Release> = list
        .into_iter()
        .filter(|r| !r.prerelease && !r.draft)
        .filter_map(|r| {
            let asset = r.assets.into_iter().find(|a| a.name == MAILPIT_ASSET)?;
            Some(Release {
                product: Product::Mailpit,
                version: r.tag_name.trim_start_matches('v').to_string(),
                label: None,
                url: asset.browser_download_url,
                file: format!("mailpit-{}-windows-amd64.zip", r.tag_name.trim_start_matches('v')),
                size: asset.size,
                sha256: asset
                    .digest
                    .and_then(|d| d.strip_prefix("sha256:").map(str::to_lowercase)),
                sha256_url: None,
                current: false,
            })
        })
        .collect();
    mark_newest(&mut out);
    Ok(out)
}

#[derive(Deserialize)]
struct ComposerVersions {
    stable: Vec<ComposerVersion>,
}
#[derive(Deserialize)]
struct ComposerVersion {
    version: String,
    path: String,
    #[serde(default)]
    lts: bool,
}

/// Composer is a single PHP archive (composer.phar), not a ZIP.
fn composer(agent: &ureq::Agent) -> Result<Vec<Release>, String> {
    let versions: ComposerVersions = get_json(agent, "https://getcomposer.org/versions")?;
    Ok(versions
        .stable
        .into_iter()
        .map(|v| {
            let url = format!("https://getcomposer.org{}", v.path);
            Release {
                product: Product::Composer,
                label: v.lts.then(|| "LTS".to_string()),
                sha256_url: Some(format!("{url}.sha256sum")),
                current: true,
                file: format!("composer-{}.phar", v.version),
                version: v.version,
                url,
                size: None,
                sha256: None,
            }
        })
        .collect())
}

#[derive(Deserialize)]
struct PgMajor {
    major: String,
    #[serde(rename = "latestMinor")]
    latest_minor: String,
    supported: bool,
}

/// How many minor versions are offered per PostgreSQL major version
const PG_PER_MAJOR: u64 = 4;

/// EDB publishes the plain binaries as ZIP, without a checksum. The build number
/// after the version ("-1", "-2", …) grows with repackaged builds; we take the highest.
fn postgresql(agent: &ureq::Agent) -> Result<Vec<Release>, String> {
    let majors: Vec<PgMajor> = get_json(agent, "https://www.postgresql.org/versions.json")?;
    let versions: Vec<String> = majors
        .iter()
        .filter(|m| m.supported)
        .flat_map(|m| {
            let latest: u64 = m.latest_minor.parse().unwrap_or(0);
            (latest.saturating_sub(PG_PER_MAJOR - 1)..=latest)
                .rev()
                .map(move |minor| format!("{}.{minor}", m.major))
        })
        .collect();
    let found: Vec<Release> = std::thread::scope(|scope| {
        let handles: Vec<_> = versions
            .iter()
            .map(|version| scope.spawn(move || postgresql_release(agent, version)))
            .collect();
        handles.into_iter().filter_map(|h| h.join().ok().flatten()).collect()
    });
    let mut per_major: HashMap<String, Vec<Release>> = HashMap::new();
    for release in found {
        per_major.entry(major_of(&release.version)).or_default().push(release);
    }
    let mut out = Vec::new();
    for (_, mut list) in per_major {
        mark_newest(&mut list);
        out.extend(list);
    }
    if out.is_empty() {
        return Err(tr!("Kein PostgreSQL-Paket für Windows gefunden.", "No PostgreSQL package for Windows found."));
    }
    Ok(out)
}

fn major_of(version: &str) -> String {
    version.split('.').next().unwrap_or(version).to_string()
}

fn postgresql_release(agent: &ureq::Agent, version: &str) -> Option<Release> {
    let mut best: Option<Release> = None;
    for build in 1..=8 {
        let file = format!("postgresql-{version}-{build}-windows-x64-binaries.zip");
        let url = format!("https://get.enterprisedb.com/postgresql/{file}");
        let Ok(response) = agent.head(&url).call() else { break };
        best = Some(Release {
            product: Product::Postgresql,
            version: version.to_string(),
            label: None,
            size: response.header("Content-Length").and_then(|s| s.parse().ok()),
            url,
            file,
            sha256: None,
            sha256_url: None,
            current: false,
        });
    }
    best
}

fn adminer(agent: &ureq::Agent) -> Result<Vec<Release>, String> {
    let list: Vec<GithubRelease> = get_json(
        agent,
        "https://api.github.com/repos/vrana/adminer/releases?per_page=40",
    )?;
    let mut out: Vec<Release> = list
        .into_iter()
        .filter(|r| !r.prerelease && !r.draft)
        .filter_map(|r| {
            let version = r.tag_name.trim_start_matches('v').to_string();
            // Anvil's login wrapper needs the namespaced class of Adminer 5 and later
            if version_key(&version).first() < Some(&5) {
                return None;
            }
            let name = format!("adminer-{version}.php");
            let asset = r.assets.into_iter().find(|a| a.name == name)?;
            Some(Release {
                product: Product::Adminer,
                label: None,
                url: asset.browser_download_url,
                file: name,
                size: asset.size,
                sha256: asset
                    .digest
                    .and_then(|d| d.strip_prefix("sha256:").map(str::to_lowercase)),
                sha256_url: None,
                current: false,
                version,
            })
        })
        .collect();
    mark_newest(&mut out);
    Ok(out)
}

#[derive(Deserialize)]
struct NodeVersion {
    version: String,
    lts: serde_json::Value,
    files: Vec<String>,
}

/// How many versions are offered per Node.js major version
const NODE_PER_MAJOR: usize = 10;

/// Even major versions become LTS; odd ones are only offered while they are the newest.
fn node(agent: &ureq::Agent) -> Result<Vec<Release>, String> {
    let list: Vec<NodeVersion> = get_json(agent, "https://nodejs.org/dist/index.json")?;
    let stable: Vec<NodeVersion> = list
        .into_iter()
        .filter(|v| !v.version.contains('-') && v.files.iter().any(|f| f == "win-x64-zip"))
        .collect();
    let newest = stable
        .iter()
        .filter_map(|v| version_key(&v.version).first().copied())
        .max()
        .unwrap_or(0);
    let mut per_major: HashMap<u64, Vec<Release>> = HashMap::new();
    for v in stable {
        let version = v.version.trim_start_matches('v').to_string();
        let Some(&major) = version_key(&version).first() else { continue };
        if major < 18 || (major % 2 == 1 && major != newest) {
            continue;
        }
        let entry = per_major.entry(major).or_default();
        if entry.len() >= NODE_PER_MAJOR {
            continue;
        }
        let file = format!("node-v{version}-win-x64.zip");
        entry.push(Release {
            product: Product::Node,
            label: (!v.lts.is_boolean()).then(|| "LTS".to_string()),
            url: format!("https://nodejs.org/dist/v{version}/{file}"),
            sha256_url: Some(format!("https://nodejs.org/dist/v{version}/SHASUMS256.txt")),
            file,
            size: None,
            sha256: None,
            current: false,
            version,
        });
    }
    let mut out = Vec::new();
    for (_, mut list) in per_major {
        mark_newest(&mut list);
        out.extend(list);
    }
    if out.is_empty() {
        return Err(tr!("Keine Node.js-Version für Windows gefunden.", "No Node.js version for Windows found."));
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

pub fn get_text(agent: &ureq::Agent, url: &str) -> Result<String, String> {
    ensure_online()?;
    agent
        .get(url)
        .call()
        .map_err(|e| describe(url, e))?
        .into_string()
        .map_err(|e| e.to_string())
}

fn get_json<T: DeserializeOwned>(agent: &ureq::Agent, url: &str) -> Result<T, String> {
    ensure_online()?;
    agent
        .get(url)
        .call()
        .map_err(|e| describe(url, e))?
        .into_json()
        .map_err(|e| tr!("Unerwartete Antwort von {url}: {e}", "Unexpected response from {url}: {e}"))
}

pub fn describe(url: &str, error: ureq::Error) -> String {
    match error {
        ureq::Error::Status(code, _) => tr!("{url} antwortet mit HTTP {code}", "{url} responded with HTTP {code}"),
        ureq::Error::Transport(t) => tr!("{url} nicht erreichbar ({t})", "{url} is unreachable ({t})"),
    }
}

/// "25.02MB" -> bytes
fn parse_size(text: &str) -> Option<u64> {
    let text = text.trim();
    let split = text.find(|c: char| c.is_ascii_alphabetic())?;
    let (number, unit) = text.split_at(split);
    let value: f64 = number.trim().parse().ok()?;
    let factor = match unit.trim().to_uppercase().as_str() {
        "K" | "KB" => 1024.0,
        "M" | "MB" => 1024.0 * 1024.0,
        "G" | "GB" => 1024.0 * 1024.0 * 1024.0,
        _ => 1.0,
    };
    Some((value * factor) as u64)
}

/// Marks the highest version in the list as current
fn mark_newest(list: &mut [Release]) {
    if let Some(newest) = list.iter_mut().max_by_key(|r| version_key(&r.version)) {
        newest.current = true;
    }
}

pub fn version_key(s: &str) -> Vec<u64> {
    s.split(|c: char| !c.is_ascii_digit())
        .filter(|p| !p.is_empty())
        .filter_map(|p| p.parse().ok())
        .collect()
}

#[cfg(test)]
mod tests {
    /// Queries the real sources: `cargo test catalog_live -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn catalog_live() {
        let catalog = super::fetch_all();
        for r in &catalog.releases {
            println!(
                "{:<10} {:<10} {:<14} {:>6} MB  sha:{} cur:{}  {}",
                r.product.key(),
                r.version,
                r.label.clone().unwrap_or_default(),
                r.size.unwrap_or(0) / 1_048_576,
                r.sha256.is_some() || r.sha256_url.is_some(),
                r.current,
                r.url
            );
        }
        println!("Errors: {:?}", catalog.errors);
        assert!(catalog.errors.is_empty());
    }
}

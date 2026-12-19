//! Projects: every folder in `www/` is a site of its own under `name.localhost`
//! (see the `VirtualDocumentRoot` in httpd.conf.tpl).

use std::fs;
use std::time::UNIX_EPOCH;

use serde::Serialize;

use crate::paths::Paths;

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub name: String,
    /// The folder name works as a host name. Otherwise, e.g. with dots or
    /// spaces, the folder is only reachable under localhost/<name>.
    pub valid: bool,
    /// Last change of the folder or its index file, in seconds
    pub modified: Option<u64>,
    /// Has an index.php or index.html
    pub has_index: bool,
}

/// Valid host name label: letters, digits and hyphens, not at the start or end.
pub fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 63
        && !name.starts_with('-')
        && !name.ends_with('-')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

pub fn list(paths: &Paths) -> Vec<Project> {
    let mut projects: Vec<Project> = fs::read_dir(&paths.www)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with('.') {
                return None;
            }
            let dir = e.path();
            let index = ["index.php", "index.html", "public/index.php"]
                .iter()
                .map(|f| dir.join(f))
                .find(|p| p.is_file());
            let modified = index
                .as_ref()
                .and_then(|p| p.metadata().ok())
                .or_else(|| e.metadata().ok())
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs());
            Some(Project {
                valid: valid_name(&name),
                has_index: index.is_some(),
                modified,
                name,
            })
        })
        .collect();
    projects.sort_by_key(|p| p.name.to_lowercase());
    projects
}

/// Host names of all projects that work as `name.localhost`, lowercase
pub fn host_names(paths: &Paths) -> Vec<String> {
    let mut names: Vec<String> = list(paths)
        .into_iter()
        .filter(|p| p.valid)
        .map(|p| format!("{}.localhost", p.name.to_lowercase()))
        .collect();
    names.dedup();
    names
}

/// Creates `www/<name>/` with a small start page.
pub fn create(paths: &Paths, name: &str) -> Result<(), String> {
    let name = name.trim();
    if !valid_name(name) {
        return Err(
            tr!("Der Name darf nur Buchstaben, Ziffern und Bindestriche enthalten (nicht am Anfang oder Ende).", "The name may only contain letters, digits and hyphens (no hyphen at the start or end)."),
        );
    }
    let dir = paths.www.join(name);
    if dir.exists() {
        return Err(tr!("www/{name} gibt es schon.", "www/{name} already exists."));
    }
    fs::create_dir_all(&dir).map_err(|e| format!("www/{name}: {e}"))?;
    let page = format!(
        "<?php\n// {name}.localhost – created by Anvil\n?><!doctype html>\n<html lang=\"en\">\n<meta charset=\"utf-8\">\n<title>{name}</title>\n<h1>{name}</h1>\n<p>PHP <?= PHP_VERSION ?> · <?= date('Y-m-d H:i') ?></p>\n</html>\n"
    );
    fs::write(dir.join("index.php"), page).map_err(|e| e.to_string())
}

/// Folder of a project, if the name points to an existing folder in www/
pub fn dir(paths: &Paths, name: &str) -> Result<std::path::PathBuf, String> {
    if name.is_empty() || name.contains(['/', '\\']) || name.contains("..") {
        return Err(tr!("Ungültiger Projektname.", "Invalid project name."));
    }
    let dir = paths.www.join(name);
    if !dir.is_dir() {
        return Err(tr!("www/{name} gibt es nicht.", "www/{name} does not exist."));
    }
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::valid_name;

    #[test]
    fn checks_host_names() {
        assert!(valid_name("shop"));
        assert!(valid_name("my-shop2"));
        assert!(!valid_name("-shop"));
        assert!(!valid_name("shop.test"));
        assert!(!valid_name("my shop"));
        assert!(!valid_name(""));
    }
}

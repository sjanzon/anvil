//! HTTPS for localhost and *.localhost with a local certificate authority.
//!
//! Anvil creates its own CA once (etc/ssl/anvil-ca.*). Windows trusts it after
//! `certutil -user -addstore Root`, which only affects the current user and
//! needs no admin rights; Windows asks for confirmation once.
//! The server certificate is issued again whenever the projects in www/ change,
//! because browsers don't accept a wildcard directly below `localhost`.

use std::fs;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;

use rcgen::{
    BasicConstraints, CertificateParams, DistinguishedName, DnType, ExtendedKeyUsagePurpose,
    IsCa, Issuer, KeyPair, KeyUsagePurpose, SerialNumber,
};
use serde::Serialize;
use time::{Duration, OffsetDateTime};

use crate::paths::{Paths, slash};
use crate::services::CREATE_NO_WINDOW;

const CA_NAME: &str = "Anvil Local CA";
/// Renew the server certificate this many days before it expires
const RENEW_DAYS: i64 = 30;

fn dir(paths: &Paths) -> PathBuf {
    paths.etc.join("ssl")
}

struct Files {
    ca_cert: PathBuf,
    ca_key: PathBuf,
    ca_serial: PathBuf,
    cert: PathBuf,
    key: PathBuf,
    /// What the server certificate was issued for: CA serial, expiry and names
    stamp: PathBuf,
}

fn files(paths: &Paths) -> Files {
    let d = dir(paths);
    Files {
        ca_cert: d.join("anvil-ca.crt"),
        ca_key: d.join("anvil-ca.key"),
        ca_serial: d.join("anvil-ca.serial"),
        cert: d.join("localhost.crt"),
        key: d.join("localhost.key"),
        stamp: d.join("localhost.names"),
    }
}

pub struct ServerCert {
    pub cert: PathBuf,
    pub key: PathBuf,
}

/// Random serial number as hex, positive (top bit cleared)
fn random_serial() -> Vec<u8> {
    let hex = crate::settings::random_hex(32);
    let mut bytes: Vec<u8> = (0..16)
        .map(|i| u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).unwrap_or(0))
        .collect();
    bytes[0] &= 0x7f;
    bytes[0] |= 0x10;
    bytes
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn err(context: String) -> impl Fn(rcgen::Error) -> String {
    move |e| format!("{context}: {e}")
}

/// Creates the CA if it doesn't exist yet. Returns its serial number (hex).
fn ensure_ca(paths: &Paths) -> Result<String, String> {
    let f = files(paths);
    if f.ca_cert.is_file() && f.ca_key.is_file() {
        if let Ok(serial) = fs::read_to_string(&f.ca_serial) {
            return Ok(serial.trim().to_string());
        }
    }
    fs::create_dir_all(dir(paths)).map_err(|e| e.to_string())?;

    let serial = random_serial();
    let mut params = CertificateParams::new(Vec::<String>::new()).map_err(err("CA".into()))?;
    let mut dn = DistinguishedName::new();
    dn.push(DnType::CommonName, CA_NAME);
    dn.push(DnType::OrganizationName, "Anvil");
    params.distinguished_name = dn;
    params.is_ca = IsCa::Ca(BasicConstraints::Constrained(0));
    params.key_usages = vec![
        KeyUsagePurpose::KeyCertSign,
        KeyUsagePurpose::CrlSign,
        KeyUsagePurpose::DigitalSignature,
    ];
    params.serial_number = Some(SerialNumber::from(serial.clone()));
    let now = OffsetDateTime::now_utc();
    params.not_before = now - Duration::days(1);
    params.not_after = now + Duration::days(3650);

    let key = KeyPair::generate().map_err(err(tr!("CA-Schlüssel", "CA key")))?;
    let cert = params.self_signed(&key).map_err(err("CA".into()))?;
    fs::write(&f.ca_key, key.serialize_pem()).map_err(|e| e.to_string())?;
    fs::write(&f.ca_cert, cert.pem()).map_err(|e| e.to_string())?;
    fs::write(&f.ca_serial, hex(&serial)).map_err(|e| e.to_string())?;
    // A new CA invalidates the old server certificate
    let _ = fs::remove_file(&f.stamp);
    Ok(hex(&serial))
}

/// All names the server certificate covers
fn names(paths: &Paths) -> Vec<String> {
    let mut names = vec!["localhost".to_string(), "*.localhost".to_string()];
    names.extend(crate::projects::host_names(paths));
    names.push("127.0.0.1".into());
    names.push("::1".into());
    names
}

/// Issues the server certificate for localhost and all projects, if needed.
pub fn ensure_server_cert(paths: &Paths) -> Result<ServerCert, String> {
    let ca_serial = ensure_ca(paths)?;
    let f = files(paths);
    let names = names(paths);
    let now = OffsetDateTime::now_utc();

    // Stamp: "<ca serial>\n<expires unix>\n<name>\n<name>…"
    let current = fs::read_to_string(&f.stamp).ok().and_then(|text| {
        let mut lines = text.lines();
        let serial = lines.next()?.to_string();
        let expires: i64 = lines.next()?.parse().ok()?;
        let list: Vec<String> = lines.map(str::to_string).collect();
        Some((serial, expires, list))
    });
    let fresh = current.is_some_and(|(serial, expires, list)| {
        serial == ca_serial
            && expires - now.unix_timestamp() > RENEW_DAYS * 86_400
            && list == names
    });
    if fresh && f.cert.is_file() && f.key.is_file() {
        return Ok(ServerCert {
            cert: f.cert,
            key: f.key,
        });
    }

    let ca_key_pem = fs::read_to_string(&f.ca_key).map_err(|e| e.to_string())?;
    let ca_cert_pem = fs::read_to_string(&f.ca_cert).map_err(|e| e.to_string())?;
    let ca_key = KeyPair::from_pem(&ca_key_pem).map_err(err(tr!("CA-Schlüssel", "CA key")))?;
    let issuer = Issuer::from_ca_cert_pem(&ca_cert_pem, ca_key).map_err(err("CA".into()))?;

    let mut params = CertificateParams::new(names.clone()).map_err(err(tr!("Zertifikat", "Certificate")))?;
    let mut dn = DistinguishedName::new();
    dn.push(DnType::CommonName, "localhost");
    dn.push(DnType::OrganizationName, "Anvil");
    params.distinguished_name = dn;
    params.is_ca = IsCa::ExplicitNoCa;
    params.key_usages = vec![KeyUsagePurpose::DigitalSignature];
    params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
    params.use_authority_key_identifier_extension = true;
    params.serial_number = Some(SerialNumber::from(random_serial()));
    let expires = now + Duration::days(397);
    params.not_before = now - Duration::days(1);
    params.not_after = expires;

    let key = KeyPair::generate().map_err(err(tr!("Schlüssel", "Key")))?;
    let cert = params.signed_by(&key, &issuer).map_err(err(tr!("Zertifikat", "Certificate")))?;
    fs::write(&f.key, key.serialize_pem()).map_err(|e| e.to_string())?;
    fs::write(&f.cert, cert.pem()).map_err(|e| e.to_string())?;
    let mut stamp = vec![ca_serial, expires.unix_timestamp().to_string()];
    stamp.extend(names);
    fs::write(&f.stamp, stamp.join("\n")).map_err(|e| e.to_string())?;

    Ok(ServerCert {
        cert: f.cert,
        key: f.key,
    })
}

/// The HTTPS part of httpd.conf: the same two virtual hosts as for HTTP
pub fn apache_block(paths: &Paths, port: u16, cert: &ServerCert) -> String {
    let root = slash(&paths.root);
    let ssl = format!(
        "    SSLEngine on\n    SSLCertificateFile \"{}\"\n    SSLCertificateKeyFile \"{}\"",
        slash(&cert.cert),
        slash(&cert.key)
    );
    [
        format!("Listen {port}"),
        format!("SSLSessionCache \"shmcb:{root}/tmp/ssl_scache(512000)\""),
        "SSLProtocol -all +TLSv1.2 +TLSv1.3".into(),
        String::new(),
        format!("<VirtualHost *:{port}>"),
        "    ServerName localhost".into(),
        format!("    DocumentRoot \"{root}/www\""),
        ssl.clone(),
        "</VirtualHost>".into(),
        String::new(),
        format!("<VirtualHost *:{port}>"),
        "    ServerName sites.localhost".into(),
        "    ServerAlias *.localhost".into(),
        format!("    VirtualDocumentRoot \"{root}/www/%1\""),
        ssl,
        "</VirtualHost>".into(),
    ]
    .join("\n")
}

// ---------------------------------------------------------------------------
// Windows certificate store
// ---------------------------------------------------------------------------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TlsStatus {
    /// The CA has been created
    pub ca: bool,
    /// Windows trusts the CA (current user)
    pub trusted: bool,
    /// Names in the current server certificate
    pub names: Vec<String>,
    pub ca_file: String,
}

fn certutil(args: &[&str]) -> Result<std::process::Output, String> {
    Command::new("certutil")
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("certutil: {e}"))
}

fn serial(paths: &Paths) -> Option<String> {
    let f = files(paths);
    if !f.ca_cert.is_file() {
        return None;
    }
    fs::read_to_string(f.ca_serial)
        .ok()
        .map(|s| s.trim().to_string())
}

pub fn status(paths: &Paths) -> TlsStatus {
    let serial = serial(paths);
    let trusted = serial.as_ref().is_some_and(|s| {
        certutil(&["-user", "-store", "Root", s]).is_ok_and(|o| o.status.success())
    });
    let names = fs::read_to_string(files(paths).stamp)
        .map(|t| t.lines().skip(2).map(str::to_string).collect())
        .unwrap_or_default();
    TlsStatus {
        ca: serial.is_some(),
        trusted,
        names,
        ca_file: slash(&files(paths).ca_cert),
    }
}

/// Adds the CA to the current user's trusted root certificates.
/// Windows shows a security prompt; blocks until it is answered.
pub fn trust(paths: &Paths) -> Result<(), String> {
    ensure_ca(paths)?;
    let file = files(paths).ca_cert;
    let out = certutil(&["-user", "-addstore", "Root", &file.to_string_lossy()])?;
    if out.status.success() {
        Ok(())
    } else {
        Err(tr!("Das Zertifikat wurde nicht hinzugefügt. Wurde die Windows-Abfrage abgelehnt?", "The certificate was not added. Was the Windows prompt declined?"))
    }
}

/// Removes the CA from the trusted root certificates again.
pub fn untrust(paths: &Paths) -> Result<(), String> {
    let Some(serial) = serial(paths) else {
        return Ok(());
    };
    let out = certutil(&["-user", "-delstore", "Root", &serial])?;
    if out.status.success() {
        Ok(())
    } else {
        Err(tr!("Das Zertifikat konnte nicht entfernt werden. Wurde die Windows-Abfrage abgelehnt?", "The certificate could not be removed. Was the Windows prompt declined?"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn issues_ca_and_server_certificate() {
        let tmp = std::env::temp_dir().join(format!("anvil-tls-{}", std::process::id()));
        let paths = Paths::from_root(tmp.clone());
        paths.ensure().unwrap();
        fs::create_dir_all(paths.www.join("shop")).unwrap();

        let first = ensure_server_cert(&paths).unwrap();
        let pem = fs::read_to_string(&first.cert).unwrap();
        assert!(pem.contains("BEGIN CERTIFICATE"));
        let stamp = fs::read_to_string(files(&paths).stamp).unwrap();
        assert!(stamp.contains("shop.localhost"));

        // Unchanged projects: the certificate stays
        ensure_server_cert(&paths).unwrap();
        assert_eq!(pem, fs::read_to_string(&first.cert).unwrap());

        // New project: issued again
        fs::create_dir_all(paths.www.join("blog")).unwrap();
        ensure_server_cert(&paths).unwrap();
        assert_ne!(pem, fs::read_to_string(&first.cert).unwrap());

        let block = apache_block(&paths, 443, &first);
        assert!(block.contains("Listen 443") && block.contains("SSLEngine on"));
        let _ = fs::remove_dir_all(tmp);
    }
}

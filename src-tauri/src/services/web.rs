//! The few files Soulgem fetches itself: programs from GitHub, pictures from
//! YouTube, and Soulgem's own updates. Every address is checked against a short
//! list first, also when a server sends us on.
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Read, Write},
    path::Path,
    sync::LazyLock,
    time::Duration,
};
use tauri::Url;
use ureq::{
    Agent,
    tls::{RootCerts, TlsConfig, TlsProvider},
};

/// GitHub sends every download on to one of its own file servers.
const HOSTS: [&str; 5] = [
    "github.com",
    "api.github.com",
    "release-assets.githubusercontent.com",
    "objects.githubusercontent.com",
    "i.ytimg.com",
];

#[derive(Debug, thiserror::Error)]
pub enum Trouble {
    #[error("No connection")]
    Offline,
    #[error("The file isn't there")]
    Missing,
    /// It isn't what it should be, or far too large.
    #[error("The file is damaged")]
    Damaged,
    #[error("Stopped")]
    Stopped,
    #[error("An address that isn't allowed")]
    Refused,
    #[error("{0}")]
    Disk(#[from] io::Error),
}

static AGENT: LazyLock<Agent> = LazyLock::new(|| {
    Agent::config_builder()
        .http_status_as_error(false)
        .max_redirects(0)
        .max_redirects_will_error(false)
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_per_read(Some(Duration::from_secs(20)))
        .user_agent("DesktopMusicPlayer/0.1")
        .tls_config(
            TlsConfig::builder()
                .provider(TlsProvider::NativeTls)
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .into()
});

fn trusted(url: &Url) -> bool {
    // Tests have a server on this computer. Finished builds never do.
    #[cfg(any(test, debug_assertions))]
    if url.scheme() == "http" && url.host_str() == Some("127.0.0.1") {
        return true;
    }
    url.scheme() == "https"
        && url.port().is_none()
        && url.username().is_empty()
        && url.host_str().is_some_and(|host| HOSTS.contains(&host))
}

/// Read a file from one of the known servers. `take` gets every piece, along
/// with the size of the whole, or 0 if the server doesn't say.
pub fn fetch(
    address: &str,
    limit: u64,
    stopped: &dyn Fn() -> bool,
    mut take: impl FnMut(&[u8], u64) -> io::Result<()>,
) -> Result<(), Trouble> {
    let failed = |error: &dyn std::fmt::Display, trouble| {
        tracing::warn!(%error, address, "Can't fetch this file");
        trouble
    };
    let mut url = Url::parse(address).map_err(|e| failed(&e, Trouble::Refused))?;
    for _ in 0..6 {
        if !trusted(&url) {
            return Err(failed(&"An unknown server", Trouble::Refused));
        }
        let mut answer = AGENT
            .get(url.as_str())
            .call()
            .map_err(|e| failed(&e, Trouble::Offline))?;
        if stopped() {
            return Err(Trouble::Stopped);
        }
        let next = answer
            .headers()
            .get("location")
            .and_then(|to| url.join(to.to_str().ok()?).ok());
        match (answer.status().as_u16(), next) {
            (200, _) => {}
            (301 | 302 | 303 | 307 | 308, Some(next)) => {
                url = next;
                continue;
            }
            (404, _) => return Err(Trouble::Missing),
            (status, _) => return Err(failed(&status, Trouble::Offline)),
        }
        let body = answer.body_mut();
        let total = body.content_length().unwrap_or(0);
        let mut done = 0;
        let mut pipe = body.as_reader();
        let mut bytes = vec![0; 128 * 1024];
        while total <= limit && done <= limit {
            let n = pipe
                .read(&mut bytes)
                .map_err(|e| failed(&e, Trouble::Offline))?;
            if stopped() {
                return Err(Trouble::Stopped);
            }
            if n == 0 {
                return Ok(());
            }
            done += n as u64;
            if done <= limit {
                take(&bytes[..n], total)?;
            }
        }
        return Err(failed(&"Too large", Trouble::Damaged));
    }
    Err(failed(&"Sent on too many times", Trouble::Refused))
}

/// Read something short, such as a list of checksums.
pub fn read(address: &str, limit: u64, stopped: &dyn Fn() -> bool) -> Result<Vec<u8>, Trouble> {
    let mut all = Vec::new();
    fetch(address, limit, stopped, |bytes, _| {
        all.extend(bytes);
        Ok(())
    })?;
    Ok(all)
}

/// Save a file that must have this SHA-256. Nothing is left at `target` if
/// anything goes wrong. `step` hears how much is there, and of how much.
pub fn save(
    address: &str,
    limit: u64,
    sha256: &str,
    target: &Path,
    stopped: &dyn Fn() -> bool,
    mut step: impl FnMut(u64, u64),
) -> Result<(), Trouble> {
    let mut file = fs::File::create(target)?;
    let mut hash = Sha256::new();
    let mut done = 0;
    let got = fetch(address, limit, stopped, |bytes, total| {
        file.write_all(bytes)?;
        hash.update(bytes);
        done += bytes.len() as u64;
        step(done, total);
        Ok(())
    })
    .and_then(|()| Ok(file.sync_all()?))
    .and_then(|()| {
        if hex(&hash.finalize()).eq_ignore_ascii_case(sha256) {
            return Ok(());
        }
        tracing::warn!(address, "The checksum is wrong");
        Err(Trouble::Damaged)
    });
    drop(file);
    if got.is_err() {
        let _ = fs::remove_file(target);
    }
    got
}

/// The SHA-256 of a file, in small letters.
pub fn checksum(path: &Path) -> io::Result<String> {
    let mut file = fs::File::open(path)?;
    let mut hash = Sha256::new();
    let mut bytes = vec![0; 256 * 1024];
    loop {
        match file.read(&mut bytes)? {
            0 => return Ok(hex(&hash.finalize())),
            n => hash.update(&bytes[..n]),
        }
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_only_come_from_known_servers() {
        for (address, fine) in [
            ("https://github.com/yt-dlp/yt-dlp/releases", true),
            ("https://api.github.com/repos/a/b/releases/latest", true),
            ("https://release-assets.githubusercontent.com/a?b=c", true),
            ("https://i.ytimg.com/vi/x/hqdefault.jpg", true),
            ("http://github.com/yt-dlp", false),
            ("https://github.com.example.com/", false),
            ("https://github.com:8443/", false),
            ("https://github.com@example.com/", false),
            ("https://gist.github.com/", false),
            ("https://127.0.0.1/", false),
            ("http://localhost/", false),
            ("file:///C:/a.exe", false),
        ] {
            assert_eq!(trusted(&Url::parse(address).unwrap()), fine, "{address}");
        }
    }
}

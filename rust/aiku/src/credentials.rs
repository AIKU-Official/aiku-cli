//! The signed-in member's tokens, in `<config dir>/aiku/credentials.json` (contract
//! section 3). The MCP server's stdio mode reads the same file, so its shape is fixed.

use std::path::{Path, PathBuf};

use chrono::{DateTime, Duration, SecondsFormat, Utc};
use serde::{Deserialize, Serialize};

use crate::error::Failure;
use crate::paths;

/// Refresh when the access token has less than this left.
pub const REFRESH_MARGIN_SECS: i64 = 60;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredMember {
    pub id: String,
    pub name: String,
    pub level: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Credentials {
    pub base_url: String,
    pub access_token: String,
    pub refresh_token: String,
    /// RFC 3339.
    pub expires_at: String,
    pub member: StoredMember,
}

impl Credentials {
    pub fn expires_at_from_now(expires_in: i64) -> String {
        (Utc::now() + Duration::seconds(expires_in)).to_rfc3339_opts(SecondsFormat::Secs, true)
    }

    /// When the access token runs out, or none when the time cannot be read.
    fn expires(&self) -> Option<DateTime<Utc>> {
        let at = DateTime::parse_from_rfc3339(&self.expires_at).ok()?;
        Some(at.with_timezone(&Utc))
    }

    /// True when the access token has under a minute left, or its time cannot be read.
    pub fn needs_refresh(&self) -> bool {
        self.needs_refresh_at(Utc::now())
    }

    pub fn needs_refresh_at(&self, now: DateTime<Utc>) -> bool {
        match self.expires() {
            Some(at) => at - now < Duration::seconds(REFRESH_MARGIN_SECS),
            None => true,
        }
    }

    /// Whether this pair was issued before the other, told by when the two run out.
    pub fn older_than(&self, other: &Credentials) -> bool {
        self.expires() < other.expires()
    }
}

/// The file, or none when it is missing. A file that cannot be read counts as missing:
/// the way out is the same, `aiku login`.
pub fn load() -> Option<Credentials> {
    load_from(&paths::credentials_file()?)
}

pub fn load_from(path: &Path) -> Option<Credentials> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn save(credentials: &Credentials) -> Result<PathBuf, Failure> {
    let path = paths::credentials_file()
        .ok_or_else(|| Failure::local("설정 디렉터리를 찾을 수 없습니다."))?;
    save_to(&path, credentials)?;
    Ok(path)
}

pub fn save_to(path: &Path, credentials: &Credentials) -> Result<(), Failure> {
    let mut text = serde_json::to_string_pretty(credentials).map_err(Failure::local)?;
    text.push('\n');
    paths::write_atomic(path, text.as_bytes(), true).map_err(Failure::local)
}

/// Removes the file; true when there was one.
pub fn delete() -> Result<bool, Failure> {
    let Some(path) = paths::credentials_file() else {
        return Ok(false);
    };
    match std::fs::remove_file(&path) {
        Ok(()) => Ok(true),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(err) => Err(Failure::local(err)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(expires_at: &str) -> Credentials {
        Credentials {
            base_url: "https://aiku.kr".into(),
            access_token: "a".into(),
            refresh_token: "r".into(),
            expires_at: expires_at.into(),
            member: StoredMember {
                id: "m-1".into(),
                name: "홍길동".into(),
                level: "general".into(),
            },
        }
    }

    #[test]
    fn refreshes_under_a_minute_before_expiry() {
        let now = DateTime::parse_from_rfc3339("2026-12-21T10:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        assert!(!sample("2026-12-21T10:05:00Z").needs_refresh_at(now));
        assert!(sample("2026-12-21T10:00:59Z").needs_refresh_at(now));
        assert!(sample("2026-12-21T09:00:00Z").needs_refresh_at(now));
        assert!(sample("not a time").needs_refresh_at(now));
    }

    #[test]
    fn tells_the_older_pair_by_its_expiry() {
        let old = sample("2026-12-21T10:00:00Z");
        let new = sample("2026-12-21T20:00:00+09:00");
        assert!(old.older_than(&new) && !new.older_than(&old));
        assert!(!old.older_than(&old));
        assert!(sample("not a time").older_than(&old));
    }

    #[test]
    fn saves_and_loads_with_private_mode() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("aiku").join("credentials.json");
        let creds = sample("2026-12-21T10:05:00Z");
        save_to(&path, &creds).unwrap();
        assert_eq!(load_from(&path), Some(creds));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
    }

    #[test]
    fn keeps_the_contract_field_names() {
        let value = serde_json::to_value(sample("2026-12-21T10:05:00Z")).unwrap();
        let keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            keys,
            [
                "base_url",
                "access_token",
                "refresh_token",
                "expires_at",
                "member"
            ]
        );
    }
}

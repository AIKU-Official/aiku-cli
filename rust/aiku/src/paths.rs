//! Where things live: the gateway's address, the credentials file and the catalog cache.

use std::path::PathBuf;

pub const DEFAULT_BASE_URL: &str = "https://aiku.kr";

/// `AIKU_URL`, or https://aiku.kr. Without a trailing slash.
pub fn base_url() -> String {
    std::env::var("AIKU_URL")
        .ok()
        .map(|url| url.trim().trim_end_matches('/').to_string())
        .filter(|url| !url.is_empty())
        .unwrap_or_else(|| DEFAULT_BASE_URL.to_string())
}

/// `<config dir>/aiku`, which the MCP server's stdio mode reads too: `~/Library/Application
/// Support` on macOS, `$XDG_CONFIG_HOME` or `~/.config` on Linux, `%APPDATA%` on Windows.
/// `AIKU_CONFIG_DIR` replaces the whole path (tests use it).
pub fn config_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("AIKU_CONFIG_DIR").filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    dirs::config_dir().map(|dir| dir.join("aiku"))
}

/// `<cache dir>/aiku`; `AIKU_CACHE_DIR` replaces it.
pub fn cache_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("AIKU_CACHE_DIR").filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    dirs::cache_dir().map(|dir| dir.join("aiku"))
}

pub fn credentials_file() -> Option<PathBuf> {
    config_dir().map(|dir| dir.join("credentials.json"))
}

pub fn catalog_file() -> Option<PathBuf> {
    cache_dir().map(|dir| dir.join("catalog.json"))
}

/// Writes a file through a temporary sibling and a rename, so a reader never sees half of
/// it. On Unix the file is created with mode 0600 when `private` is set.
pub fn write_atomic(path: &std::path::Path, bytes: &[u8], private: bool) -> std::io::Result<()> {
    use std::io::Write;

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension(format!("tmp{}", std::process::id()));
    {
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        if private {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        #[cfg(not(unix))]
        let _ = private;
        let mut file = options.open(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }
    #[cfg(unix)]
    if private {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))?;
    }
    std::fs::rename(&tmp, path)
}

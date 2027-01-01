//! System and explicitly configured binaries never use this updater.
//! Everything here lives in Zed's per-extension work directory.
mod archive;

use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use zed_extension_api::{
    self as zed, serde_json, Architecture, DownloadedFileType, LanguageServerId,
    LanguageServerInstallationStatus as Status, Os, Result,
};

const DAY: u64 = 86_400;
const RELEASES: &str = "https://api.github.com/repos/momota1029/yuami/releases?per_page=100";

fn target(platform: (Os, Architecture)) -> Result<&'static str> {
    match platform {
        (Os::Linux, Architecture::X8664) => Ok("x86_64-unknown-linux-gnu"),
        (Os::Mac, Architecture::X8664) => Ok("x86_64-apple-darwin"),
        (Os::Mac, Architecture::Aarch64) => Ok("aarch64-apple-darwin"),
        (Os::Windows, Architecture::X8664) => Ok("x86_64-pc-windows-msvc"),
        _ => Err("There is no Yuami release for this platform. Build yuami-lsp and set lsp.yulang.binary.path.".into()),
    }
}

// Match the CLI installers. GitHub's /latest endpoint excludes previews.
fn version(bytes: &[u8]) -> Result<String> {
    let releases: Vec<serde_json::Value> =
        serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    releases
        .iter()
        .filter(|r| r["draft"] == false)
        .filter_map(|r| r["tag_name"].as_str()?.strip_prefix('v'))
        .find(|v| {
            !v.starts_with("0.1.")
                && v.starts_with(|c: char| c.is_ascii_digit())
                && v.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b".-+".contains(&b))
        })
        .map(str::to_owned)
        .ok_or_else(|| "No published Yuami release".into())
}

struct Cached {
    version: String,
    path: PathBuf,
}

struct Cache<'a> {
    root: &'a Path,
    target: &'a str,
}

impl Cache<'_> {
    fn path(&self, hash: &str) -> PathBuf {
        let exe = if self.target.contains("windows") {
            ".exe"
        } else {
            ""
        };
        // Keep verified copies from before the rename usable offline.
        self.root.join(format!("yulang-lsp-{hash}{exe}"))
    }

    fn current(&self) -> Option<Cached> {
        let manifest = fs::read_to_string(self.root.join("active")).ok()?;
        let (version, hash) = manifest.split_once(' ')?;
        if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let path = self.path(hash);
        (archive::file_hash(&path).ok()? == hash).then(|| Cached {
            version: version.into(),
            path,
        })
    }

    // Keep downloads and staging files separate across concurrent Zed sessions.
    fn temporary(&self, name: &str) -> Result<PathBuf> {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_nanos();
        Ok(self.root.join(format!("{name}-{stamp}.tmp")))
    }

    fn install(
        &self,
        version: &str,
        bytes: &[u8],
        make_executable: impl FnOnce(&Path) -> Result<()>,
    ) -> Result<PathBuf> {
        let hash = archive::hash(bytes);
        let path = self.path(&hash);
        let temp = self.temporary("server")?;
        let result = fs::write(&temp, bytes)
            .map_err(|e| e.to_string())
            .and_then(|_| make_executable(&temp))
            .and_then(|_| fs::rename(&temp, &path).map_err(|e| e.to_string()));
        if let Err(error) = result {
            let _ = fs::remove_file(temp);
            return Err(error);
        }
        // Publish a new pointer only after the entire executable is ready.
        let pointer = self.temporary("active")?;
        if let Err(error) = fs::write(&pointer, format!("{version} {hash}"))
            .and_then(|_| fs::rename(&pointer, self.root.join("active")))
        {
            let _ = fs::remove_file(pointer);
            return Err(error.to_string());
        }
        Ok(path)
    }

    fn get(
        &self,
        now: u64,
        latest: impl FnOnce() -> Result<String>,
        download: impl FnOnce(&str) -> Result<Vec<u8>>,
        make_executable: impl FnOnce(&Path) -> Result<()>,
    ) -> Result<PathBuf> {
        fs::create_dir_all(self.root).map_err(|e| e.to_string())?;
        let cached = self.current();
        let checked = self.root.join("checked");
        if let Some(active) = &cached {
            let last = fs::read_to_string(&checked)
                .ok()
                .and_then(|s| s.parse::<u64>().ok());
            if last.is_some_and(|t| t <= now && now - t < DAY) {
                return Ok(active.path.clone());
            }
        }
        // Count failed attempts too. A fresh installation with no valid
        // server can retry immediately after reconnecting.
        let _ = fs::write(checked, now.to_string());
        let update = || {
            let release = latest()?;
            if let Some(current) = &cached {
                if current.version == release {
                    return Ok(current.path.clone());
                }
            }
            self.install(&release, &download(&release)?, make_executable)
        };
        match (update(), cached) {
            (Err(error), Some(old)) => {
                eprintln!("Yuami update failed ({error}), keeping {}", old.version);
                Ok(old.path)
            }
            (Ok(path), Some(old)) if path != old.path => {
                // May still be running on Windows. A cleanup error must
                // not prevent launching the verified new server.
                let _ = fs::remove_file(old.path);
                Ok(path)
            }
            (result, _) => result,
        }
    }
}

pub(super) fn installed_or_download(id: &LanguageServerId) -> Result<String> {
    let target = target(zed::current_platform())?;
    let dir = PathBuf::from(format!("servers-{target}"));
    let cache = Cache { root: &dir, target };
    let fetch = |url: &str| {
        let path = cache.temporary("download")?;
        let result = zed::download_file(
            url,
            path.to_str().unwrap(),
            DownloadedFileType::Uncompressed,
        )
        .and_then(|_| fs::read(&path).map_err(|e| e.to_string()));
        let _ = fs::remove_file(path);
        result
    };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_secs();
    let path = cache
        .get(
            now,
            || {
                zed::set_language_server_installation_status(id, &Status::CheckingForUpdate);
                version(&fetch(RELEASES)?)
            },
            |v| {
                zed::set_language_server_installation_status(id, &Status::Downloading);
                archive::download(v, target, |file| {
                    fetch(&format!(
                        "https://github.com/momota1029/yuami/releases/download/v{v}/{file}"
                    ))
                })
            },
            |path| {
                if !target.contains("windows") {
                    zed::make_file_executable(path.to_str().unwrap())?;
                }
                Ok(())
            },
        )
        .map_err(|e| {
            format!(
                "Cannot install yuami-lsp: {e}. Install it on PATH or set lsp.yulang.binary.path."
            )
        })?;
    Ok(path.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests;

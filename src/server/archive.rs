//! Validate the downloaded archive, then read only the server entry.
//! Never unpack arbitrary archive paths into the extension directory.
use flate2::read::GzDecoder;
use sha2::{Digest, Sha256};
use std::io::{self, Cursor, Read};
use zed_extension_api::Result;

const MAX_SERVER: u64 = 128 * 1024 * 1024;

pub(super) fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn read_server(reader: impl Read) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    reader
        .take(MAX_SERVER + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.is_empty() || bytes.len() as u64 > MAX_SERVER {
        return Err("Unexpected yulang-lsp size".into());
    }
    Ok(bytes)
}

fn extract(bytes: &[u8], path: &str, windows: bool) -> Result<Vec<u8>> {
    if windows {
        let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
        let file = zip.by_name(path).map_err(|e| e.to_string())?;
        return read_server(file);
    }
    let mut tar = tar::Archive::new(GzDecoder::new(bytes));
    for entry in tar.entries().map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        if entry.header().entry_type().is_file() && entry.path_bytes() == path.as_bytes() {
            return read_server(entry);
        }
    }
    Err(format!("Missing {path} in release"))
}

pub(super) fn download(
    version: &str,
    target: &str,
    mut fetch: impl FnMut(&str) -> Result<Vec<u8>>,
) -> Result<Vec<u8>> {
    let windows = target.contains("windows");
    let (suffix, exe) = if windows {
        ("zip", ".exe")
    } else {
        ("tar.gz", "")
    };
    let name = format!("yulang-{target}.{suffix}");
    let manifest = fetch("SHA256SUMS")?;
    let sums = std::str::from_utf8(&manifest).map_err(|e| e.to_string())?;
    let expected = sums
        .lines()
        .filter_map(|line| line.split_once("  "))
        .find_map(|(hash, file)| (file == name).then_some(hash))
        .ok_or_else(|| format!("Missing checksum for {name}"))?;
    let bytes = fetch(&name)?;
    if hash(&bytes) != expected {
        return Err(format!("Checksum mismatch for {name}"));
    }
    let path = format!("yulang-{version}-{target}/bin/yulang-lsp{exe}");
    extract(&bytes, &path, windows)
}

pub(super) fn file_hash(path: &std::path::Path) -> io::Result<String> {
    let mut file = std::fs::File::open(path)?;
    let mut state = Sha256::new();
    io::copy(&mut file, &mut state)?;
    Ok(format!("{:x}", state.finalize()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuse_an_unlisted_or_modified_archive_before_extraction() {
        for (sums, message) in [
            ("0000  unrelated.zip", "Missing checksum"),
            ("0000  yulang-test.tar.gz", "Checksum mismatch"),
        ] {
            let error = download("0.2.0", "test", |_| Ok(sums.as_bytes().to_vec())).unwrap_err();
            assert!(error.starts_with(message), "{error}");
        }
    }

    // Run against a local copy of a release before shipping the extension.
    #[test]
    #[ignore = "requires YULANG_RELEASE_DIR and YULANG_RELEASE_VERSION"]
    fn unpack_release_servers() {
        let root = std::path::PathBuf::from(std::env::var_os("YULANG_RELEASE_DIR").unwrap());
        let version = std::env::var("YULANG_RELEASE_VERSION").unwrap();
        for target in [
            "x86_64-pc-windows-msvc",
            "x86_64-unknown-linux-gnu",
            "x86_64-apple-darwin",
            "aarch64-apple-darwin",
        ] {
            let bytes = download(&version, target, |name| {
                std::fs::read(root.join(name)).map_err(|e| e.to_string())
            })
            .unwrap();
            assert!(bytes.len() > 1024);
            println!("{target} {}", hash(&bytes));
        }
    }
}

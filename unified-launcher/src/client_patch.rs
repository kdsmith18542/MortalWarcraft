//! MMO client patching: MortalUI addon pack, optional DBC patch MPQ, realmlist.
//!
//! The addon travels as a dependency-free pack so the launcher stays small:
//! `MWPK01\n` + u64-LE index length + index JSON + concatenated file bytes.
//! Index entries are `{path, size, sha256, offset}` where `path` is relative
//! (e.g. `MortalUI/MortalUI.toc`) and `offset` is relative to the blob start.

use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{bail, Context, Result};
use serde::Deserialize;
use sha2::{Digest, Sha256};

const MAGIC: &[u8] = b"MWPK01\n";
const ADDON_DIR: &str = "MortalUI";
const PATCH_MPQ: &str = "patch-M.MPQ";
const STATE_FILE: &str = ".mortal-version";

#[derive(Clone, Debug, Deserialize)]
struct PackEntry {
    path: String,
    size: u64,
    sha256: String,
    offset: u64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct MmoManifest {
    pub version: String,
    #[serde(default)]
    pub notes: String,
    pub addon_pack_url: String,
    pub addon_pack_sha256: String,
    pub addon_pack_size: u64,
    pub patch_url: Option<String>,
    pub patch_sha256: Option<String>,
    #[serde(default)]
    pub patch_size: Option<u64>,
    #[serde(default = "default_realmlist")]
    pub realmlist: String,
}

fn default_realmlist() -> String {
    "mortalwarcraft.cc".into()
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(15))
        .timeout_read(Duration::from_secs(120))
        .build()
}

pub fn fetch(manifest_url: &str) -> Result<MmoManifest> {
    let m: MmoManifest = agent()
        .get(manifest_url)
        .call()
        .with_context(|| format!("GET {manifest_url}"))?
        .into_json()
        .context("parse MMO patch manifest")?;
    if m.version.trim().is_empty() {
        bail!("manifest has no version");
    }
    if m.addon_pack_sha256.len() != 64 || m.addon_pack_size == 0 {
        bail!("manifest has a bad addon pack size/sha256");
    }
    if let Some(sha) = &m.patch_sha256 {
        if sha.len() != 64 {
            bail!("manifest has a bad patch sha256");
        }
    }
    Ok(m)
}

fn sha256_hex(data: &[u8]) -> String {
    hex::encode(Sha256::digest(data))
}

pub fn download(url: &str, expected_size: u64, expected_sha: &str) -> Result<Vec<u8>> {
    let mut buf = Vec::new();
    agent()
        .get(url)
        .call()
        .with_context(|| format!("GET {url}"))?
        .into_reader()
        .read_to_end(&mut buf)
        .context("download")?;
    if expected_size > 0 && buf.len() as u64 != expected_size {
        bail!("download size {}, expected {expected_size}", buf.len());
    }
    let sha = sha256_hex(&buf);
    if sha != expected_sha {
        bail!("download sha256 mismatch");
    }
    Ok(buf)
}

fn clean_relative(path: &str) -> Result<PathBuf> {
    let path = PathBuf::from(path.replace('\\', "/"));
    if path.as_os_str().is_empty() || path.is_absolute() {
        bail!("pack entry escapes the addon dir: {path:?}");
    }
    let mut clean = PathBuf::new();
    for part in path.components() {
        match part {
            std::path::Component::Normal(p) => clean.push(p),
            _ => bail!("pack entry escapes the addon dir"),
        }
    }
    if clean.as_os_str().is_empty() || !clean.starts_with(ADDON_DIR) {
        bail!("pack entry outside {ADDON_DIR}");
    }
    Ok(clean)
}

pub fn install_addon_pack(client_dir: &Path, bytes: &[u8], version: &str) -> Result<usize> {
    if bytes.len() < MAGIC.len() + 8 || &bytes[..MAGIC.len()] != MAGIC {
        bail!("not a MortalUI pack");
    }
    let mut len = [0u8; 8];
    len.copy_from_slice(&bytes[MAGIC.len()..MAGIC.len() + 8]);
    let index_len = u64::from_le_bytes(len) as usize;
    let base = MAGIC.len() + 8;
    let index: Vec<PackEntry> = serde_json::from_slice(
        bytes
            .get(base..base + index_len)
            .context("pack index out of range")?,
    )
    .context("parse pack index")?;
    let blobs = base + index_len;
    if index.is_empty() {
        bail!("pack has no files");
    }

    let addons = client_dir.join("Interface").join("AddOns");
    let target = addons.join(ADDON_DIR);
    if target.exists() {
        std::fs::remove_dir_all(&target).context("remove old MortalUI")?;
    }
    std::fs::create_dir_all(&addons).context("create AddOns dir")?;

    let mut count = 0;
    for entry in &index {
        let rel = clean_relative(&entry.path)?;
        let blob = bytes
            .get(blobs + entry.offset as usize..blobs + entry.offset as usize + entry.size as usize)
            .with_context(|| format!("pack blob out of range: {}", entry.path))?;
        if sha256_hex(blob) != entry.sha256 {
            bail!("pack file sha256 mismatch: {}", entry.path);
        }
        let dest = addons.join(&rel);
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent).context("create addon dir")?;
        }
        std::fs::write(&dest, blob).with_context(|| format!("write {}", dest.display()))?;
        count += 1;
    }
    std::fs::write(target.join(STATE_FILE), format!("{version}\n")).context("write patch state")?;
    Ok(count)
}

pub fn installed_version(client_dir: &Path) -> Option<String> {
    std::fs::read_to_string(
        client_dir
            .join("Interface")
            .join("AddOns")
            .join(ADDON_DIR)
            .join(STATE_FILE),
    )
    .ok()
    .map(|s| s.trim().to_string())
    .filter(|s| !s.is_empty())
}

pub fn install_patch_mpq(client_dir: &Path, bytes: &[u8]) -> Result<()> {
    let dest = client_dir.join("Data").join(PATCH_MPQ);
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).context("create Data dir")?;
    }
    std::fs::write(&dest, bytes).with_context(|| format!("write {}", dest.display()))?;
    Ok(())
}

fn sha256_file(path: &Path) -> Option<String> {
    use std::io::Read;
    let mut f = std::fs::File::open(path).ok()?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Some(hex::encode(hasher.finalize()))
}

pub fn status(client_dir: &Path, m: &MmoManifest) -> String {
    let addon = installed_version(client_dir);
    let patch = match (&m.patch_url, &m.patch_sha256) {
        (Some(_), Some(sha)) => {
            let path = client_dir.join("Data").join(PATCH_MPQ);
            if !path.is_file() {
                "patch missing"
            } else if sha256_file(&path).as_deref() == Some(sha.as_str()) {
                "patch current"
            } else {
                "patch update available"
            }
        }
        _ => "no DBC patch published yet",
    };
    match addon {
        Some(v) if v == m.version => format!("MortalUI {v} installed · {patch}"),
        Some(v) => format!("MortalUI {v} installed · {} available · {patch}", m.version),
        None => format!("MortalUI not installed · {} available · {patch}", m.version),
    }
}

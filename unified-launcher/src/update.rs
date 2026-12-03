use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{bail, Context, Result};
use serde::Deserialize;
use sha2::{Digest, Sha256};

#[derive(Clone, Debug, Deserialize)]
pub struct Part {
    pub url: String,
    pub size: u64,
    pub sha256: String,
}

/// The build target this launcher runs on, as it appears in a manifest's `target` field.
pub fn host_target() -> &'static str {
    if cfg!(windows) {
        "windows-x86_64"
    } else {
        "linux-x86_64"
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Manifest {
    pub version: String,
    /// Absent on older manifests; when present it must match this machine.
    #[serde(default)]
    pub target: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub built: String,
    pub size: u64,
    pub sha256: String,
    pub parts: Vec<Part>,
}

pub fn fetch(manifest_url: &str) -> Result<Manifest> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(15))
        .timeout_read(Duration::from_secs(120))
        .build();
    let manifest: Manifest = agent
        .get(manifest_url)
        .call()
        .with_context(|| format!("GET {manifest_url}"))?
        .into_json()
        .context("parse manifest")?;
    if !manifest.target.is_empty() && manifest.target != host_target() {
        bail!(
            "manifest is for {}, this launcher runs on {}",
            manifest.target,
            host_target()
        );
    }
    if manifest.parts.is_empty() {
        bail!("manifest has no parts");
    }
    if manifest.sha256.len() != 64 || manifest.size == 0 {
        bail!("manifest has a bad final size/sha256");
    }
    for part in &manifest.parts {
        if part.sha256.len() != 64 || part.size == 0 {
            bail!("manifest part has a bad size/sha256");
        }
    }
    Ok(manifest)
}

pub fn sha256_file(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

/// Download every part, verify each, assemble them, and verify the assembled
/// build. Returns the assembled file inside a temp dir the caller removes.
fn download_verified(
    manifest: &Manifest,
    tmp_prefix: &str,
    progress: &mut dyn FnMut(String),
) -> Result<PathBuf> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(15))
        .timeout_read(Duration::from_secs(300))
        .build();
    let tmp = std::env::temp_dir().join(format!("{tmp_prefix}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).context("create temp dir")?;

    let mut paths: Vec<PathBuf> = Vec::new();
    for (i, part) in manifest.parts.iter().enumerate() {
        let name = format!("part-{i:03}.bin");
        let path = tmp.join(&name);
        progress(format!("Downloading {}/{}", i + 1, manifest.parts.len()));
        let mut resp = agent
            .get(&part.url)
            .call()
            .with_context(|| format!("GET {}", part.url))?
            .into_reader();
        let mut out = File::create(&path).context("create part file")?;
        io::copy(&mut resp, &mut out).context("download part")?;
        out.flush()?;
        let size = fs::metadata(&path)?.len();
        if size != part.size {
            bail!("{name}: size {size}, expected {}", part.size);
        }
        let sha = sha256_file(&path)?;
        if sha != part.sha256 {
            bail!("{name}: sha256 mismatch");
        }
        paths.push(path);
    }

    progress("Verifying assembled build".into());
    let assembled = tmp.join("assembled.bin");
    let mut out = File::create(&assembled).context("create assembled file")?;
    for path in &paths {
        let mut part = File::open(path)?;
        io::copy(&mut part, &mut out)?;
    }
    out.flush()?;
    let size = fs::metadata(&assembled)?.len();
    if size != manifest.size {
        bail!("assembled size {size}, expected {}", manifest.size);
    }
    let sha = sha256_file(&assembled)?;
    if sha != manifest.sha256 {
        bail!("assembled sha256 mismatch");
    }
    Ok(assembled)
}

/// Install a fully verified staged file over `target`: back up the previous
/// build, fsync the staged file, then swap atomically. Windows cannot rename
/// over an existing file, so the old build is retired first and put back if
/// the second rename fails; never leave no target.
fn install_staged(target: &Path, staged: &Path) -> Result<()> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).context("create target dir")?;
    }
    let file_name = target
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "warcraft-survivors".into());
    let backup = target.with_file_name(format!("{file_name}.bak"));
    if target.is_file() {
        fs::copy(target, &backup).context("back up previous build")?;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(staged, fs::Permissions::from_mode(0o755))?;
    }
    File::open(staged)
        .context("open staged build")?
        .sync_all()
        .context("sync staged build")?;
    match fs::rename(staged, target) {
        Ok(()) => Ok(()),
        Err(first_error) => {
            if !target.is_file() {
                return Err(first_error).context("install new build");
            }
            let retired = target.with_file_name(format!("{file_name}.old"));
            if retired.is_file() {
                fs::remove_file(&retired).context("remove stale old build")?;
            }
            fs::rename(target, &retired).context("retire old build")?;
            if let Err(error) = fs::rename(staged, target) {
                fs::rename(&retired, target).context("restore old build after failed install")?;
                return Err(error).context("install new build");
            }
            let _ = fs::remove_file(&retired);
            Ok(())
        }
    }
}

fn staged_path(target: &Path) -> PathBuf {
    let file_name = target
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "warcraft-survivors".into());
    target.with_file_name(format!("{file_name}.new"))
}

pub fn update(
    manifest_url: &str,
    target: &Path,
    progress: &mut dyn FnMut(String),
) -> Result<Option<Manifest>> {
    let manifest = fetch(manifest_url)?;
    let local = sha256_file(target).ok();
    if local.as_deref() == Some(manifest.sha256.as_str()) {
        progress(format!("Up to date: {}", manifest.version));
        return Ok(None);
    }

    progress(format!(
        "Updating to {} ({} parts)",
        manifest.version,
        manifest.parts.len()
    ));
    let assembled = download_verified(&manifest, "mortal-survivors", progress)?;
    let staged = staged_path(target);
    fs::copy(&assembled, &staged).context("stage new build")?;
    install_staged(target, &staged)?;

    if let Some(tmp) = assembled.parent() {
        let _ = fs::remove_dir_all(tmp);
    }
    progress(format!("Updated to {}", manifest.version));
    Ok(Some(manifest))
}

/// Replace the running launcher binary. The swap is the same transactional
/// dance as a game update; on Linux a running executable may be renamed over,
/// and on Windows the old file is retired and restored on failure. The new
/// version takes effect the next time the launcher starts.
pub fn update_self(
    manifest_url: &str,
    progress: &mut dyn FnMut(String),
) -> Result<Option<Manifest>> {
    let exe = std::env::current_exe().context("resolve current executable")?;
    let manifest = fetch(manifest_url)?;
    let local = sha256_file(&exe).ok();
    if local.as_deref() == Some(manifest.sha256.as_str()) {
        progress(format!("Launcher up to date: {}", manifest.version));
        return Ok(None);
    }

    progress(format!(
        "Downloading launcher {} ({} parts)",
        manifest.version,
        manifest.parts.len()
    ));
    let assembled = download_verified(&manifest, "mortal-launcher-self", progress)?;
    let staged = staged_path(&exe);
    fs::copy(&assembled, &staged).context("stage new launcher build")?;
    install_staged(&exe, &staged)?;

    if let Some(tmp) = assembled.parent() {
        let _ = fs::remove_dir_all(tmp);
    }
    progress(format!(
        "Launcher updated to {}; restart to apply",
        manifest.version
    ));
    Ok(Some(manifest))
}

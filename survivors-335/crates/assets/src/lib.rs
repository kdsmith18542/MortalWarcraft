//! 3.3.5a client asset access for the Survivors spike.
//!
//! Opens the user-owned Warmane/3.3.5a MPQs in patch-priority order and exposes raw
//! reads plus typed DBC helpers. No Blizzard data is shipped with this crate.

use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use anyhow::{anyhow, Context, Result};
use wow_dbc::DbcTable;
use wow_mpq::Archive;

/// A user-owned 3.3.5a client's `Data` directory, opened archive-by-archive.
pub struct Client {
    root: PathBuf,
    archives: Vec<(PathBuf, Archive)>,
}

impl Client {
    pub fn open(root: impl AsRef<Path>) -> Result<Self> {
        let root = root.as_ref().to_path_buf();
        let data = root.join("Data");
        let mut paths = Vec::new();
        collect_mpqs(&data, &mut paths)?;
        paths.sort_by_key(|p| -priority(p));
        let mut archives = Vec::new();
        for path in paths {
            match Archive::open(&path) {
                Ok(archive) => archives.push((path, archive)),
                Err(e) => eprintln!("skip {}: {e}", path.display()),
            }
        }
        if archives.is_empty() {
            return Err(anyhow!("no readable MPQs under {}", data.display()));
        }
        Ok(Self { root, archives })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// First archive (highest priority) that contains `name` wins.
    pub fn read(&mut self, name: &str) -> Result<Vec<u8>> {
        let mut last = None;
        for (path, archive) in &mut self.archives {
            match archive.read_file(name) {
                Ok(bytes) => return Ok(bytes),
                Err(e) => last = Some(format!("{}: {e}", path.display())),
            }
        }
        Err(anyhow!(
            "{} not found{}",
            name,
            last.map(|e| format!(" ({e})")).unwrap_or_default()
        ))
    }

    pub fn contains(&self, name: &str) -> bool {
        self.archives
            .iter()
            .any(|(_, a)| a.find_file(name).ok().flatten().is_some())
    }

    /// List file names across all archives (unioned, patch priority not applied).
    pub fn list(&mut self) -> Vec<String> {
        let mut names = Vec::new();
        for (_, archive) in &mut self.archives {
            if let Ok(entries) = archive.list() {
                names.extend(entries.into_iter().map(|e| e.name));
            }
        }
        names.sort();
        names.dedup();
        names
    }

    pub fn dbc<T: DbcTable>(&mut self, name: &str) -> Result<T> {
        let bytes = self.read(name).with_context(|| name.to_string())?;
        T::read(&mut Cursor::new(bytes)).with_context(|| format!("parse {name}"))
    }
}

fn collect_mpqs(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    for entry in fs::read_dir(dir).with_context(|| dir.display().to_string())? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            // Locale/patch subdirectories (Data/enUS, Data/enGB).
            if path.file_name().is_some_and(|n| {
                let n = n.to_string_lossy().to_ascii_lowercase();
                n.starts_with("en") || n == "locale" || n.starts_with("patch")
            }) {
                let _ = collect_mpqs(&path, out);
            }
            continue;
        }
        if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("mpq"))
        {
            out.push(path);
        }
    }
    Ok(())
}

/// Patch order: custom/locale overrides, then numbered patches, then base archives.
fn priority(path: &Path) -> i32 {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let parent = path
        .parent()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    if parent.starts_with("en") || name.starts_with("locale-") {
        return 4000;
    }
    if let Some(rest) = name.strip_prefix("patch") {
        let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        return 1000 + digits.parse::<i32>().unwrap_or(0);
    }
    if name.starts_with("rebuffed") || name.starts_with("custom") || name.starts_with("mod") {
        return 5000;
    }
    if ["common", "expansion", "lichking", "wow"]
        .iter()
        .any(|p| name.starts_with(p))
    {
        return 100;
    }
    50
}

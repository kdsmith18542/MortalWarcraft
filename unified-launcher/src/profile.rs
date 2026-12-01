use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};

use crate::settings::Settings;

const FILES: [&str; 2] = ["survivors-meta.txt", "survivors-pick.txt"];

#[derive(Clone, Serialize, Deserialize)]
pub struct Profile {
    pub id: String,
    pub token: String,
}

impl Profile {
    pub fn path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("mortalwarcraft")
            .join("profile.json")
    }

    pub fn load() -> Option<Self> {
        let text = fs::read_to_string(Self::path()).ok()?;
        serde_json::from_str(&text).ok()
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let text = serde_json::to_string_pretty(self)?;
        fs::write(&path, text)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
        }
        Ok(())
    }

    pub fn forget() -> Result<()> {
        match fs::remove_file(Self::path()) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.into()),
        }
    }
}

#[derive(Deserialize)]
struct Created {
    id: String,
    token: String,
}

#[derive(Deserialize)]
struct SaveDoc {
    version: u64,
    updated: i64,
    save: serde_json::Value,
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(20))
        .build()
}

fn api(api_base: &str, path: &str) -> String {
    format!(
        "{}/{}",
        api_base.trim_end_matches('/'),
        path.trim_start_matches('/')
    )
}

pub fn create(api_base: &str) -> Result<Profile> {
    let created: Created = agent()
        .post(&api(api_base, "/v1/profile"))
        .call()
        .context("create profile request")?
        .into_json()
        .context("parse new profile")?;
    let profile = Profile {
        id: created.id,
        token: created.token,
    };
    profile.save()?;
    Ok(profile)
}

fn get_save(api_base: &str, profile: &Profile) -> Result<Option<SaveDoc>> {
    let response = agent()
        .get(&api(api_base, &format!("/v1/profile/{}/save", profile.id)))
        .set("Authorization", &format!("Bearer {}", profile.token))
        .call();
    match response {
        Ok(resp) => Ok(Some(resp.into_json().context("parse save")?)),
        Err(ureq::Error::Status(404, _)) => Ok(None),
        Err(e) => Err(e).context("read cloud save"),
    }
}

fn put_save(api_base: &str, profile: &Profile, save: serde_json::Value) -> Result<()> {
    agent()
        .put(&api(api_base, &format!("/v1/profile/{}/save", profile.id)))
        .set("Authorization", &format!("Bearer {}", profile.token))
        .send_json(serde_json::json!({ "save": save }))
        .context("write cloud save")?;
    Ok(())
}

fn state_dir(settings: &Settings) -> Result<PathBuf> {
    let dir = PathBuf::from(settings.survivors_state.trim());
    if dir.as_os_str().is_empty() {
        bail!("set the Survivors saves/state folder first");
    }
    Ok(dir)
}

fn collect(settings: &Settings) -> Result<serde_json::Value> {
    let dir = state_dir(settings)?;
    let mut files = serde_json::Map::new();
    for name in FILES {
        let path = dir.join(name);
        if let Ok(text) = fs::read_to_string(&path) {
            files.insert(name.to_string(), serde_json::Value::String(text));
        }
    }
    Ok(serde_json::json!({ "kind": "survivors", "files": files }))
}

fn apply(settings: &Settings, save: &serde_json::Value) -> Result<()> {
    let dir = state_dir(settings)?;
    fs::create_dir_all(&dir)?;
    let Some(files) = save.get("files").and_then(|v| v.as_object()) else {
        bail!("cloud save has no files map");
    };
    for (name, value) in files {
        if !FILES.contains(&name.as_str()) {
            continue;
        }
        let Some(text) = value.as_str() else {
            continue;
        };
        let path = dir.join(name);
        if path.is_file() {
            let _ = fs::copy(&path, path.with_extension("txt.bak"));
        }
        let staged = path.with_extension("txt.new");
        fs::write(&staged, text)?;
        fs::rename(&staged, &path)?;
    }
    Ok(())
}

pub fn push(api_base: &str, profile: &Profile, settings: &Settings) -> Result<u64> {
    let doc = collect(settings)?;
    put_save(api_base, profile, doc)?;
    Ok(get_save(api_base, profile)?.map(|d| d.version).unwrap_or(0))
}

pub fn pull(api_base: &str, profile: &Profile, settings: &Settings) -> Result<bool> {
    let Some(doc) = get_save(api_base, profile)? else {
        return Ok(false);
    };
    apply(settings, &doc.save)?;
    Ok(true)
}

pub fn cloud_status(api_base: &str, profile: &Profile) -> Result<String> {
    match get_save(api_base, profile)? {
        Some(doc) => Ok(format!(
            "Cloud save v{} · updated {}",
            doc.version, doc.updated
        )),
        None => Ok("No cloud save yet".into()),
    }
}

pub fn read_local(settings: &Settings) -> Result<usize> {
    let dir = state_dir(settings)?;
    let mut n = 0;
    for name in FILES {
        if Path::new(&dir.join(name)).is_file() {
            n += 1;
        }
    }
    Ok(n)
}

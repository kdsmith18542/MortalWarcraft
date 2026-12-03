use std::path::{Path, PathBuf};
use std::process::{Child, Command};

use anyhow::{bail, Context, Result};

use crate::settings::{has_client, Settings};

fn client_exe(dir: &Path) -> Option<PathBuf> {
    for name in ["Wow.exe", "WowClassic.exe"] {
        let p = dir.join(name);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

pub fn set_realmlist(client: &Path, host: &str) -> Result<()> {
    if !has_client(client) {
        bail!("not a 3.3.5a client: {}", client.display());
    }
    let host = host.trim();
    if host.is_empty() {
        bail!("realmlist host is empty");
    }
    let line = format!("set realmlist {host}\n");
    let mut wrote = 0;
    for path in [
        client.join("realmlist.wtf"),
        client.join("Data/enUS/realmlist.wtf"),
        client.join("Data/enGB/realmlist.wtf"),
    ] {
        if let Some(parent) = path.parent() {
            if parent.is_dir() {
                std::fs::write(&path, &line)
                    .with_context(|| format!("write {}", path.display()))?;
                wrote += 1;
            }
        }
    }
    if wrote == 0 {
        std::fs::write(client.join("realmlist.wtf"), line).context("write realmlist.wtf")?;
    }
    Ok(())
}

pub fn launch_mmo(client: &Path, realmlist: &str) -> Result<Child> {
    set_realmlist(client, realmlist)?;
    let exe = client_exe(client).context("Wow.exe / WowClassic.exe not found")?;

    #[cfg(target_os = "windows")]
    {
        return Command::new(&exe)
            .current_dir(client)
            .spawn()
            .with_context(|| format!("launch {}", exe.display()));
    }

    #[cfg(target_os = "linux")]
    {
        let proton = client.join("launch-proton-ge.sh");
        if proton.is_file() {
            return Command::new(&proton)
                .current_dir(client)
                .spawn()
                .context("launch launch-proton-ge.sh");
        }
        if find_in_path("umu-run").is_some() {
            return Command::new("umu-run")
                .arg(&exe)
                .current_dir(client)
                .spawn()
                .context("launch umu-run");
        }
        if find_in_path("wine").is_some() {
            return Command::new("wine")
                .arg(&exe)
                .current_dir(client)
                .spawn()
                .context("launch wine");
        }
        bail!("no proton/umu-run/wine found; install one or add launch-proton-ge.sh next to the client");
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        let _ = exe;
        bail!("MMO launch is only implemented on Windows and Linux");
    }
}

pub fn launch_survivors(settings: &Settings) -> Result<Child> {
    let bin = settings.survivors_path();
    if !bin.is_file() {
        bail!("Survivors binary not found: {}", bin.display());
    }
    let mut cmd = Command::new(&bin);
    if let Some(parent) = bin.parent() {
        cmd.current_dir(parent);
    }
    if let Some(data) = settings.wow_data_path() {
        cmd.env("WOW_DATA", data);
    }
    if let Some(data) = settings.wow_data_335_path() {
        cmd.env("WOW_DATA_335", data);
    }
    if !settings.survivors_state.trim().is_empty() {
        let state = PathBuf::from(settings.survivors_state.trim());
        std::fs::create_dir_all(&state)
            .with_context(|| format!("create state dir {}", state.display()))?;
        cmd.env("BENILLA_HOME", state);
    }
    if !settings.relay.trim().is_empty() {
        cmd.env("WOW_NET_RELAY", settings.relay.trim());
    }
    cmd.spawn()
        .with_context(|| format!("launch {}", bin.display()))
}

#[cfg(target_os = "linux")]
fn find_in_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(name))
        .find(|p| p.is_file())
}

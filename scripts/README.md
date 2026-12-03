# Mortal Warcraft Overhaul - Scripts

Utility scripts for setup, installation, and maintenance.

## Available Scripts

### Installation Scripts

- **`install_database.sh`** - Installs database tables
- **`setup_lua.sh`** - Copies Lua scripts to Eluna directory
- **`execute_phase3_sql.sh`** - Executes Phase 3 SQL scripts on databases

### Addon Scripts

- **`bundle_addon_pack.sh`** - Creates distributable addon pack ZIP
- **`setup_external_addons.sh`** - Helper for downloading external addons

## Usage

### Database Setup

```bash
# Install all database tables
./scripts/install_database.sh

# Execute Phase 3 SQL scripts
./scripts/execute_phase3_sql.sh
```

### Addon Pack Creation

```bash
# Setup external addons (download instructions)
./scripts/setup_external_addons.sh

# Create addon pack ZIP
./scripts/bundle_addon_pack.sh
```

### Lua Scripts

```bash
# Copy Lua scripts to Eluna directory
./scripts/setup_lua.sh
```

## Notes

- All scripts require appropriate permissions (chmod +x)
- Database scripts require MySQL credentials
- Addon pack requires external addons to be downloaded first


## Windows releases (CI build, manual publish)

The Linux binaries are built on the dedi; Windows ones come from GitHub Actions
(`azeroth-survivors-re/.github/workflows/windows-build.yml`,
`.github/workflows/launcher-windows.yml`). Publishing stays manual:

1. Download the workflow artifact (exe, `.sha256`, `build-info.json`) and compare the sha256.
2. `publish_survivors.py <exe> <version> --out DIR --suffix windows --target windows-x86_64 --glibc "" --full-url https://downloads.mortalwarcraft.cc/downloads/dev/warcraft-survivors-windows-x86_64.exe`
   and `publish_launcher.py <exe> <version> --out DIR --suffix windows`.
   Parts go to `<version>-windows/`, manifests to `latest-windows.json`, so the Linux release is untouched.
3. Upload parts, the full `.exe` under `downloads/dev/`, then the manifests last
   (`mw/survivors/latest-windows.json`, `mw/launcher/latest-windows.json`).
4. The site shows its Windows buttons automatically once those manifests exist; the Windows
   launcher reads the `-windows` manifests by default and refuses a manifest whose `target`
   is not `windows-x86_64`.

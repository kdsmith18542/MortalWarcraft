#!/usr/bin/env python3
"""Build the launcher's DBC patch MPQ and update the MMO manifest.

Usage:
    package_mmo_patch.py <patch-version> [--notes TEXT] [--manifest PATH]
                         [--base-url URL] [--smpq PATH]
                         [--addon-version V --addon-pack PATH --addon-zip PATH]

Reads the Mortal Spell.dbc baseline (dist/Spell.dbc: 3.3.5a plus the four
Mortal reskins), the custom spell CSV plus numeric overrides, and the patched
Item.dbc (dist/Item.dbc), then writes dist/patch-M-<patch-version>.MPQ with
smpq (v1 format, as Blizzard ships it).

With --manifest, the patch_url/patch_sha256/patch_size fields are updated in
that JSON file (other fields are preserved). If the file does not exist, the
addon fields must be supplied so a complete manifest can be written.

The build is byte-for-byte reproducible: staged files get a fixed mtime
because smpq stores it in the MPQ block table.

Run from the MortalWarcraft project root.
"""
import argparse
import hashlib
import json
import os
import re
import shutil
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
STOCK_SPELL = ROOT / "dist/Spell.dbc"
ITEM_DBC = ROOT / "dist/Item.dbc"
SPELL_CSV = ROOT / "dbc_patches/SPELL_CUSTOM_MORTAL.csv"
BUILDER = ROOT / "dbc_patches/build_spell_dbc.py"
DEFAULT_SMPQ = Path("/media/keith/Data2/.tools/smpq")
FIXED_MTIME = 946684800  # 2000-01-01, keeps the MPQ reproducible
DEFAULT_BASE_URL = "https://mortalwarcraft.cc/downloads/mmo"
REALMLIST = "mortalwarcraft.cc"

VERSION_RE = re.compile(r"^\d+\.\d+\.\d+$")


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def csv_spell_ids(path: Path) -> list[int]:
    ids = []
    with path.open(encoding="utf-8-sig") as f:
        for line in f:
            line = line.strip()
            if not line or line.startswith("#"):
                continue
            ids.append(int(line.split(",", 1)[0]))
    return ids


def dbc_ids(path: Path) -> set[int]:
    blob = path.read_bytes()
    magic, nrec, _nf, rlen, _sl = struct.unpack("<4sIIII", blob[:20])
    if magic != b"WDBC":
        sys.exit(f"{path}: not a WDBC file")
    return {struct.unpack_from("<I", blob, 20 + i * rlen)[0] for i in range(nrec)}


def build_spell(stage: Path) -> Path:
    spells = csv_spell_ids(SPELL_CSV)
    out = stage / "Spell.dbc"
    subprocess.run(
        [sys.executable, str(BUILDER), str(STOCK_SPELL), str(SPELL_CSV), str(out)],
        check=True,
    )
    missing = sorted(set(spells) - dbc_ids(out))
    if missing:
        sys.exit(f"patched Spell.dbc is missing custom IDs: {missing}")
    stock_ids = dbc_ids(STOCK_SPELL)
    if dbc_ids(out) - set(spells) != stock_ids:
        sys.exit("patched Spell.dbc does not preserve the stock record set")
    return out


def build_mpq(patch: Path, smpq: Path) -> None:
    stage = Path(tempfile.mkdtemp(prefix="mmo-patch-"))
    patch.unlink(missing_ok=True)
    try:
        files = stage / "DBFilesClient"
        files.mkdir()
        spell = build_spell(files)
        shutil.copyfile(ITEM_DBC, files / "Item.dbc")
        for f in (spell, files / "Item.dbc"):
            f.touch()
            os.utime(f, (FIXED_MTIME, FIXED_MTIME))
        subprocess.run(
            [str(smpq), "-c", "-M", "1", str(patch.resolve()),
             "DBFilesClient/Spell.dbc", "DBFilesClient/Item.dbc"],
            cwd=stage,
            check=True,
            stdout=subprocess.DEVNULL,
        )
        # Round-trip: every packed DBC must extract byte-identically.
        check = stage / "check"
        check.mkdir()
        subprocess.run(
            [str(smpq), "-e", str(patch.resolve()),
             "DBFilesClient/Spell.dbc", "DBFilesClient/Item.dbc"],
            cwd=check,
            check=True,
            stdout=subprocess.DEVNULL,
        )
        for name in ("Spell.dbc", "Item.dbc"):
            if (check / "DBFilesClient" / name).read_bytes() != (files / name).read_bytes():
                sys.exit(f"MPQ round-trip mismatch for {name}")
    finally:
        shutil.rmtree(stage, ignore_errors=True)


def make_manifest(args, patch: Path) -> dict:
    m: dict = {}
    if args.manifest.exists():
        m = json.loads(args.manifest.read_text())
    else:
        if not (args.addon_version and args.addon_pack and args.addon_zip):
            sys.exit(
                f"{args.manifest} does not exist; pass --addon-version, "
                "--addon-pack and --addon-zip to create a complete manifest"
            )
        zip_sha = sha256(args.addon_zip)
        pack_sha = sha256(args.addon_pack)
        m = {
            "version": args.addon_version,
            "notes": args.notes or "",
            "addon_url": f"{args.base_url}/{args.addon_zip.name}",
            "addon_sha256": zip_sha,
            "patch_url": "",
            "patch_sha256": "",
            "realmlist": REALMLIST,
            "addon_pack_url": f"{args.base_url}/{args.addon_pack.name}",
            "addon_pack_sha256": pack_sha,
            "addon_pack_size": args.addon_pack.stat().st_size,
            "patch_size": 0,
        }
    if args.notes is not None:
        m["notes"] = args.notes
    if args.addon_version and args.addon_pack and args.addon_zip:
        m["version"] = args.addon_version
        m["addon_url"] = f"{args.base_url}/{args.addon_zip.name}"
        m["addon_sha256"] = sha256(args.addon_zip)
        m["addon_pack_url"] = f"{args.base_url}/{args.addon_pack.name}"
        m["addon_pack_sha256"] = sha256(args.addon_pack)
        m["addon_pack_size"] = args.addon_pack.stat().st_size
    # All assets live in the same directory; rebasing keeps a local/HTTP test
    # fully self-contained instead of half-fetching from production.
    for key in ("addon_url", "addon_pack_url"):
        if m.get(key):
            m[key] = f"{args.base_url}/{Path(m[key]).name}"
    m["patch_url"] = f"{args.base_url}/{patch.name}"
    m["patch_sha256"] = sha256(patch)
    m["patch_size"] = patch.stat().st_size
    return m


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("version", help="patch version, e.g. 1.1.0")
    ap.add_argument("--notes", help="manifest release notes")
    ap.add_argument("--manifest", type=Path, help="manifest JSON to update/create")
    ap.add_argument("--base-url", default=DEFAULT_BASE_URL)
    ap.add_argument("--smpq", type=Path, default=DEFAULT_SMPQ)
    ap.add_argument("--addon-version")
    ap.add_argument("--addon-pack", type=Path)
    ap.add_argument("--addon-zip", type=Path)
    args = ap.parse_args()

    if not VERSION_RE.match(args.version):
        return ap.error("version must look like 1.2.3")
    if not STOCK_SPELL.is_file() or not ITEM_DBC.is_file():
        return ap.error("dist/Spell.dbc and dist/Item.dbc are required")
    if not args.smpq.is_file():
        return ap.error(f"smpq not found at {args.smpq}")

    out = ROOT / "dist" / f"patch-M-{args.version}.MPQ"
    build_mpq(out, args.smpq)
    print(f"mpq:  {out.relative_to(ROOT)} size={out.stat().st_size} sha256={sha256(out)}")

    if args.manifest:
        manifest = make_manifest(args, out)
        args.manifest.parent.mkdir(parents=True, exist_ok=True)
        args.manifest.write_text(json.dumps(manifest, indent=2) + "\n")
        # Keep the release directory self-contained: the manifest's URLs are
        # resolved next to it, so stage the MPQ and any dist artifacts there.
        staged = [out]
        for key in ("addon_url", "addon_pack_url"):
            name = Path(manifest.get(key, "")).name
            src = ROOT / "dist" / name
            if name and src.is_file():
                staged.append(src)
        for src in staged:
            dest = args.manifest.parent / src.name
            if src.resolve() != dest.resolve():
                shutil.copyfile(src, dest)
        print(f"manifest: {args.manifest} (patch {args.base_url}/{out.name})")
        print("staged: " + ", ".join(p.name for p in staged))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

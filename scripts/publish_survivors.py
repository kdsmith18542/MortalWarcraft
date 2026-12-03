#!/usr/bin/env python3
"""Publish a versioned warcraft-survivors release (parts + manifest).

Mirrors the survivors channel:
  <out>/<version>/part-NNN.bin
  <out>/latest.json
  {name, version, notes, target, glibc, built, size, sha256, url, parts[]}

The launcher consumes latest.json (see unified-launcher/src/update.rs).
Upload the parts first and latest.json last: launchers poll the manifest and
would 404 on parts if the order were reversed.

Usage:
    publish_survivors.py <binary> <version> --out DIR [--notes TEXT]
                         [--part-size BYTES] [--base-url URL]
                         [--full-url URL] [--target linux-x86_64]
                         [--glibc 2.39] [--suffix windows]

--suffix keeps another platform's release beside the Linux one: parts go to
<out>/<version>-<suffix>/ and the manifest is written as latest-<suffix>.json.
For a Windows build also pass --target windows-x86_64 --glibc "" and a
--full-url for the .exe.
"""
import argparse
import datetime
import hashlib
import json
from pathlib import Path

DEFAULT_PART = 20 * 1024 * 1024
DEFAULT_BASE_URL = "https://downloads.mortalwarcraft.cc/downloads/survivors"
DEFAULT_FULL_URL = "https://downloads.mortalwarcraft.cc/downloads/dev/warcraft-survivors-linux-x86_64"


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("binary", type=Path)
    ap.add_argument("version")
    ap.add_argument("--notes", default="")
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--part-size", type=int, default=DEFAULT_PART)
    ap.add_argument("--base-url", default=DEFAULT_BASE_URL)
    ap.add_argument("--full-url", default=DEFAULT_FULL_URL)
    ap.add_argument("--target", default="linux-x86_64")
    ap.add_argument("--glibc", default="2.39")
    ap.add_argument("--suffix", default="")
    args = ap.parse_args()

    if not args.binary.is_file():
        return ap.error(f"binary not found: {args.binary}")

    tag = f"{args.version}-{args.suffix}" if args.suffix else args.version
    release = args.out / tag
    release.mkdir(parents=True, exist_ok=True)

    data = args.binary.read_bytes()
    parts = []
    for i in range(0, len(data), args.part_size):
        chunk = data[i:i + args.part_size]
        name = f"part-{i // args.part_size:03d}.bin"
        (release / name).write_bytes(chunk)
        parts.append({
            "url": f"{args.base_url}/{tag}/{name}",
            "size": len(chunk),
            "sha256": sha256(chunk),
        })

    manifest = {
        "name": "warcraft-survivors",
        "version": args.version,
        "notes": args.notes,
        "target": args.target,
        **({"glibc": args.glibc} if args.glibc else {}),
        "built": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "size": len(data),
        "sha256": sha256(data),
        "url": args.full_url,
        "parts": parts,
    }
    manifest_name = f"latest-{args.suffix}.json" if args.suffix else "latest.json"
    (args.out / manifest_name).write_text(json.dumps(manifest, indent=2) + "\n")
    print(f"release {args.version}: {len(data)} bytes in {len(parts)} parts")
    print(f"sha256: {manifest['sha256']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

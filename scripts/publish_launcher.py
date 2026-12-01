#!/usr/bin/env python3
"""Publish a versioned unified-launcher release (parts + manifest).

Mirrors the survivors channel layout:
  <out>/<version>/part-NNN.bin
  <out>/latest.json  {version, notes, built, size, sha256, parts[]}

Usage:
    publish_launcher.py <binary> <version> [--notes TEXT] [--out DIR]
                        [--base-url URL] [--part-size BYTES]

The launcher's --self-update consumes latest.json (see update.rs Manifest).
Byte-identical rebuilds produce identical part shas (fixed part size,
streamed split). Upload parts first, latest.json last: launchers poll the
manifest and would 404 on parts if the order were reversed.
"""
import argparse
import datetime
import hashlib
import json
import sys
from pathlib import Path

DEFAULT_PART = 20 * 1024 * 1024
DEFAULT_BASE_URL = "https://mortalwarcraft.cc/mw/launcher"


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("binary", type=Path)
    ap.add_argument("version")
    ap.add_argument("--notes", default="")
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--base-url", default=DEFAULT_BASE_URL)
    ap.add_argument("--part-size", type=int, default=DEFAULT_PART)
    args = ap.parse_args()

    if not args.binary.is_file():
        return ap.error(f"binary not found: {args.binary}")

    release = args.out / args.version
    release.mkdir(parents=True, exist_ok=True)

    data = args.binary.read_bytes()
    parts = []
    for i in range(0, len(data), args.part_size):
        chunk = data[i:i + args.part_size]
        name = f"part-{i // args.part_size:03d}.bin"
        (release / name).write_bytes(chunk)
        parts.append({
            "url": f"{args.base_url}/{args.version}/{name}",
            "size": len(chunk),
            "sha256": hashlib.sha256(chunk).hexdigest(),
        })

    manifest = {
        "version": args.version,
        "notes": args.notes,
        "built": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "size": len(data),
        "sha256": hashlib.sha256(data).hexdigest(),
        "parts": parts,
    }
    (args.out / "latest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print(f"release {args.version}: {len(data)} bytes in {len(parts)} parts")
    print(f"sha256: {manifest['sha256']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

#!/usr/bin/env python3
"""Build the MortalUI addon pack (.pack for the launcher + .zip fallback).

Usage: pack_mortal_ui.py <version>
Reads addons/MortalUI, writes dist/mortal-ui-<version>.pack and .zip, and
prints the sha256/size lines to paste into the MMO manifest.
Run from the MortalWarcraft project root.
"""
import hashlib
import json
import struct
import sys
import zipfile
from pathlib import Path

MAGIC = b"MWPK01\n"


def main() -> int:
    version = sys.argv[1] if len(sys.argv) > 1 else "1.1.0"
    root = Path("addons/MortalUI")
    if not root.is_dir():
        print("addons/MortalUI not found; run from project root", file=sys.stderr)
        return 1

    files = sorted(
        (p for p in root.rglob("*") if p.is_file()),
        key=lambda p: p.relative_to(root).as_posix(),
    )
    index = []
    blobs = bytearray()
    for path in files:
        rel = "MortalUI/" + path.relative_to(root).as_posix()
        data = path.read_bytes()
        index.append(
            {
                "path": rel,
                "size": len(data),
                "sha256": hashlib.sha256(data).hexdigest(),
                "offset": len(blobs),
            }
        )
        blobs += data

    index_bytes = json.dumps(index).encode()
    pack = MAGIC + struct.pack("<Q", len(index_bytes)) + index_bytes + bytes(blobs)

    out = Path("dist")
    out.mkdir(exist_ok=True)
    pack_path = out / f"mortal-ui-{version}.pack"
    pack_path.write_bytes(pack)

    zip_path = out / f"mortal-ui-{version}.zip"
    with zipfile.ZipFile(zip_path, "w", zipfile.ZIP_DEFLATED) as zf:
        for path in files:
            zf.write(path, "MortalUI/" + path.relative_to(root).as_posix())

    print(f"pack: {pack_path} size={len(pack)} sha256={hashlib.sha256(pack).hexdigest()}")
    zip_bytes = zip_path.read_bytes()
    print(
        f"zip:  {zip_path} size={len(zip_bytes)} sha256={hashlib.sha256(zip_bytes).hexdigest()}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

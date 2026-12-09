#!/usr/bin/env python3
"""Package a built release binary into an archive plus a sha256 checksum.

Usage:
    python3 scripts/package.py <target> <slug> <format> <bin-name>

Example:
    python3 scripts/package.py x86_64-apple-darwin macos-x86_64 tar.gz radio-graden

The archive is written to dist/radio-graden-<slug>.<format>, and its sha256
checksum to the adjacent <archive>.sha256 file.
"""

import hashlib
import os
import sys
import tarfile
import zipfile

BIN_PREFIX = "radio-graden"


def main() -> int:
    if len(sys.argv) != 5:
        print(
            "usage: package.py <target> <slug> <format> <bin-name>",
            file=sys.stderr,
        )
        return 2

    target, slug, fmt, bin_name = sys.argv[1:]
    bin_path = os.path.join("target", target, "release", bin_name)
    if not os.path.isfile(bin_path):
        print(f"binary not found: {bin_path}", file=sys.stderr)
        return 1

    os.makedirs("dist", exist_ok=True)
    archive = os.path.join("dist", f"{BIN_PREFIX}-{slug}.{fmt}")

    if fmt == "tar.gz":
        with tarfile.open(archive, "w:gz") as tf:
            tf.add(bin_path, arcname=bin_name)
    elif fmt == "zip":
        with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as zf:
            zf.write(bin_path, arcname=bin_name)
    else:
        print(f"unknown archive format: {fmt}", file=sys.stderr)
        return 2

    digest = hashlib.sha256()
    with open(archive, "rb") as f:
        for chunk in iter(lambda: f.read(65536), b""):
            digest.update(chunk)

    checksum_file = archive + ".sha256"
    with open(checksum_file, "w") as f:
        f.write(f"{digest.hexdigest()}  {os.path.basename(archive)}\n")

    print(f"wrote {archive}")
    print(f"wrote {checksum_file}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
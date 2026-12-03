"""Fail a web build before it deploys if any file is too big for the host.

Cloudflare's static-assets Workers refuse any file over 25 MiB, and nothing
told us before a deploy did (Batna, 2026-12-02: content.pack hit 25.4 MiB
and every deploy failed for hours). The content pack is split into parts
(`split-pack.py`); this guards every other file, the wasm above all.
Fails at 24 MiB, warns from 20 MiB so a file is split or shrunk well
before it breaks a deploy.
Usage: python3 check-assets.py <built-site-dir>
"""
import os
import sys

MIB = 1024 * 1024
FAIL = 24 * MIB
WARN = 20 * MIB


def note(kind: str, msg: str) -> None:
    if os.environ.get("GITHUB_ACTIONS") == "true":
        print(f"::{kind}::{msg}")
    else:
        print(f"{kind}: {msg}", file=sys.stderr)


def main(site: str) -> int:
    bad = 0
    biggest = (0, "")
    for folder, _, names in os.walk(site):
        for name in names:
            path = os.path.join(folder, name)
            size = os.path.getsize(path)
            rel = os.path.relpath(path, site)
            biggest = max(biggest, (size, rel))
            if size > FAIL:
                note("error", f"{rel} is {size / MIB:.1f} MiB: over the 24 MiB guard (Cloudflare refuses files over 25 MiB). Split it like the content pack (split-pack.py) or shrink it.")
                bad += 1
            elif size > WARN:
                note("warning", f"{rel} is {size / MIB:.1f} MiB, close to Cloudflare's 25 MiB file limit; split or shrink it soon.")
    if biggest[1]:
        print(f"Largest web file: {biggest[1]} ({biggest[0] / MIB:.1f} MiB; limit 25 MiB)")
    return 1 if bad else 0


if __name__ == "__main__":
    if len(sys.argv) != 2 or not os.path.isdir(sys.argv[1]):
        sys.exit(__doc__)
    sys.exit(main(sys.argv[1]))

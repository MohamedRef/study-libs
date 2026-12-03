"""Split a content pack into `<out>/pack/0`, `pack/1`, ... and print the count.

Cloudflare's static-assets Workers refuse any file over 25 MiB, and the
content packs outgrew that (Batna, 2026-12-02). Parts stay at 20 MiB so a
pack can grow a lot before it needs a new part; `web-pack.mjs` joins them.
Usage: python3 split-pack.py <content.pack> <out-dir>
"""
import os
import sys

PART = 20 * 1024 * 1024


def main(pack: str, out: str) -> int:
    folder = os.path.join(out, "pack")
    os.makedirs(folder, exist_ok=True)
    count = 0
    with open(pack, "rb") as f:
        while chunk := f.read(PART):
            with open(os.path.join(folder, str(count)), "wb") as part:
                part.write(chunk)
            count += 1
    if count == 0:
        sys.exit(f"{pack} is empty")
    return count


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    print(main(sys.argv[1], sys.argv[2]))

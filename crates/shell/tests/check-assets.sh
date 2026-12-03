#!/usr/bin/env bash
# check-assets.py passes small files, warns near the limit, fails over it.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
check="$here/../web/check-assets.py"
dir="$(mktemp -d)"
trap 'rm -rf "$dir"' EXIT
mkdir -p "$dir/site/pack"
truncate -s 5M "$dir/site/app.wasm"
truncate -s 20M "$dir/site/pack/0"
python3 "$check" "$dir/site"
truncate -s 21M "$dir/site/app.wasm"
python3 "$check" "$dir/site" >"$dir/err" 2>&1
grep -q "app.wasm is 21.0 MiB, close to" "$dir/err"
truncate -s 25M "$dir/site/app.wasm"
if python3 "$check" "$dir/site" >"$dir/err" 2>&1; then
  echo "a 25 MiB file passed the guard" >&2
  exit 1
fi
grep -q "app.wasm is 25.0 MiB: over the 24 MiB guard" "$dir/err"
echo "check-assets: ok"

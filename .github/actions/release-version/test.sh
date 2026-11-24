#!/usr/bin/env bash
set -euo pipefail
script="$(cd "$(dirname "$0")" && pwd)/version.sh"
scratch="$(mktemp -d)"
trap 'python3 -c "import shutil, sys; shutil.rmtree(sys.argv[1])" "$scratch"' EXIT
git init -q "$scratch/app"
cd "$scratch/app"
printf '[workspace.package]\nversion = "2026.1.0"\n' > Cargo.toml
git add Cargo.toml
git -c user.name=Fixture -c user.email=fixture@example.invalid commit -qm fixture
[[ "$(bash "$script" preview)" == '2026.1.0 1' ]]

month="$(TZ=Africa/Cairo date +%Y.%-m)"
git tag "v$month.2"
git tag "v$month.10"
git tag "old-v1.0.0-alpha.9"
[[ "$(bash "$script" preview)" == "$month.10 1" ]]
[[ "$(bash "$script" release)" == "$month.11 1" ]]
mkdir subdirectory
(cd subdirectory && bash "$script" apply "$month.11")
grep -Fx "version = \"$month.11\"" Cargo.toml
if bash "$script" apply 'not-a-version'; then exit 1; fi
git clone --quiet --depth=1 "file://$scratch/app" "$scratch/shallow"
if (cd "$scratch/shallow" && bash "$script" release); then exit 1; fi

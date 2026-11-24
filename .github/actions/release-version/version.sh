#!/usr/bin/env bash
# Compute or apply a version from the consumer checkout.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

kind="${1:-}"
if [ "$kind" = apply ]; then
  version="${2:-}"
  [[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "apply needs a version like 2026.11.1, got '$version'" >&2; exit 2; }
  # perl, not sed: the same on the Linux and macOS runners. Only the first
  # version line, [workspace.package]'s.
  perl -0pi -e "s/^version = \".*?\"/version = \"$version\"/m" Cargo.toml
  grep -q "^version = \"$version\"" Cargo.toml || { echo "could not set version in Cargo.toml" >&2; exit 1; }
  exit 0
fi
case "$kind" in release | preview) ;; *) echo "usage: scripts/version.sh release|preview|apply VERSION" >&2; exit 2 ;; esac

if [ "$(git rev-parse --is-shallow-repository)" = true ]; then
  echo "shallow clone: the build number needs the full history (fetch-depth: 0)" >&2
  exit 1
fi
build="$(git rev-list --count HEAD)"

# Release tags are vYEAR.MONTH.N; the older prerelease tags never match.
calendar_tags() { git tag -l "v$1" | grep -E '^v[0-9]{4}\.[0-9]{1,2}\.[0-9]+$' || true; }

if [ "$kind" = release ]; then
  ym="$(TZ=Africa/Cairo date +%Y.%-m)"
  last="$(calendar_tags "$ym.*" | sed "s/^v$ym\.//" | sort -n | tail -1)"
  version="$ym.$((${last:-0} + 1))"
else
  version="$(calendar_tags '*' | sed 's/^v//' | sort -t. -k1,1n -k2,2n -k3,3n | tail -1)"
  [ -n "$version" ] || version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
fi

echo "$version $build"

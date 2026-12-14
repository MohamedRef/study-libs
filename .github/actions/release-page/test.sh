#!/usr/bin/env bash
# Builds both pages from a fixture feed and checks the file names, links,
# checksums and changelog.
set -euo pipefail
script="$(cd "$(dirname "$0")" && pwd)/release-page.sh"
scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
cd "$scratch"
printf 'apk' > app.apk
printf 'zip' > App.app.zip
cat > update.json <<'JSON'
{"version":"2026.12.8","build":1250,"commit":"abc1234","history":[
 {"version":"2026.12.8","changes":[
  {"kind":"new","ar_eg":"صفحة تحميل جديدة","en":"A new download page"},
  {"kind":"fixed","ar_eg":"زرار اتصلّح"},
  {"kind":"improved","ar_eg":"","en":"English only, left out"}]},
 {"version":"2026.12.7","changes":[{"kind":"new","ar_eg":"قديم"}]}]}
JSON
export APP=Batna NAME=باطنة MANIFEST=update.json CHANNEL=beta APK=app.apk MAC_ZIP=App.app.zip \
  REPO=o/batna OUT=human NOTES=ar.md WEB_URL=https://batna-web.example.dev
bash "$script"
[ -f human/Batna-2026.12.8-android-arm64.apk ] && [ -f human/Batna-2026.12.8-macos-arm64.zip ]
(cd human && sha256sum -c SHA256SUMS.txt)
grep -F '| ARM64 (aarch64) | [APK](https://github.com/o/batna/releases/download/v2026.12.8/Batna-2026.12.8-android-arm64.apk) | [Apple silicon](https://github.com/o/batna/releases/download/v2026.12.8/Batna-2026.12.8-macos-arm64.zip) | [افتح](https://batna-web.example.dev) |' ar.md
grep -F '**باطنة 2026.12.8** · بناء 1250 · `abc1234` · قناة بيتا' ar.md
grep -Fx -e '- صفحة تحميل جديدة' ar.md
grep -Fx -e '- زرار اتصلّح' ar.md
if grep -Fx -e '- قديم' ar.md >/dev/null; then exit 1; fi
if grep -F 'English only' ar.md >/dev/null; then exit 1; fi
# Sections keep their order: new, improved, fixed.
[ "$(grep -n '^### ' ar.md | cut -d: -f2- | tr '\n' ,)" = '### أول مرة بس,### جديد,### اتصلّح,' ]

PAGE_LANG=en NOTES=en.md WEB_URL= OUT=human-en bash "$script"
grep -F '| ARM64 (aarch64) | [APK](https://github.com/o/batna/releases/download/v2026.12.8/Batna-2026.12.8-android-arm64.apk)' en.md
grep -F '| — |' en.md
grep -Fx -e '- صفحة تحميل جديدة<br>_A new download page_' en.md
if grep -F 'Web**' en.md >/dev/null; then exit 1; fi

# A release with no lines of its own says so rather than repeat the last one's.
jq '.version = "2026.12.9"' update.json > next.json
MANIFEST=next.json NOTES=none.md OUT=human-none bash "$script"
grep -Fx 'تصليحات صغيرة وتنضيف.' none.md
[ -f human-none/Batna-2026.12.9-android-arm64.apk ]
if PAGE_LANG=fr NOTES=x.md bash "$script" 2>/dev/null; then exit 1; fi
echo "release-page: ok"

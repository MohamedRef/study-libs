#!/usr/bin/env bash
# The page people install from by hand (`v<version>`), laid out like
# RustDesk's releases: a download table with one column per platform and
# one row per architecture, then the changelog. It also names the files the
# table links to, uniformly (<App>-<version>-<platform>-<arch>.<ext>), and
# lists their SHA-256 in SHA256SUMS.txt.
#
# Only this page changes: the update feeds (<prefix>-<channel>) keep their
# own file names, which the installed apps read.
#
# Environment:
#   APP          file and title name (Batna)
#   NAME         name in the page's text (باطنة); default APP
#   PAGE_LANG    ar (Egyptian Arabic) or en
#   MANIFEST     the channel's update.json (version, build, commit, history)
#   CHANNEL      alpha, beta or stable
#   APK          signed Android APK (arm64)
#   MAC_ZIP      zipped, signed .app (Apple silicon)
#   WEB_URL      the web app, if there is one
#   MAC_DIR      where the .app goes (/Applications)
#   REPO         owner/name, for the download links
#   OUT          folder for the renamed files and SHA256SUMS.txt
#   NOTES        Markdown file to write
#   NOTES_EN, NOTES_AR_EG   optional words above the changelog
set -euo pipefail

: "${APP:?}" "${MANIFEST:?}" "${CHANNEL:?}" "${APK:?}" "${MAC_ZIP:?}" "${REPO:?}" "${OUT:?}" "${NOTES:?}"
name="${NAME:-$APP}"
page_lang="${PAGE_LANG:-ar}"
mac_dir="${MAC_DIR:-/Applications}"
web="${WEB_URL:-}"
v="$(jq -r .version "$MANIFEST")"
build="$(jq -r .build "$MANIFEST")"
commit="$(jq -r '.commit // ""' "$MANIFEST")"
case "$page_lang" in ar|en) ;; *) echo "PAGE_LANG must be ar or en" >&2; exit 2 ;; esac

android="$APP-$v-android-arm64.apk"
mac="$APP-$v-macos-arm64.zip"
mkdir -p "$OUT"
cp "$APK" "$OUT/$android"
cp "$MAC_ZIP" "$OUT/$mac"
(cd "$OUT" && sha256sum "$android" "$mac" > SHA256SUMS.txt)
dl="https://github.com/$REPO/releases/download/v$v"

# What's new: the feed's newest history entry, only when it is this
# version's (a release without changes/ lines says so instead of repeating
# the last one's). The Arabic page shows the Arabic line; the English page
# shows both.
changes() {
  jq -r --arg v "$v" --arg lang "$page_lang" --arg new "$1" --arg improved "$2" --arg fixed "$3" '
    def line: if $lang == "ar" then .ar_eg
      else .ar_eg + (if (.en // "") != "" then "<br>_" + .en + "_" else "" end) end;
    def section($k; $title):
      [.history[0] | select(.version == $v) | .changes[]? | select(.kind == $k)
        | select((.ar_eg // "") != "")] as $c
      | if ($c | length) > 0 then "### \($title)\n\n" + ($c | map("- " + line) | join("\n")) + "\n"
        else empty end;
    [section("new"; $new), section("improved"; $improved), section("fixed"; $fixed)] | join("\n")
  ' "$MANIFEST"
}

{
if [ "$page_lang" = ar ]; then
  case "$CHANNEL" in alpha) ch="ألفا" ;; beta) ch="بيتا" ;; stable) ch="المستقرة" ;; *) ch="$CHANNEL" ;; esac
  web_cell="—"; [ -z "$web" ] || web_cell="[افتح]($web)"
  cat <<MD
**$name $v** · بناء $build${commit:+ · \`$commit\`} · قناة $ch

## التحميل

| المعمارية | أندرويد | ماك | ويب |
|:--|:--:|:--:|:--:|
| ARM64 (aarch64) | [APK]($dl/$android) | [Apple silicon]($dl/$mac) | $web_cell |

بصمات SHA-256: [SHA256SUMS.txt]($dl/SHA256SUMS.txt) (\`shasum -a 256 -c SHA256SUMS.txt\`)

### أول مرة بس

- **أندرويد** (S24 Ultra و Tab S11): افتح \`$android\` على الجهاز واسمح بالتثبيت من المتصفح. بيتثبّت فوق أي نسخة قديمة ومش بيمسح بياناتك.
- **ماك** (Apple silicon): فك ضغط \`$mac\`، انقل $APP.app لـ $mac_dir، وشغّل مرة واحدة \`xattr -dr com.apple.quarantine $mac_dir/$APP.app\` (التوقيع ذاتي).
MD
  [ -z "$web" ] || echo "- **ويب**: بيفتح في المتصفح على طول وبيتحدّث مع كل فتحة."
  echo
  echo "الأجهزة المتثبّت عليها $name بتتحدّث لوحدها من قناة $ch، والملفات دي محتاجها بس لجهاز جديد."
  echo
  echo "## التغييرات"
  echo
  [ -z "${NOTES_AR_EG:-}" ] || printf '%s\n\n' "$NOTES_AR_EG"
  lines="$(changes "جديد" "اتحسّن" "اتصلّح")"
  if [ -n "$lines" ]; then echo "$lines"; else echo "تصليحات صغيرة وتنضيف."; fi
else
  web_cell="—"; [ -z "$web" ] || web_cell="[Open]($web)"
  cat <<MD
**$name $v** · build $build${commit:+ · \`$commit\`} · $CHANNEL channel

## Downloads

| Architecture | Android | macOS | Web |
|:--|:--:|:--:|:--:|
| ARM64 (aarch64) | [APK]($dl/$android) | [Apple silicon]($dl/$mac) | $web_cell |

SHA-256: [SHA256SUMS.txt]($dl/SHA256SUMS.txt) (\`shasum -a 256 -c SHA256SUMS.txt\`)

### First time only

- **Android** (S24 Ultra, Tab S11): open \`$android\` on the device and allow installs from your browser. It installs over any earlier $name and keeps your data.
- **macOS** (Apple silicon): unzip \`$mac\`, move $APP.app to $mac_dir, then run \`xattr -dr com.apple.quarantine $mac_dir/$APP.app\` once (it is self-signed).
MD
  [ -z "$web" ] || echo "- **Web**: opens in the browser and updates on every visit."
  echo
  echo "Installed apps update themselves from the $CHANNEL feed; you only need these files for a new device."
  echo
  echo "## Changelog"
  echo
  [ -z "${NOTES_AR_EG:-}" ] || echo "$NOTES_AR_EG"
  [ -z "${NOTES_EN:-}" ] || echo "$NOTES_EN"
  [ -z "${NOTES_AR_EG:-}${NOTES_EN:-}" ] || echo
  lines="$(changes "New" "Improved" "Fixed")"
  if [ -n "$lines" ]; then echo "$lines"; else echo "Small fixes and housekeeping."; fi
fi
} > "$NOTES"

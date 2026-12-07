#!/usr/bin/env bash
# Checks content-feed.sh against a throwaway repository, with stand-ins for
# cargo (the app's tools), curl (the live feed) and gh (no releases running).
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
bin="$tmp/bin"
feed="$tmp/feed"
mkdir -p "$bin" "$feed"

# cargo run -q -p tools -- <command…>: builds the pack from content/, prints
# one line per changed lesson, writes a manifest, logs every call.
cat > "$bin/cargo" <<'EOF'
#!/usr/bin/env bash
shift 5 # run -q -p tools --
echo "$(pwd) $*" >> "$LOG"
case "$1 $2" in
  "packs build")
    grep -q refuse content/lessons.txt && { echo "unknown field" >&2; exit 1; }
    mkdir -p dist && cat content/lessons.txt > dist/pack
    if [[ -d curriculum ]]; then cat curriculum/* >> dist/pack; fi ;;
  "content changes") echo '[{"kind":"new","ar_eg":"x"}]' ;;
  "update manifest")
    all="$*"; out="${all##*--out }"; mkdir -p "$out"
    echo "{\"args\":\"$*\"}" > "$out/update.json" ;;
  validate*|"ids check"|"update sign"|"update verify") ;;
  *) echo "unexpected: $*" >&2; exit 1 ;;
esac
EOF
cat > "$bin/curl" <<'EOF'
#!/usr/bin/env bash
out="" url=""
while (($#)); do case "$1" in -o) out="$2"; shift 2 ;; -*) shift ;; *) url="$1"; shift ;; esac; done
src="$FEED/$(basename "$url")"
[[ -f "$src" ]] || exit 22
cp "$src" "$out"
EOF
cat > "$bin/gh" <<'EOF'
#!/usr/bin/env bash
echo 0
EOF
chmod +x "$bin"/*

repo="$tmp/repo"
git init -q "$repo"
cd "$repo"
git config user.email t@t && git config user.name t
mkdir content && echo "lesson one" > content/lessons.txt
git add . && git commit -qm one && git tag v2026.12.1
echo "lesson one" > "$feed/pack"
live_sha="$(sha256sum "$feed/pack" | cut -d' ' -f1)"
cat > "$feed/update.json" <<EOF
{"version":"2026.12.1","build":1,"commit":"abc1234","assets":[
 {"platform":"android-arm64","file":"a.apk","sha256":"x"},
 {"platform":"content","file":"pack","sha256":"$live_sha"}]}
EOF

run() {
  LOG="$tmp/log" FEED="$feed" PATH="$bin:$PATH" GITHUB_REPOSITORY=o/r RUNNER_TEMP="$tmp/run" \
    CONTENT_PATHS="${CONTENT_PATHS:-content}" \
    TOOLS=tools PREFIX=app CHANNELS=stable CHECKS=$'validate\nids check --base-pack {live}' \
    BUILD_PACK="packs build" PACK=dist/pack MANIFEST_ARGS="--asset content={tree}/dist/pack" LINES=true \
    SECRET_ENV=APP_UPDATE_SECRET SECRET=key RELEASE_WORKFLOW=release.yml DRY_RUN=true \
    bash "$here/content-feed.sh"
}
fail() { echo "FAIL: $*"; exit 1; }

# Nothing new since the release: nothing built.
echo "docs" > README.md && git add . && git commit -qm docs
out="$(run)"
grep -q "no content changed since v2026.12.1" <<< "$out" || fail "$out"

# A new lesson: built with the released tree, the app carried over.
echo "lesson two" >> content/lessons.txt && git commit -qam two
: > "$tmp/log"
out="$(run)"
grep -q "content build 3 ready (1 line(s)); dry run" <<< "$out" || fail "$out"
args="$(jq -r .args "$tmp/run/content-feed/stable/out/update.json")"
for want in "--version 2026.12.1" "--build 3" "--commit abc1234" "--carry android-arm64" \
  "--lines $tmp/run/content-feed/stable/lines.json" "--asset content=$tmp/run/content-feed/tree-"; do
  [[ "$args" == *"$want"* ]] || fail "manifest args miss '$want': $args"
done
grep -q "tree-.* packs build" "$tmp/log" || fail "the pack wasn't built in the released tree: $(cat "$tmp/log")"
grep -q "ids check --base-pack $tmp/run/content-feed/stable/live.pack" "$tmp/log" || fail "{live} not filled in"
[[ -z "$(git worktree list | sed 1d)" ]] || fail "worktree left behind"

# The feed already at this build: skipped.
sed -i 's/"build":1/"build":3/' "$feed/update.json"
grep -q "already at build 3" <<< "$(run)" || fail "a feed at HEAD's build is rebuilt"
sed -i 's/"build":3/"build":1/' "$feed/update.json"

# Content the released tools refuse waits for a release.
echo "refuse" >> content/lessons.txt && git commit -qam refused
out="$(run)"
grep -q "can't build today's content" <<< "$out" || fail "$out"

# Kabar's shape: the pack is the manifest's own `content` file, and the
# lesson list lives in curriculum/, which counts as content too.
git reset -q --hard HEAD^
mkdir curriculum && echo "unit one" > curriculum/list.txt && git add . && git commit -qm curriculum
git tag -d v2026.12.1 > /dev/null && git tag v2026.12.1
echo "unit two" >> curriculum/list.txt && git commit -qam unit
cat > "$feed/update.json" <<EOF
{"version":"2026.12.1","build":1,"commit":"abc1234",
 "assets":[{"platform":"android-arm64","file":"a.apk","sha256":"x"}],
 "content":{"file":"pack","sha256":"$live_sha","size":11,"ui_build":1}}
EOF
grep -q "no content changed" <<< "$(run)" || fail "curriculum/ isn't content by default"
: > "$tmp/log"
out="$(CONTENT_PATHS="content curriculum" run)"
grep -q "ready (1 line(s)); dry run" <<< "$out" || fail "$out"
grep -q "ids check --base-pack $tmp/run/content-feed/stable/live.pack" "$tmp/log" \
  || fail "the manifest's content file isn't the live pack"
args="$(jq -r .args "$tmp/run/content-feed/stable/out/update.json")"
[[ "$args" == *"--carry android-arm64"* && "$args" != *"--carry content"* ]] || fail "carried: $args"

# No feed yet: skipped.
rm "$feed/update.json"
grep -q "no feed published yet" <<< "$(run)" || fail "a missing feed isn't skipped"

echo "content-feed: all checks passed"

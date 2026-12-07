#!/usr/bin/env bash
# Publishes new content to an app's release feeds without a new app build.
#
# For each channel feed (`<prefix>-<channel>`, e.g. batna-stable) it builds
# the content pack with the tools of the commit the feed's app was released
# from (tag v<version>) and the content/ folder of HEAD, so the pack is one
# that app can read and its stylesheets are that app's own. When the pack
# differs from the feed's, it writes a content-only feed: the app files are
# carried over unchanged (`--carry`), the build number is HEAD's commit count,
# and the history entry lists the lessons and lectures the pack adds or
# changes (`<tools> content changes`, when the app has it). Installed apps
# then take the new pack in the background, with nothing to install.
#
# Content the released app's tools refuse (a new field, a new step kind) is
# skipped with a note: it needs a release. Nothing is published while the
# app's Release workflow runs, or when the feed moved since it was read.
#
# Environment (all set by action.yml):
#   TOOLS            cargo package of the app's tools (batna-tools)
#   PREFIX           feed tag prefix (batna → batna-stable)
#   CHANNELS         channels to refresh, e.g. "stable beta alpha"
#   CONTENT_PATHS    folders the content comes from (default "content")
#   CHECKS           tools commands run in the released tree first, one per
#                    line; {live} is the live feed's pack (e.g. ids check)
#   BUILD_PACK       tools command that builds the pack in that tree
#   PACK             the full pack it builds, relative to that tree
#   MANIFEST_ARGS    content arguments for `update manifest`; {tree} is the tree
#   LINES            "true" when HEAD's tools have `content changes`
#   SECRET_ENV       the variable `update sign` reads the key from
#   SECRET           the key itself
#   RELEASE_WORKFLOW the app's release workflow file (release.yml)
#   DRY_RUN          "true": build and sign, publish nothing
#   GH_TOKEN         a token that can write releases
set -euo pipefail

repo="${GITHUB_REPOSITORY:?}"
root="$(pwd)"
head="$(git rev-parse HEAD)"
build="$(git rev-list --count HEAD)"
work="${RUNNER_TEMP:-/tmp}/content-feed"
# shellcheck disable=SC2206 # folder names, one word each
paths=(${CONTENT_PATHS:-content})
mkdir -p "$work"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$root/target}"

say() {
  echo "$*"
  if [[ -n "${GITHUB_STEP_SUMMARY:-}" ]]; then echo "- $*" >> "$GITHUB_STEP_SUMMARY"; fi
}
tools() { cargo run -q -p "$TOOLS" -- "$@"; }
# The released tree builds apart, so the two trees don't rebuild each other.
old_tools() { CARGO_TARGET_DIR="$work/target-released" cargo run -q -p "$TOOLS" -- "$@"; }
sha() { sha256sum "$1" | cut -d' ' -f1; }

releasing() {
  [[ -n "${RELEASE_WORKFLOW:-}" ]] || return 1
  local n s
  for s in in_progress queued; do
    n="$(gh api "repos/$repo/actions/workflows/$RELEASE_WORKFLOW/runs?status=$s&per_page=1" --jq .total_count)"
    [[ "$n" == 0 ]] || return 0
  done
  return 1
}

if releasing; then
  say "A release is running: it publishes the content itself. Nothing to do."
  exit 0
fi

if [[ -n "${GITHUB_STEP_SUMMARY:-}" ]]; then echo "### Content feeds at ${head::7} (build $build)" >> "$GITHUB_STEP_SUMMARY"; fi

for channel in $CHANNELS; do
  feed="$PREFIX-$channel"
  dir="$work/$channel"
  rm -rf "$dir" && mkdir -p "$dir"
  base="https://github.com/$repo/releases/download/$feed"
  if ! curl -fsSL --retry 3 -o "$dir/previous.json" "$base/update.json"; then
    say "$channel: no feed published yet, skipped."
    continue
  fi
  version="$(jq -r .version "$dir/previous.json")"
  live_build="$(jq -r .build "$dir/previous.json")"
  if (( build <= live_build )); then
    say "$channel: the feed is already at build $live_build."
    continue
  fi
  if ! app="$(git rev-list -n1 "v$version" 2>/dev/null)"; then
    say "$channel: no tag v$version to build the pack from, skipped."
    continue
  fi
  if ! git merge-base --is-ancestor "$app" HEAD; then
    say "$channel: v$version isn't behind main, skipped."
    continue
  fi
  if git diff --quiet "$app" HEAD -- "${paths[@]}"; then
    say "$channel: no content changed since v$version."
    continue
  fi

  # The released tree with HEAD's content, once per released commit.
  tree="$work/tree-${app::12}"
  if [[ ! -d "$tree" ]]; then
    git worktree add -q --detach "$tree" "$app"
    for p in "${paths[@]}"; do rm -rf "${tree:?}/$p"; done
    git archive HEAD "${paths[@]}" | tar -x -C "$tree"
    # shellcheck disable=SC2086 # BUILD_PACK is a tools command line on purpose
    if ! (cd "$tree" && old_tools $BUILD_PACK) > "$work/build-${app::12}.log" 2>&1; then
      touch "$tree/.refused"
    fi
  fi
  if [[ -f "$tree/.refused" ]]; then
    say "$channel: v$version can't build today's content (it needs the app of a newer release); left for the next release."
    sed 's/^/    /' "$work/build-${app::12}.log" | tail -20
    continue
  fi
  pack="$tree/$PACK"
  # The live pack: an asset of platform "content" (Batna, Steps) or the
  # manifest's own `content` file (Kabar).
  live_of() { jq -r --arg k "$1" '(.content[$k] // ([.assets[] | select(.platform == "content") | .[$k]] | first)) // empty' "$dir/previous.json"; }
  live_file="$(live_of file)"
  live_sha="$(live_of sha256)"
  if [[ "$(sha "$pack")" == "$live_sha" ]]; then
    say "$channel: the feed already has this content."
    continue
  fi
  live="$dir/live.pack"
  if [[ -n "$live_file" ]] && ! curl -fsSL --retry 3 -o "$live" "$base/$live_file"; then
    say "$channel: couldn't fetch the live pack $live_file, skipped."
    continue
  fi

  refused=""
  while IFS= read -r check; do
    [[ -n "$check" ]] || continue
    [[ -f "$live" || "$check" != *"{live}"* ]] || continue
    # shellcheck disable=SC2086 # a check is a tools command line on purpose
    if ! (cd "$tree" && old_tools ${check//\{live\}/$live}); then
      refused="$check"
      break
    fi
  done <<< "${CHECKS:-}"
  if [[ -n "$refused" ]]; then
    say "$channel: \`$refused\` refused today's content for v$version; left for the next release."
    continue
  fi

  echo '[]' > "$dir/lines.json"
  if [[ "${LINES:-false}" == true && -f "$live" ]]; then
    tools content changes --base-pack "$live" --head-pack "$pack" > "$dir/lines.json"
  fi

  carry=()
  carried=()
  while IFS= read -r platform; do
    carry+=(--carry "$platform")
    carried+=(--carried "$platform")
  done < <(jq -r '.assets[].platform | select(startswith("content") | not)' "$dir/previous.json")
  commit="$(jq -r '.commit // empty' "$dir/previous.json")"
  # shellcheck disable=SC2206 # MANIFEST_ARGS are separate words on purpose
  content=(${MANIFEST_ARGS//\{tree\}/$tree})
  tools update manifest --channel "$channel" --version "$version" --build "$build" \
    ${commit:+--commit "$commit"} --previous "$dir/previous.json" --lines "$dir/lines.json" \
    "${carry[@]}" "${content[@]}" --out "$dir/out"
  if [[ -n "${SECRET:-}" ]]; then
    env "$SECRET_ENV=$SECRET" cargo run -q -p "$TOOLS" -- update sign "$dir/out"
    tools update verify "$dir/out" "${carried[@]}"
  elif [[ "${DRY_RUN:-false}" != true ]]; then
    echo "::error::no update key ($SECRET_ENV) to sign the feed with"
    exit 1
  fi
  told="$(jq length "$dir/lines.json")"

  if [[ "${DRY_RUN:-false}" == true ]]; then
    say "$channel: v$version, content build $build ready ($told line(s)); dry run, not published."
    continue
  fi
  # Publish only over the feed this was built from.
  if releasing || ! curl -fsSL --retry 3 -o "$dir/now.json" "$base/update.json" \
    || ! cmp -s "$dir/now.json" "$dir/previous.json"; then
    say "$channel: the feed moved while this ran; the next run builds on it."
    continue
  fi
  files=()
  for f in "$dir/out"/*; do
    case "$(basename "$f")" in update.json|update.json.sig) ;; *) files+=("$f") ;; esac
  done
  gh release upload "$feed" "${files[@]}" --clobber --repo "$repo"
  gh release upload "$feed" "$dir/out/update.json.sig" "$dir/out/update.json" --clobber --repo "$repo"
  # Content files carry their build number; keep what this feed and the one
  # before name (a device may have just read it) and drop older packs.
  files_of() { jq -r '.assets[].file, (.content.file // empty)' "$1"; }
  keep="$( { files_of "$dir/out/update.json"; files_of "$dir/previous.json"; } | sort -u)"
  gh api "repos/$repo/releases/tags/$feed" --jq '.assets[] | select(.name | test("-content.*\\.(pack|bundle)$")) | "\(.id) \(.name)"' \
    | while read -r id name; do
        grep -qxF "$name" <<< "$keep" || gh api -X DELETE "repos/$repo/releases/assets/$id" > /dev/null
      done
  say "$channel: published v$version with content build $build, no install needed ($told line(s))."
done

for t in "$work"/tree-*; do
  [[ -d "$t" ]] && git worktree remove --force "$t"
done
exit 0

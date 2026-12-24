#!/usr/bin/env bash
# Opens or closes the "<workflow> failed on main" issue; see action.yml.
set -euo pipefail

# NEEDS is `toJSON(needs)` of the alert job. Anything but success or skipped
# is a failure: a job that no runner picked up shows in `needs` with none of
# the usual results (Steps Mac, 2026-12-22 and 12-23), and the old expression
# mapped that to "skipped", so three red nights opened no issue.
if [ -n "${NEEDS:-}" ]; then
  RESULT="$(jq -r '[.[] | .result // ""] as $r
    | if ($r | any(. != "success" and . != "skipped")) then "failure"
      elif ($r | any(. == "success")) then "success"
      else "skipped" end' <<< "$NEEDS")"
  echo "Needed jobs: $(jq -c 'map_values(.result)' <<< "$NEEDS") -> $RESULT"
fi

if [ -n "${RESULT:-}" ]; then
  # Called as the last job of the watched workflow.
  if [ "${SELF_REF:-}" != refs/heads/main ] || [ "${SELF_EVENT:-}" = pull_request ]; then
    echo "Not a run on main: no alert."
    exit 0
  fi
  NAME="$SELF_NAME" EVENT="$SELF_EVENT" ACTOR="$SELF_ACTOR"
  CONCLUSION="$RESULT" SHA="$SELF_SHA" URL="$SELF_URL"
else
  NAME="${RUN_NAME:-}" EVENT="${RUN_EVENT:-}" ACTOR="${RUN_ACTOR:-}"
  CONCLUSION="${RUN_CONCLUSION:-}" SHA="${RUN_SHA:-}" URL="${RUN_URL:-}"
fi

if [ -z "$NAME" ]; then
  echo "::error::failure-alert needs a result input or a workflow_run event"
  exit 1
fi
if [ "$EVENT" = workflow_dispatch ] && [ "$ACTOR" != "github-actions[bot]" ]; then
  echo "Started by hand by $ACTOR: no alert."
  exit 0
fi
case "$CONCLUSION" in
  success|failure|timed_out|startup_failure) ;;
  # Nobody cancels a scheduled run by hand: a cancelled one is a job no runner
  # picked up in time, and nothing was tested. On a push, a newer run
  # replacing an older one is normal, so that stays quiet.
  cancelled)
    if [ "$EVENT" != schedule ]; then
      echo "Ended cancelled on $EVENT: no alert."
      exit 0
    fi ;;
  *) echo "Ended $CONCLUSION: no alert."; exit 0 ;;
esac

# GitHub's API now and then answers with a cut-off body ("unexpected end of
# JSON input", Batna 2026-12-10): try each call up to 3 times.
api() {
  local try out
  for try in 1 2 3; do
    if out="$(gh api "$@")"; then
      printf '%s' "$out"
      return 0
    fi
    [ "$try" = 3 ] && return 1
    sleep $((try * 5))
  done
}

title="$NAME failed on main"
open="$(api "repos/$GH_REPO/issues?state=open&per_page=100" \
  --jq ".[] | select(.pull_request == null and .title == \"$title\") | .number" | head -1)"
if [ "$CONCLUSION" = success ]; then
  if [ -n "$open" ]; then
    api "repos/$GH_REPO/issues/$open/comments" -f body="Passed again on ${SHA::7}: $URL" >/dev/null
    api -X PATCH "repos/$GH_REPO/issues/$open" -f state=closed -f state_reason=completed >/dev/null
    echo "Closed #$open"
  else
    echo "Passed: nothing to close."
  fi
  exit 0
fi
body="$NAME ended **$CONCLUSION** on ${SHA::7}: $URL"
if [ -n "$open" ]; then
  api "repos/$GH_REPO/issues/$open/comments" -f body="$body" >/dev/null
  echo "Commented on #$open"
else
  n="$(api "repos/$GH_REPO/issues" -f title="$title" -f body="$body

This workflow gates no pull request (it runs after a merge, on a schedule or after a release), so this issue is where a break shows up. It closes itself when the next run passes." --jq .number)"
  echo "::warning::Opened #$n: $title"
fi

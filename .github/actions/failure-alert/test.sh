#!/usr/bin/env bash
# Checks alert.sh against a fake `gh` that logs its calls.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
scratch="$(mktemp -d)"
trap 'python3 -c "import shutil, sys; shutil.rmtree(sys.argv[1])" "$scratch"' EXIT
mkdir "$scratch/bin"
cat > "$scratch/bin/gh" <<'GH'
#!/usr/bin/env bash
echo "$*" >> "$GH_LOG"
if [ -f "$GH_FAILS" ] && [ "$(cat "$GH_FAILS")" -gt 0 ]; then
  echo $(( $(cat "$GH_FAILS") - 1 )) > "$GH_FAILS"
  echo "unexpected end of JSON input" >&2
  exit 1
fi
case "$*" in
  *"issues?state=open"*) printf '%s' "${GH_OPEN:-}" ;;
  *"--jq .number"*) printf '41' ;;
esac
GH
chmod +x "$scratch/bin/gh"
sleep() { :; }
export -f sleep
export PATH="$scratch/bin:$PATH" GH_LOG="$scratch/log" GH_FAILS="$scratch/fails" GH_REPO=o/r
run() { : > "$GH_LOG"; env "$@" bash "$here/alert.sh"; }
self=(SELF_NAME=Mac SELF_EVENT=schedule SELF_ACTOR=x SELF_REF=refs/heads/main SELF_SHA=abcdef123 SELF_URL=u)

# A pull request or a branch: nothing happens.
run "${self[@]}" SELF_EVENT=pull_request RESULT=failure >/dev/null
[ ! -s "$GH_LOG" ]
run "${self[@]}" SELF_REF=refs/heads/x RESULT=failure >/dev/null
[ ! -s "$GH_LOG" ]
# Started by hand, or cancelled: nothing happens.
run "${self[@]}" SELF_EVENT=workflow_dispatch SELF_ACTOR=someone RESULT=failure >/dev/null
[ ! -s "$GH_LOG" ]
run "${self[@]}" SELF_EVENT=push RESULT=cancelled >/dev/null
[ ! -s "$GH_LOG" ]
# A scheduled run that ended cancelled (no runner in time) alerts.
run "${self[@]}" RESULT=cancelled | grep -q 'Opened #41'
grep -q 'ended \*\*cancelled\*\*' "$GH_LOG"
# needs-json: a job no runner picked up has no usual result; it is a failure.
run "${self[@]}" NEEDS='{"macos":{"result":"","outputs":{}}}' | grep -q 'Opened #41'
run "${self[@]}" NEEDS='{"macos":{"result":null}}' | grep -q 'Opened #41'
run "${self[@]}" NEEDS='{"a":{"result":"success"},"b":{"result":"cancelled"}}' | grep -q 'Opened #41'
run "${self[@]}" NEEDS='{"a":{"result":"success"},"b":{"result":"failure"}}' | grep -q 'Opened #41'
# One pass with the rest skipped is a pass; all skipped alerts nothing.
GH_OPEN=7 run "${self[@]}" NEEDS='{"a":{"result":"skipped"},"b":{"result":"success"}}' | grep -q 'Closed #7'
run "${self[@]}" NEEDS='{"a":{"result":"skipped"},"b":{"result":"skipped"}}' | grep -q 'Ended skipped'
[ ! -s "$GH_LOG" ]
run "${self[@]}" NEEDS='{}' | grep -q 'Ended skipped'
[ ! -s "$GH_LOG" ]
# A failure with no open issue opens one.
run "${self[@]}" RESULT=failure | grep -q 'Opened #41'
grep -q 'title=Mac failed on main' "$GH_LOG"
# A failure with an open issue comments on it.
GH_OPEN=7 run "${self[@]}" RESULT=failure | grep -q 'Commented on #7'
# A pass closes the open issue.
GH_OPEN=7 run "${self[@]}" RESULT=success | grep -q 'Closed #7'
grep -q 'state=closed' "$GH_LOG"
# A pass with nothing open makes one call.
run "${self[@]}" RESULT=success | grep -q 'nothing to close'
[ "$(wc -l < "$GH_LOG")" = 1 ]
# A cut-off API answer is tried again.
echo 2 > "$GH_FAILS"
GH_OPEN=7 run "${self[@]}" RESULT=success 2>/dev/null | grep -q 'Closed #7'
# The workflow_run way still works.
run RUN_NAME=CI RUN_EVENT=push RUN_ACTOR=x RUN_CONCLUSION=failure RUN_SHA=abc RUN_URL=u | grep -q 'Opened #41'
# GitHub evaluates ${{ }} even in an action's description (an example there
# failed every alert job on 2026-12-12): no expression outside `runs`.
python3 - "$here/action.yml" <<'PY'
import sys
text = open(sys.argv[1]).read()
head = text.split("\nruns:")[0]
assert "${{" not in head, "expression in the action's description or inputs"
PY
echo "failure-alert: all checks passed"

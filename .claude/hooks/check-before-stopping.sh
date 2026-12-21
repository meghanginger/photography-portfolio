#!/usr/bin/env bash
# Stop hook: a session cannot finish while ./check fails, except on main.
# Skips the run when nothing has changed since the last pass, so plain
# questions stay quick. Gives up after 5 failures in a row, so a problem
# Claude cannot fix does not use up the plan.
set -uo pipefail
cd "${CLAUDE_PROJECT_DIR:-$(dirname "$0")/../..}" || exit 0

# On main, the owner writes content, which may be half finished, and code
# never changes there directly: it arrives through pull requests, which CI
# checks. So only check folders on their own branch, where code changes.
[[ "$(git symbolic-ref --short -q HEAD)" == "main" ]] && exit 0
state="$(git rev-parse --absolute-git-dir 2>/dev/null)/check-state" || exit 0
mkdir -p "$state"

fingerprint=$(git ls-files -co --exclude-standard -z | xargs -0 shasum 2>/dev/null | shasum | cut -d' ' -f1)
[[ "$(cat "$state/passed" 2>/dev/null)" == "$fingerprint" ]] && exit 0

if ./check >"$state/log" 2>&1; then
  echo "$fingerprint" >"$state/passed"
  rm -f "$state/failures"
  exit 0
fi

failures=$(( $(cat "$state/failures" 2>/dev/null || echo 0) + 1 ))
if (( failures >= 5 )); then
  rm -f "$state/failures"
  echo '{"systemMessage": "./check still fails after 5 attempts. Stopping so you can decide what to do."}'
  exit 0
fi
echo "$failures" >"$state/failures"
{ echo "./check failed. Fix the cause; do not delete or weaken tests."; tail -n 60 "$state/log"; } >&2
exit 2

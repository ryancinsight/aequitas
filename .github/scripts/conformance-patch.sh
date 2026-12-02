#!/usr/bin/env bash
# Run in a disposable checkout of the revision the patch will apply to.
# Only the verified binary diff goes to stdout.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
if [[ -n "$(git status --porcelain)" ]]; then
  echo "Expected a clean checkout for the conformance patch." >&2
  exit 1
fi

if ! python3 scripts/lockfile.py --check >&2; then
  python3 scripts/lockfile.py --update-workspace >&2
fi
if ! python3 scripts/generate-surface.py check >&2; then
  python3 scripts/generate-surface.py generate >&2
  python3 scripts/generate-surface.py check >&2
fi

# Intent-to-add includes generated files that were missing from the revision.
paths=(Cargo.lock)
generated=$(python3 scripts/generate-surface.py paths)
while IFS= read -r path; do
  paths+=("$path")
done <<< "$generated"
git add --intent-to-add -- "${paths[@]}"
git diff --binary --no-ext-diff --no-textconv HEAD -- "${paths[@]}"

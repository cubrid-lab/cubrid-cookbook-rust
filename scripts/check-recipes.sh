#!/usr/bin/env bash
# Run the live check for every recipe. Fails if there are no recipes, if any recipe
# lacks expected.txt, or if any check does not pass. Never reports a skipped recipe as passed.
set -euo pipefail

cd "$(dirname "$0")/.."
shopt -s nullglob
recipes=(recipes/*/Cargo.toml)
if (( ${#recipes[@]} == 0 )); then
  echo "FAIL: no recipes found" >&2
  exit 1
fi

failed=()
passed=0
for manifest in "${recipes[@]}"; do
  dir="$(dirname "$manifest")"
  if scripts/check-recipe.sh "$dir"; then
    passed=$((passed + 1))
  else
    failed+=("$(basename "$dir")")
  fi
done

echo "live checks: $passed passed, ${#failed[@]} failed, ${#recipes[@]} recipes"
if (( ${#failed[@]} > 0 || passed != ${#recipes[@]} )); then
  echo "failed: ${failed[*]}" >&2
  exit 1
fi

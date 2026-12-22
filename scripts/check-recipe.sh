#!/usr/bin/env bash
# Live check for one recipe: run it against the database in CUBRID_DSN and compare
# its standard output with the recipe's expected.txt. The only line allowed to differ
# is "server version: ...", which shows the server build of the database in use.
set -euo pipefail

if [[ $# -ne 1 || ! -f "$1/Cargo.toml" ]]; then
  echo "usage: $0 recipes/<topic>" >&2
  exit 2
fi
dir="${1%/}"
topic="$(basename "$dir")"

if [[ -z "${CUBRID_DSN:-}" ]]; then
  echo "FAIL $topic: CUBRID_DSN is not set; a skipped live check is not a pass" >&2
  exit 1
fi
if [[ ! -f "$dir/expected.txt" ]]; then
  echo "FAIL $topic: no expected.txt" >&2
  exit 1
fi

# Accept any TOML spacing and either quote style; a manifest without a pin prints "none".
revs="$( { grep -oE "rev[[:space:]]*=[[:space:]]*[\"'][0-9a-f]+[\"']" "$dir/Cargo.toml" || true; } \
  | grep -oE '[0-9a-f]{7,}' | sort -u | tr '\n' ' ' || true)"
echo "== $topic: cubrid-rs revision ${revs:-none}"

actual="$(mktemp)"
trap 'rm -f "$actual"' EXIT
if ! cargo run --quiet --manifest-path "$dir/Cargo.toml" >"$actual"; then
  echo "FAIL $topic: recipe exited with an error" >&2
  cat "$actual" >&2
  exit 1
fi

if ! grep -m1 '^server version: ' "$actual"; then
  echo "FAIL $topic: output has no 'server version:' line, so the server build is not logged" >&2
  exit 1
fi
normalize() { sed -E 's/^(server version: ).*/\1<server build>/' "$1"; }
if ! diff -u <(normalize "$dir/expected.txt") <(normalize "$actual"); then
  echo "FAIL $topic: output differs from expected.txt" >&2
  exit 1
fi
echo "PASS $topic"

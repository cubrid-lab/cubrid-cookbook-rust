#!/usr/bin/env bash
# Prove that a recipe builds on its own: copy its directory to an empty temporary
# location outside this repository and build it there, with no workspace and no lock file.
set -euo pipefail

if [[ $# -ne 1 || ! -f "$1/Cargo.toml" ]]; then
  echo "usage: $0 recipes/<topic>" >&2
  exit 2
fi

src="$(cd "$1" && pwd -P)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

cp -R "$src" "$tmp/recipe"
rm -rf "$tmp/recipe/target" "$tmp/recipe/Cargo.lock"
(cd "$tmp/recipe" && cargo build --quiet)
echo "built $(basename "$src") outside the repository"

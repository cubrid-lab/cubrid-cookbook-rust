#!/usr/bin/env bash
# Remove the disposable database container created by cubrid-up.sh and everything in it.
# Refuses to remove a container that cubrid-up.sh did not create.
set -euo pipefail

name="${COOKBOOK_CONTAINER:-cubrid-cookbook}"

if ! out="$(docker container inspect -f '{{index .Config.Labels "cookbook.managed"}}' "$name" 2>&1)"; then
  if grep -qE "No such (container|object)" <<<"$out"; then
    echo "no container named '$name'"
    exit 0
  fi
  echo "could not inspect '$name': $out" >&2
  exit 1
fi

if [[ "$out" != "true" ]]; then
  echo "container '$name' was not created by scripts/cubrid-up.sh; not removing it" >&2
  exit 1
fi

docker rm --force --volumes "$name" >/dev/null
echo "removed '$name'"

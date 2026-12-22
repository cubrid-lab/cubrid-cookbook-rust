#!/usr/bin/env bash
# Remove the disposable database container and everything in it.
set -euo pipefail

name="${COOKBOOK_CONTAINER:-cubrid-cookbook}"
if docker container inspect "$name" >/dev/null 2>&1; then
  docker rm --force --volumes "$name" >/dev/null
  echo "removed '$name'"
else
  echo "no container named '$name'"
fi

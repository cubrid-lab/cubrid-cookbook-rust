#!/usr/bin/env bash
# Start a disposable CUBRID 11.4 database for the cookbook, bound to localhost only.
# The database, user and password exist only inside this container and are removed by cubrid-down.sh.
set -euo pipefail

name="${COOKBOOK_CONTAINER:-cubrid-cookbook}"
image="${CUBRID_IMAGE:-cubrid/cubrid:11.4}"
port="${COOKBOOK_PORT:-33000}"
db="${COOKBOOK_DB:-cookbook}"
user="${COOKBOOK_USER:-cookbook}"
password="${COOKBOOK_PASSWORD:-cookbook-local-only}"

if docker container inspect "$name" >/dev/null 2>&1; then
  echo "container '$name' already exists; run scripts/cubrid-down.sh first" >&2
  exit 1
fi

docker run --detach --name "$name" \
  --publish "127.0.0.1:${port}:33000" \
  --env "CUBRID_DB=${db}" \
  --env "CUBRID_USER=${user}" \
  --env "CUBRID_PASSWORD=${password}" \
  "$image" >/dev/null

echo "started '$name' from $image on 127.0.0.1:${port}"

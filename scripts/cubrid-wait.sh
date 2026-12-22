#!/usr/bin/env bash
# Wait until the disposable database accepts SQL through the broker port, then print the server build.
# First initialization (createdb) can take far longer than later starts, so the default limit is generous.
set -euo pipefail

name="${COOKBOOK_CONTAINER:-cubrid-cookbook}"
db="${COOKBOOK_DB:-cookbook}"
user="${COOKBOOK_USER:-cookbook}"
password="${COOKBOOK_PASSWORD:-cookbook-local-only}"
limit="${COOKBOOK_WAIT_SECONDS:-300}"

start=$(date +%s)
until docker exec "$name" csql -u "$user" -p "$password" "$db" -c "SELECT 1" >/dev/null 2>&1; do
  if ! docker container inspect -f '{{.State.Running}}' "$name" 2>/dev/null | grep -q true; then
    echo "container '$name' is not running" >&2
    docker logs --tail 50 "$name" >&2 || true
    exit 1
  fi
  if (( $(date +%s) - start >= limit )); then
    echo "database not ready after ${limit}s" >&2
    docker logs --tail 50 "$name" >&2 || true
    exit 1
  fi
  sleep 3
done

# csql proves the server answers; the broker must also accept connections on its port.
until docker exec --user cubrid "$name" cubrid broker status -b 2>/dev/null | grep -q "broker1"; do
  if (( $(date +%s) - start >= limit )); then
    echo "broker not ready after ${limit}s" >&2
    exit 1
  fi
  sleep 3
done

echo "ready after $(( $(date +%s) - start ))s"
docker exec "$name" cubrid_rel | grep -m1 CUBRID

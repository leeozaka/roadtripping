#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

docker compose -f compose.demo.yaml up -d --wait db
DATABASE_URL=postgres://roadtripping:roadtripping-dev@127.0.0.1:54329/roadtripping \
  backend/target/debug/roadtripping-api &
api_pid=$!
web_pid=
cleanup() {
  kill "$api_pid" 2>/dev/null || true
  if [[ -n "$web_pid" ]]; then
    kill "$web_pid" 2>/dev/null || true
  fi
}
trap cleanup EXIT
trap 'exit 143' TERM
trap 'exit 130' INT

for attempt in {1..30}; do
  if curl --noproxy '*' --silent --fail http://127.0.0.1:4100/health >/dev/null; then
    HOST="${HOST:-127.0.0.1}" PORT=3000 node dist/server/entry.mjs &
    web_pid=$!
    wait -n "$api_pid" "$web_pid"
    exit
  fi
  kill -0 "$api_pid" 2>/dev/null || exit 1
  sleep 1
done

echo 'The demo API did not become ready.' >&2
exit 1

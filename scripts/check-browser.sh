#!/usr/bin/env bash
# Runs the browser tests: the app with fresh sample data, opened in a real browser at a desktop
# and a phone size. Extra words go to Playwright, such as the name of one test file.
#
# DATABASE_URL (from the shell or .env) must name a superuser on a test server. This creates one
# database there and removes it at the end. Needs `npm run build` and Playwright's Chromium.
set -euo pipefail
cd "$(dirname "$0")/.."

ADMIN_URL=${DATABASE_URL:-$(sed -n 's/^DATABASE_URL=//p' .env)}
DATABASE=tourkada_browser_check
PORT=${BROWSER_PORT:-8123}

admin() { psql -X -q -v ON_ERROR_STOP=1 "$ADMIN_URL" "$@"; }
cleanup() {
  [[ -n "${SERVER:-}" ]] && kill "$SERVER" 2>/dev/null
  admin -c "DROP DATABASE IF EXISTS $DATABASE WITH (FORCE)" >/dev/null 2>&1 || true
}
trap cleanup EXIT
cleanup || true
admin -c "CREATE DATABASE $DATABASE"

DATABASE_URL="${ADMIN_URL%/*}/$DATABASE"
APP_KEY="base64:$(head -c 32 /dev/urandom | base64)"
export DATABASE_URL APP_KEY APP_ENV=local APP_URL="http://localhost:$PORT" MAIL_MAILER=log QUEUE_CONNECTION=sync
# As on a live server, because long forms do not fit in a cookie...
export SESSION_DRIVER=database CACHE_STORE=database
export BROWSER_URL="http://red-carabao.localhost:$PORT"

rm -rf test-results && mkdir test-results
cargo build --locked --quiet
cargo run --locked --quiet -- migrate
cargo run --locked --quiet -- db:seed
cargo run --locked --quiet -- serve --port="$PORT" >test-results/server.log 2>&1 &
SERVER=$!

for _ in $(seq 60); do
  curl -fso /dev/null "$BROWSER_URL/login" && break
  sleep 0.5
done

npx playwright test "$@"

#!/usr/bin/env bash
# Sets up a hosted database, then migrates and seeds it as an ordinary user, not a superuser.
#
# The tests connect as a superuser, who skips row policies and may do anything. A migration
# that needs those powers passes every test and then fails on the real server.
#
# DATABASE_URL (from the shell or .env) must name a superuser on a test server. This creates
# two users and one database there, and removes them at the end.
set -euo pipefail
cd "$(dirname "$0")/.."

ADMIN_URL=${DATABASE_URL:-$(sed -n 's/^DATABASE_URL=//p' .env)}
SERVER=$(sed -E 's#^postgres(ql)?://([^@]*@)?([^/]+)/.*$#\3#' <<<"$ADMIN_URL")
OWNER=tourkada_migration_check
HOST=tourkada_host_check

admin() { psql -X -q -v ON_ERROR_STOP=1 "$ADMIN_URL" "$@"; }
cleanup() {
  admin -c "DROP DATABASE IF EXISTS $OWNER WITH (FORCE)" -c "DROP ROLE IF EXISTS $OWNER, $HOST" >/dev/null 2>&1 || true
}
trap cleanup EXIT
cleanup

# A host hands out a login like this one. It may create roles, and it skips row policies.
admin -c "CREATE ROLE $HOST LOGIN CREATEROLE CREATEDB BYPASSRLS PASSWORD '$HOST'" -c "CREATE DATABASE $OWNER OWNER $HOST"

# So the app gets a login of its own.
export APP_ENV=local APP_KEY=
OWNER_URL=$(DATABASE_URL="postgres://$HOST:$HOST@$SERVER/$OWNER" \
  cargo run --locked --quiet -- platform:database-login --name "$OWNER" | grep '^postgres')

# Roles belong to the whole server. If another database here already made this one, only a superuser can share it.
if [[ $(admin -At -c "SELECT count(*) FROM pg_roles WHERE rolname = 'tourkada_app'") == 1 ]]; then
  admin -c "GRANT tourkada_app TO $OWNER"
fi

# The migrations themselves must not need a key. The sample guests do, because their birthdays are encrypted.
export DATABASE_URL=$OWNER_URL
cargo run --locked --quiet -- migrate
APP_KEY="base64:$(head -c 32 /dev/urandom | base64)" cargo run --locked --quiet -- db:seed

# The settings of a test server fail this check, but its login may not.
if cargo run --locked --quiet -- platform:check 2>&1 | grep -q 'database login can skip'; then
  echo "The app's own login can skip row policies." >&2; exit 1
fi

owner() { psql -X -q -At -v ON_ERROR_STOP=1 "$OWNER_URL" "$@"; }

# Every table that belongs to a company must hide its rows, even from the user who owns the table.
tables=$(owner -c "SELECT table_name FROM information_schema.columns
                   WHERE table_schema = 'public' AND column_name = 'company_id' ORDER BY 1")
[[ -n "$tables" ]] || { echo "No company tables found." >&2; exit 1; }

for table in $tables; do
  seen=$(owner -c "SELECT count(*) FROM $table WHERE company_id IS NOT NULL")
  [[ "$seen" == 0 ]] || { echo "$table shows $seen company rows to a user who hasn't entered a company." >&2; exit 1; }
done

company=$(psql -X -At "${ADMIN_URL%/*}/$OWNER" -c "SELECT min(company_id) FROM users")
staff=$(owner -c "BEGIN" -c "SET LOCAL ROLE tourkada_app" -c "SET LOCAL app.tenant = '$company'" \
              -c "SELECT count(*) FROM users" -c "COMMIT")
[[ "$staff" -gt 0 ]] || { echo "The sample company has no staff after seeding." >&2; exit 1; }

# Nobody could sign in to a sample account that asks for a code from someone else's authenticator app.
locked=$(psql -X -At "${ADMIN_URL%/*}/$OWNER" -c "SELECT count(*) FROM users WHERE two_step_confirmed_at IS NOT NULL")
[[ "$locked" == 0 ]] || { echo "$locked sample accounts ask for a code nobody has." >&2; exit 1; }

# Only this function may change the history, and it has to work for an owner who doesn't skip row policies.
as_company() {
  owner -c "BEGIN" -c "SET LOCAL ROLE tourkada_app" -c "SET LOCAL app.tenant = '$company'" "$@" -c "COMMIT" 2>&1
}
history="INSERT INTO audit_logs (area, action, subject_id, subject_label, after, created_at)
         VALUES ('booking', 'guest_added', 1, 'Planted', '{\"guest\": \"Planted Guest\"}', now())"
left=$(as_company -c "$history" -c "SELECT forget_guests_in_history(1)" \
                  -c "SELECT count(*) FROM audit_logs WHERE after ->> 'guest' = 'Planted Guest'" || true)
[[ "$left" =~ (^|$'\n')0($|$'\n') ]] || { echo "Deleting a guest from the history doesn't work: $left" >&2; exit 1; }
refused=$(as_company -c "SET LOCAL app.forgets_guests = 'on'" -c "UPDATE audit_logs SET after = NULL" || true)
[[ "$refused" == *"permission denied"* ]] || { echo "The app may rewrite its history: $refused" >&2; exit 1; }

echo "Migrations and sample data work as an ordinary user, and $(wc -w <<<"$tables") company tables hide their rows."

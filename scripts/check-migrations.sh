#!/usr/bin/env bash
# Migrates and seeds the way a hosted database does: as an ordinary user, not a superuser.
#
# The tests connect as a superuser, who skips row policies and may do anything. A migration
# that needs those powers passes every test and then fails on the real server.
#
# DATABASE_URL (from the shell or .env) must name a superuser on a test server. This creates
# one user and one database there, and removes both at the end.
set -euo pipefail
cd "$(dirname "$0")/.."

ADMIN_URL=${DATABASE_URL:-$(sed -n 's/^DATABASE_URL=//p' .env)}
SERVER=$(sed -E 's#^postgres(ql)?://([^@]*@)?([^/]+)/.*$#\3#' <<<"$ADMIN_URL")
OWNER=tourkada_migration_check
OWNER_URL="postgres://$OWNER:$OWNER@$SERVER/$OWNER"

admin() { psql -X -q -v ON_ERROR_STOP=1 "$ADMIN_URL" "$@"; }
cleanup() {
  admin -c "DROP DATABASE IF EXISTS $OWNER WITH (FORCE)" -c "DROP ROLE IF EXISTS $OWNER" >/dev/null 2>&1 || true
}
trap cleanup EXIT
cleanup

# Hosted databases let their main user create roles, which the first migration needs.
admin -c "CREATE ROLE $OWNER LOGIN CREATEROLE PASSWORD '$OWNER'" -c "CREATE DATABASE $OWNER OWNER $OWNER"

# Roles belong to the whole server. If another database here already made this one, only a superuser can share it.
if [[ $(admin -At -c "SELECT count(*) FROM pg_roles WHERE rolname = 'tourkada_app'") == 1 ]]; then
  admin -c "GRANT tourkada_app TO $OWNER"
fi

# Without a key, sample data that only works with a secret fails here instead of locking someone out.
export DATABASE_URL=$OWNER_URL APP_ENV=local APP_KEY=
cargo run --locked --quiet -- migrate
cargo run --locked --quiet -- db:seed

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

echo "Migrations and sample data work as an ordinary user, and $(wc -w <<<"$tables") company tables hide their rows."

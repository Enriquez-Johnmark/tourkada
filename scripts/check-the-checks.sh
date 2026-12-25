#!/usr/bin/env bash
# Proves that each check can fail. In a copy of the last commit, it runs a check, plants one
# mistake, and runs the check again: now it must fail, and name the mistake.
#
# Usage: scripts/check-the-checks.sh [code|browser|coverage], or every part without a name. Needs PostgreSQL, npm ci, Playwright's Chromium, cargo-deny and cargo-llvm-cov.
set -uo pipefail
PART="${1:-}"
[[ "$PART" =~ ^(code|browser|coverage)?$ ]] || { echo "There is no part called $PART." >&2; exit 2; }
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
WORK="$(mktemp -d)"
COPY="$WORK/repo"
LOG="$WORK/log"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"

cleanup() { git -C "$ROOT" worktree remove --force "$COPY" >/dev/null 2>&1; rm -rf "$WORK"; }
trap cleanup EXIT

git -C "$ROOT" worktree add --detach --quiet "$COPY" HEAD
[[ -f "$ROOT/.env" ]] && cp "$ROOT/.env" "$COPY/.env"
ln -s "$ROOT/node_modules" "$COPY/node_modules"
cd "$COPY" || exit 1

missed=0
declare -A passes
reset() { git checkout --quiet -- . && git clean -fdq -e .env -e node_modules; }
fail() {
  echo "MISSED  $1"
  grep -m 3 -A 14 'Error: ' "$LOG"
  tail -20 "$LOG"
  missed=$((missed + 1))
}
part() { [[ -z "$PART" || "$PART" == "$1" ]]; }

# check NAME WORDS-IN-THE-FAILURE PLANT COMMAND...
check() {
  local name="$1" words="$2" plant="$3"; shift 3
  # Several mistakes share a command, and without a mistake its answer stays the same...
  if [[ -z "${passes[$*]:-}" ]]; then
    if ! "$@" >"$LOG" 2>&1; then fail "$name: fails before anything is planted"; reset; return; fi
    passes[$*]=1
  fi
  "$plant"
  if "$@" >"$LOG" 2>&1; then fail "$name: passes with a mistake in it"
  elif ! grep -qF -- "$words" "$LOG"; then fail "$name: fails for another reason"
  else echo "caught  $name"; fi
  reset
}

ignored() { printf '#[ignore]\n#[test]\nfn planted() {}\n' >>tests/home.rs; }
format() { echo 'pub fn planted( ) ->i64{1}' >>src/tenancy.rs; }
lint() { printf 'pub fn planted(x: i64) -> bool {\n    x == x\n}\n' >>src/tenancy.rs; }
instructions() { echo 'See `src/planted.rs`.' >>AGENTS.md; }
types() { echo 'export const planted: number = "text";' >>resources/js/lib/format.ts; }
front_lint() { printf '\nexport const planted = () => {\n    debugger;\n};\n' >>resources/js/lib/format.ts; }
superuser() {
  cat >database/migrations/2099_01_01_000000_planted.rs <<'RUST'
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("CREATE EXTENSION file_fdw").statement().await?;
    Ok(())
}
RUST
}
open_table() { sed -i "s/isolate_by_company('tour_packages')/set_config('planted', 'x', true)/" database/migrations/2026_12_22_000001_create_tour_packages_table.rs; }
missing_route() { sed -i '0,/\.get("\/packages", /s//.get("\/planted", /' src/routes/web.rs; }
licence() { sed -i '/"MIT",/d' deny.toml; }
coverage() { sed -i 's/^TOTAL = .*/TOTAL = 100.0/' scripts/check-coverage.py; }
contrast() { sed -i 's/--muted-foreground: .*/--muted-foreground: oklch(0.75 0.015 215);/' resources/css/app.css; }
narrow() { sed -i 's/className="grid max-w-md justify-items-start/className="grid w-120 shrink-0 justify-items-start/' resources/js/pages/Error.tsx; }
unchecked() { sed 's/ErrorPage/Planted/' resources/js/pages/Error.tsx >resources/js/pages/Planted.tsx; }
browse() { npm run build && scripts/check-browser.sh -x; }
measure() { cargo llvm-cov --locked --json --summary-only --output-path "$WORK/coverage.json" && scripts/check-coverage.py "$WORK/coverage.json"; }

if part code; then
  check "Switched off tests" "tests/home.rs" ignored scripts/check-ignored-tests.sh
  check "Rust formatting" "planted" format cargo fmt --check
  check "Rust lint" "equal expressions" lint cargo clippy --all-targets --locked -- -D warnings
  check "Instructions" "src/planted.rs" instructions scripts/check-instructions.py
  check "Types" "TS2322" types npm run types:check
  check "Front-end lint" "debugger" front_lint npm run check
  check "Migrations as an ordinary user" "file_fdw" superuser scripts/check-migrations.sh
  check "Company tables are closed" "every_company_table_is_isolated" open_table cargo test --locked --test tenancy
  check "Every route is checked" "/planted" missing_route cargo test --locked --test isolation
  check "Rust packages" "MIT" licence cargo deny --locked check licenses
fi
if part browser; then
  check "Accessibility" "color-contrast" contrast browse
  check "Phone size" "/no-such-page is wider than the screen" narrow browse
  check "Every page is opened" "Planted" unchecked browse
fi
if part coverage; then
  check "Coverage" "below 100.0%" coverage measure
fi

if ((missed)); then echo "$missed checks can't be trusted." >&2; exit 1; fi
echo "Every check${PART:+ of the part $PART} fails when it should."

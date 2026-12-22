# How we test Tourkada

A test is worth having only if it fails when the behavior breaks.

## Rules

1. **Every change comes with tests**, and a bug fix starts with a test that fails.
2. **Test the refusal as well as the success.** For each permission, limit or validation rule, prove both the allowed and the refused case.
3. **Test with two companies** when company data is involved. Another company's record answers 404 and never appears in a list.
4. **Check that a new test can fail.** Break the code it guards, see it fail for the right reason, then restore the code.
5. **Test through HTTP** where possible, and check what people see and what the database holds.
6. **Name the behavior**: `a_published_package_cannot_lose_required_details`, not `test_package_2`.
7. **Don't use sleeps or the real clock.** Move time with `app.travel(...)`.
8. **Never ignore or weaken a test** to get a passing run.

## What to know

- Tests need PostgreSQL. Set `DATABASE_URL` in `.env`. Each test runs in its own transaction, which is rolled back.
- Tests connect as a database superuser, who skips row-level security. To prove that the database refuses something, go through HTTP or `tenancy::within`.
- Requests go to `http://red-carabao.tourkada.test` unless the test gives another full address.
- `app::testing::red_carabao()` creates that company. Records the test creates afterwards belong to it.
- `app::testing::isla_verde()` creates a second company with an Admin and a package.
- Every new route needs a line in `ROUTES` in `tests/isolation.rs`, saying who may use it.
- `acting_as` skips the sign-in lookup. To test a session at another company's address, sign in through the form and use `with_cookies_from`.

## The files

| File | Covers |
| --- | --- |
| `tests/tenancy.rs` | Companies can't reach each other through sessions, addresses, links or the database |
| `tests/isolation.rs` | Every route, opened with another company's records, as each role and signed out |
| `tests/companies.rs` | The Tourkada team's site, new companies, suspension, settings and the front door |
| `tests/access.rs` | Sign-in, blocked guesses, password links and which role opens which page |
| `tests/staff.rs` | Invitations, suspension, removal and limits on Admins |
| `tests/packages.rs` | Prices, downpayment rules, required details and package states |
| `tests/departures.rs` | Dates in Philippine time, seats, and the only status changes that are possible |
| `tests/audit_log.rs` | History, its filters, and the database refusing to change it |

## Before each push

```bash
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

```bash
npm run types:check && npm run check && npm run build
```

GitHub runs the same checks on every push to `main`. If they fail, the next commit is the fix.

For a change to migrations, also migrate and seed an empty database as an ordinary database user, not a superuser. Tests can't catch a missing permission there.

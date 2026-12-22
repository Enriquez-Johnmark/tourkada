---
name: tourkada-company-isolation
description: Tourkada's rules for keeping companies apart - the company guard (tenancy::within), row-level security, web addresses and how to test them. Use for ANY change that reads or writes a company's data, or adds a table, route, job, command, listener, email link or web address.
---

# Keeping companies apart

Many tour companies share one database. One company seeing another's guests or bookings is the worst bug this product can have. The reasons are in `docs/adr/0001-one-database-with-row-level-security.md`.

## How it works

1. The `enter_site` middleware reads the web address. `Site::from_host` returns the front door, the platform, a company or unknown.
2. `tenancy::within(tenant, ...)` opens a transaction, switches to the restricted `tourkada_app` role and sets `app.tenant`.
3. PostgreSQL's row policies then allow only that company's rows, for every query in the request. A nested `db::transaction` becomes a savepoint inside it.

Models don't have a `company_id` field. The column fills itself from `current_company_id()`.

## A new table

In the same migration:

- Add a `company_id` column: `table.big_integer("company_id")`.
- Run `SELECT isolate_by_company('table_name')`. It adds the column's default, its foreign key and the row policy.
- Make unique columns unique together with `company_id`.
- Give a foreign key to another company table both columns: `(company_id, tour_package_id)` references `(company_id, id)`. PostgreSQL checks foreign keys without the row policies, so a plain key accepts another company's record. The table it points to needs a unique key on `(company_id, id)`.
- For history that must not change, revoke `UPDATE` and `DELETE` from `tourkada_app`, as the audit log's migration does.

`every_company_table_is_isolated` in `tests/tenancy.rs` fails if the second step is missing.

## Code outside a request

Jobs, commands, schedules and seeders have no company until they choose one. Pass the company's ID to the job and call `tenancy::within(Tenant::Company(id), ...)` inside it.

A listener that waits for the commit also runs outside the company, so use `#[listener(at_dispatch)]`.

## Routes and links

- A record of another company answers 404, the same as one that doesn't exist. The row policies do this for you, so don't add a different message.
- Never take a company's ID from the request body, the query or a header.
- Links in emails must point to the company's own address. Signed links also cover the address, so they don't work at another company.
- Leave `SESSION_DOMAIN` empty, so a browser never sends one company's sign-in to another.

## The Tourkada team

`platform_admin` has no company. `Tenant::Platform` reaches company details and the platform's own audit entries, never staff, packages or bookings. To act inside a company, such as inviting its first Admin, enter it with `tenancy::within` and write to its audit log.

## Tests

- Tests connect as a database superuser, who skips row policies. Prove a refusal through HTTP or inside `tenancy::within`, never with a plain query in the test.
- `app::testing::red_carabao()` creates the company most tests use, and `isla_verde()` the second one.
- Add each new route to `ROUTES` in `tests/isolation.rs` with who may use it. The tests there then try another company's IDs, every role and no sign-in. Use `Public` only for a route that is safe without signing in, and give the reason.
- Test each new feature with two companies. Company B's IDs must give company A a 404, and B's rows must not appear in A's lists.
- To test a session at another address, sign in through the form and use `with_cookies_from`. `acting_as` skips the lookup that would reject it.
- Remove the guard once to see the new test fail, then put it back.

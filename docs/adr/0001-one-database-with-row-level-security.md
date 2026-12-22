# 0001: One database with row-level security

**Status:** In use since 2026-12-22 (D-003). The owner chose many companies on PostgreSQL. The method is open to change until the first client goes live.

## Context

Tourkada serves many tour companies. If one ever saw another's guests, no company could trust it. A filter such as `WHERE company_id = ?` in every query works until someone forgets it once.

## Decision

- All companies share one PostgreSQL database. Every business record has a `company_id`.
- Each request runs in one transaction that switches to a restricted database role and names the company. Forced row policies then hide every other company's rows.
- With no company named, no company's records are visible.
- `isolate_by_company('table')` sets up a table, and a test fails if a table with a `company_id` was missed.

## Consequences

**Good**

- A forgotten filter returns nothing instead of leaking. Another company's record looks the same as one that doesn't exist.
- Adding a company takes one form, with no new database or server.
- Models and queries stay simple, because they don't mention the company.

**Bad**

- A request keeps one database connection until it ends, so slow outside calls belong in jobs.
- Jobs, commands and listeners that run later must enter the company themselves.
- Tests connect as a superuser, who skips row policies. Refusals must be tested through HTTP or `tenancy::within`.
- The database user needs permission to create a role when migrating.
- PostgreSQL 15 or newer is required.

## Alternatives

- **Filters in code only:** simpler, but one mistake leaks data.
- **A schema or database per company:** stronger separation, but every migration and backup would run once per company. Possible later for a client that demands it.

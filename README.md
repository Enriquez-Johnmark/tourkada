# Tourkada

A platform for tour operators in the Philippines. Each company gets its own web address, staff portal and private data. Built with [Laravel for Rust](https://laravel.com/rust/docs), PostgreSQL, Inertia, React, TypeScript, Tailwind and shadcn/ui.

Guests pay the company directly and show the receipt. Paying online comes next. The [roadmap](docs/planning/ROADMAP.md) shows what comes next.

## What works now

**For the Tourkada team**, at `admin.<domain>`

- Add a company and invite its first Admin by email.
- Suspend, reinstate, close and reopen companies.
- See an audit log of these changes.

**For each company**, at `<company>.<domain>`

- Sign in, sign out and forgotten passwords, with a limit on repeated guesses.
- Four roles: Admin, Manager, Field staff and Agent, with two-step sign-in. Admins invite, edit, suspend, sign out and delete staff.
- Tour packages with an itinerary, prices, downpayment policy, guest limits, and draft, published and archived states.
- Departures: a package on a date with its own capacity, minimum and decision date, from draft to scheduled, confirmed and completed, or cancelled with a reason.
- Staff for each departure, with a warning when someone already runs a trip on those days.
- Schedules that create departures on chosen days of the week, and blackout dates when nothing runs.
- A public booking site in the company's own color, with its trips, dates and seats left. Customers book without an account, and the company confirms.
- Customers find their own booking with its reference, and correct details, add guests, or ask for another date or to cancel.
- Messages from customers with answers by email, and a chat while someone is there.
- A blog, and details that help search engines find trips and posts.
- Bookings, guests, seat holds, cancellations with fees, date changes, check-in and reports.
- Agents with affiliate codes, discount requests and referral points.
- Emails to guests, with a copy kept on the booking.
- Company details, brand color, email sender name, booking terms and cancellation policy.
- A setup checklist for new companies.
- An audit log of sign-ins and changes. The database refuses to edit or delete its entries.

## How companies are kept apart

The web address decides which company a request is for. The request then runs in a database transaction where PostgreSQL's row policies allow only that company's rows. A query that forgets to filter by company still can't reach another company's data. The same email address can have a separate account at each company.

## Set up

You need Rust 1.99 or newer, Node.js 24 and PostgreSQL 15 or newer. The database user needs permission to create roles.

1. Create an empty database named `tourkada`.
2. Copy the settings file, then set `DATABASE_URL` in `.env` to your database.

    ```bash
    cp .env.example .env
    ```

3. Install the front-end packages, create the app key and create the tables.

    ```bash
    npm install && npm run build && cargo run -- key:generate && cargo run -- migrate
    ```

    If you ran an earlier version of this project, use `migrate:fresh` instead of `migrate`. It deletes everything in the database.

4. Create the first account for the Tourkada team. It asks for a name, email and password. That person invites the others from the Staff page.

    ```bash
    cargo run -- platform:admin
    ```

5. Start everything, then open http://admin.localhost:8000.

    ```bash
    npm run dev
    ```

For sample companies on your own computer, run `cargo run -- db:seed`. The command refuses to run in production. Every sample account has the password `password`:

| Site | Accounts |
| --- | --- |
| http://admin.localhost:8000 | `owner@example.com` |
| http://red-carabao.localhost:8000 | `admin@example.com`, `manager@example.com`, `field@example.com`, `agent@example.com` |
| http://isla-verde.localhost:8000 | `admin@example.com` |

The team and Admin accounts ask you to set up an authenticator app the first time.

Emails are written to the log until you choose a mail service with `MAIL_MAILER`.

## Before going live

[docs/laravel-cloud.md](docs/laravel-cloud.md) has the steps for Laravel Cloud. On any server:

- Run `cargo run -- platform:check` before each release. It names the settings below that aren't safe, and stops the release.
- Set `APP_ENV=production`, `APP_DEBUG=false` and `APP_URL` to the main domain, such as `https://tourkada.com`.
- Point both the domain and `*.<domain>` at the server, with an HTTPS certificate that covers both.
- Leave `SESSION_DOMAIN` empty, so a sign-in at one company is never sent to another.
- Give the app a plain database login that owns its database and can't skip row policies. `cargo run -- platform:database-login` makes one on an empty database. [Why](docs/planning/HOSTING.md#the-database-login).
- Set `QUEUE_CONNECTION`, `CACHE_STORE` and `SESSION_DRIVER` to `database`.
- Set up a mail service, and keep the queue worker running (`cargo run -- queue:work`). Without it, no email is sent.
- Run `cargo run -- schedule:run` every minute, from cron. It sends reminders, among other things.
- Read [the plan for a data breach](docs/data-breach-plan.md), and try it once.
- If the app runs behind a load balancer, list it with `trust_proxies` in `src/app.rs`. Otherwise the audit log records the load balancer's address, invitation links fail, and all visitors share one limit on bookings and sign-in.

## Tests and checks

[TESTING.md](TESTING.md) has the commands to run before each push, and how we write tests.

## Documents

- [Roadmap](docs/planning/ROADMAP.md): what is done, what comes next and what is on hold.
- [Business rules](docs/planning/BUSINESS-RULES.md), [decisions](docs/planning/DECISION-LOG.md) and [open questions](docs/planning/OPEN-QUESTIONS.md).
- [All documents](docs/README.md).

Coding agents start with [AGENTS.md](AGENTS.md) and [CLAUDE.md](CLAUDE.md).

## License

Tourkada's own code and documents are © 2026 Johnmark Enriquez. All rights reserved: you may not copy, change, share or sell them without written permission.

Some parts belong to others and keep their own licenses:

- The starter files come from Laravel for Rust, under the MIT license in [docs/licenses/laravel-starter.md](docs/licenses/laravel-starter.md).
- The map of the Philippines comes from GSHHG and GeoNames. [docs/licenses/maps.md](docs/licenses/maps.md) says how.
- The agent skills are listed with their licenses in [.agents/skills/README.md](.agents/skills/README.md).

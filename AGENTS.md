# Tourkada application

Tourkada is a platform for tour operators in the Philippines. Many companies share one database, and **one company must never see another company's data**. The app is Laravel for Rust (`laravel-rust =0.4.0`), Inertia v3 with React 19, TypeScript, Tailwind 4 and shadcn/ui, on PostgreSQL 15 or newer with forced row-level security.

The plan is in `docs/planning/`: `ROADMAP.md` (work items), `BUSINESS-RULES.md`, `DECISION-LOG.md`, `GLOSSARY.md` and `OPEN-QUESTIONS.md`.

## Layout

- `src/app.rs`: application setup (migrations, auth, routing and middleware).
- `src/tenancy.rs`: **the company guard**. Works out which company a request is for, and limits the database to that company's rows.
- `src/philippine_time.rs`: today's date and the moment of a date and time in the Philippines, for the office. The server's clock is UTC, so never take "today" from it.
- `src/time_zones.rs`: the clocks of other countries. A trip follows its own: use `departure.leaves_at()` and `departure.today()` for anything about one trip.
- `src/routes/web.rs`: routes, grouped by who may open them.
- `src/http/handlers/`: request handlers, one file per resource.
- `src/http/handlers/public/`: the booking site, for customers without an account. It starts at `/`, and the staff pages at `/portal`.
- `src/http/middleware/`: `browser.rs` says what browsers may run and keep, `site.rs` enters the company, `staff_access.rs` checks roles, `handle_inertia_requests.rs` shares props with every page.
- `src/http/handlers/welcome.rs`: Tourkada's own website, on the main address. It says only what is true today, so change it when a feature comes or goes.
- `src/actions/`: rules that span several steps, such as staff changes, package states, departure states, bookings and seats, company changes and the audit log.
- `src/models/`: models, with their factories and policies in the same file.
- `src/listeners/`: records sign-in events in the audit log.
- `src/jobs/`: work for the queue. `src/console/schedule.rs` says what runs by itself, and when.
- `src/mail.rs`: emails. Their templates are in `resources/views/mail/`.
- `src/config/`: configuration structs.
- `src/console/`: console commands, such as `platform:admin`, `platform:reset-two-step` and `platform:sign-everyone-out`. `platform:check` stops a release with unsafe settings, so add each new one there.
- `src/connection.rs`: what a limit counts as one visitor's connection. Never use `request.ip()` for that.
- `src/countries.rs`: the names of countries, and how they read in a sentence.
- `src/csv.rs`: spreadsheet files, safe from formulas typed by guests.
- `src/pictures.rs`: uploaded pictures, redrawn and kept in a folder per company. Upload through it, never straight to storage.
- `src/readable_code.rs`: random codes that people copy by hand, such as booking references.
- `src/exchange_rates.rs`: guide rates for guests from abroad. Never charge or count anything with them.
- `src/gateways.rs`: the payment providers. `actions::online_payments` and `actions::online_refunds` use it, and nothing else does.
- `src/smtp.rs`: sending through a company's own email service. `actions::email_accounts` uses it, and nothing else does.
- `src/help.rs`: which help topic belongs to which page and role. The texts are in `resources/help/`.
- `src/videos.rs`: the links of videos on YouTube and Vimeo.
- `src/rules.rs`: validation rules used by several forms, such as phone numbers, TINs and countries.
- `src/testing.rs`: the test application and the company most tests use.
- `database/migrations/` and `database/seeders/`: tables, and sample data for local use.
- `resources/css/app.css`: colors, fonts and the themes of the booking site. `resources/js/lib/themes.ts` describes each theme.
- `resources/js/`: pages, layouts, components (shadcn/ui in `components/ui/`) and `lib/`.
- `resources/maps/`: the coast and the places of the Philippines, and a smaller file for each other country, for the map of a trip. `scripts/map-data.py` makes them.
- `public/offline.js`: shows a kept check-in page where there is no signal. `resources/js/lib/kept-pages.ts` decides what a phone keeps, and `lib/marks.ts` sends what a guide marked there.
- `tests/`: feature and database tests (`#[laravel::test]`).
- `scripts/`: the checks that GitHub runs.
- `docs/`: the plan and decision records. Not part of the framework's layout.

## Commands

- Everything before a push: `scripts/check.sh`. `TESTING.md` lists each check.
- Tests: `cargo test` (one file: `cargo test --test tenancy`). They need PostgreSQL. See `TESTING.md`.
- Rust: `cargo fmt` and `cargo clippy --all-targets -- -D warnings`.
- Browser: `npm run build && scripts/check-browser.sh`, after a change to a page. Every page must be opened in `tests/browser/`.
- Front end: `npm run types:check`, `npm run check` (`npm run check:fix` to fix) and `npm run build`.
- App commands: `cargo run -- <command>`, for example `cargo run -- migrate` or `cargo run -- route:list`.

## Business rules

- Requests run inside `tenancy::within`, where PostgreSQL row policies hide every other company's rows. Jobs and commands must call it themselves.
- A new table that holds a company's records needs a `company_id` column, and its migration must run `SELECT isolate_by_company('table_name')`. Make unique columns unique per company. Refer to another company table with a foreign key that includes `company_id`, as `departures` does, because foreign keys ignore row policies.
- Database listeners must use `#[listener(at_dispatch)]`, because work that waits for the commit runs outside `tenancy::within`.
- Role `platform_admin` belongs to no company and must never see a company's business records. Role `support` is their account at a company during a visit that an Admin allowed (D-050). The staff pages are shared: on the team's own site they manage the team.
- Store money as whole centavos in `i64` columns named `*_centavos`. Prices are in Philippine pesos only.
- Show dates and times in Philippine time (`Asia/Manila`), with `formatDay` for calendar days and `formatDateTime` for moments. Give `formatTime` the `time_zone` of the trip, so that a trip abroad says whose time it is.
- A new company table also needs a file in `src/actions/data_exports.rs`, without its secrets. A test counts them.
- Change records inside `actions::atomically`, not `db::transaction`, which overflows the stack when one runs inside another.
- Write an audit entry with `actions::audit` in the same transaction as every change to staff or business data.
- A password alone never signs in someone with two-step sign-in. Every way to start a session must go through `sessions::store` or ask for a code as `two_step_challenges.rs` does. Portal routes stay inside the `require_two_step` group.
- Bookings that a company brings along come in only through `actions::imports`.
- An office note on a booking is only for Managers and Admins, never for guests, agents or field staff.
- Agents are outsiders. Their pages are in `src/http/handlers/agent/`, and every route with a booking stays inside `require_own_booking`. Never send them what the office keeps to itself.
- A new staff page needs help about it: a text in `resources/help/`, or its address at a topic in `src/help.rs`. When a page changes, change its help too.
- New portal routes go inside the `require_agent`, `require_company_staff`, `require_manager`, `require_admin`, `require_staff_manager` or `require_platform_admin` group in `src/routes/web.rs`, or need their own check. Add each new route to `ROUTES` in `tests/isolation.rs`.
- Money changes only through `actions::payments`, which locks the departure and the booking first. What is owed is worked out by `Money::of`, never stored. Accepted payments never change; a refund is a row of its own.
- An online payment counts only through `online_payments::check`, which asks the provider. Never believe a browser, a return address or a message. A provider's key never goes to a page, a log or an export.
- Money goes back online only through `actions::online_refunds`. It tells the provider once, and after that only asks what became of it.
- `actions::payment_matching` compares online payments with the provider. It never writes a refund down by itself, because someone may have done so under another name (BR-22).
- A gift voucher is money: it never expires, and only `payments::use_voucher` and `payments::put_back_on_vouchers` move it, after they lock it (BR-20). What it paid goes back onto it, never out as cash. Its code pays, so never put one in a log, an address or the audit log.
- Tourkada makes no tax invoice, and never calls anything of ours an invoice or an official receipt (BR-21). `actions::invoices` keeps only the number of one that the company made, and `my_receipts.rs` shows a payment receipt with the sentence that the BIR asks for. Never change that sentence.
- A receipt is private. Send it only through `payments::show`, and never tell a page its file name.
- Take seats only through `actions::seats::reserve`, after `actions::departures::lock` and in the same transaction. `tests/seat_races.rs` proves it with real simultaneous requests.
- A whole boat has a departure of its own for one group (`boat_id`), made only by `actions::boats::plan`. Give a boat a trip or a closed day only after `actions::boats::lock`, and never let a boat with a group have anything else on the same days (BR-18c). `tests/seat_races.rs` proves it.
- A ride is a private van with its driver, for one group. It keeps its price and terms in a package with `is_ride`, so list a company's trips with `TourPackage::trips()`, never `query()`. Its departure has `busy_from` and `busy_until`, and is made and moved only by `actions::rides`, which locks the van first (BR-19c). `tests/seat_races.rs` proves it.
- The booking site is open to everyone, so never send it what the office keeps to itself, such as why a trip was cancelled. Book there only through `actions::online_bookings`.
- Email a guest only through `actions::guest_emails::queue`, which keeps a copy with the booking and tries again when it fails. Say in `still_true` when a new kind is out of date. Only a one-time code, the notice about a changed address, the email to someone on a waiting list, the email about a gift voucher and news go out without a copy.
- Send whatever a guest gets with `email_accounts::queue` or `email_accounts::send`, so it comes from the company's own service. Emails to staff use `mail::to` and never depend on it.
- News goes only to someone with `confirmed_at` in `subscribers`, through `actions::news`. Having booked is never a yes.
- Visits are only counted, in `actions::visits`. Never keep anything about who came.
- A private departure is a secret of the office and whoever has its link. Leave it out of everything that guests or agents see, as `tests/private_trips.rs` checks.
- Every public form that sends an email or takes a seat needs a limit, per connection and per booking or address.
- A private note never reaches a customer. The customer's pages read only the kinds of message they may see, and only an answer is ever emailed.
- A new public page needs a title, a description and a place in `public/search_engines.rs`. Any other page stays inside a route group with `Robots::None`.
- Pages load nothing from another address, except a video after a guest presses play (`src/videos.rs`), and an inline script never runs (`src/http/middleware/browser.rs`).
- Draw text that someone wrote in Markdown only with `components/post-text.tsx`.
- Customers without an account change a booking only behind `require_verified_booking`, and handlers there take the booking from `my_bookings::verified`, never from the address. Pass no actor, and the audit log says "The customer".
- Keep guests' birthdays, addresses, emails and phone numbers out of logs, errors and the audit log. The audit log only names the details that changed.
- A phone keeps a page only while the server sends `kept_until` with it (D-094). Never keep a page of the office there.
- A new column for something personal, or a new place where someone types, must also be cleared in `actions::guest_details`. Encrypt birthdays, addresses and the like with `Encrypted`, and list such a column in `ENCRYPTED` in `data_exports.rs`.
- Booking, seat, cancellation and agent rules are in `docs/planning/BUSINESS-RULES.md`. Never invent one: if it isn't there, ask the owner.

## Conventions

- **Read the installed framework docs before using a framework API.** `node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs` prints their folder. Never guess from Laravel (PHP) or other Rust frameworks.
- Follow the pattern of sibling files. Organize by domain, and don't add a folder for a single file.
- Keep handlers lean and resource-oriented (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, add a small sub-resource handler, as `package_publications.rs` does.
- Write direct, idiomatic Rust without speculative layers. Comments explain a *why* that isn't obvious, never what the code does.
- Tests cover app behavior through HTTP where possible. Show that a new test fails when the code it guards is broken.
- Never edit a migration that is already on `main`. Write a new one.
- Never weaken a check to make it pass: no ignored test, disabled lint or loosened assertion. Fix the cause.
- Upgrades follow `UPGRADING.md`, one at a time and never with a feature.
- **Brainstorming goes through the grilling skills** (`/grill-me`, `/grill-with-docs`). Look facts up yourself. Put decisions to the owner one at a time, each with a recommended answer, and build nothing until the owner confirms. The glossary is `docs/planning/GLOSSARY.md`, and decisions are D-numbered rows in `docs/planning/DECISION-LOG.md`.
- **UI and UX work goes through `impeccable`.** Read `PRODUCT.md` and `DESIGN.md`, then the skill's `reference/craft-floor.md`, before any UI edit. Its launcher programs are not in this repository, so follow its "Launcher unavailable" path.

## Skills

Skills live in `.agents/skills/`. Claude Code finds them through links in `.claude/skills/`. `.agents/skills/README.md` says where they come from.

**Load the matching one when you work on:**

- `tourkada-company-isolation`: company data, tables, routes, jobs or web addresses.
- `writing-laravel-rust-apps`: framework docs, structure, handlers and style.
- `database-and-models`: queries, migrations, models and factories.
- `validation-and-input`: input and query structs, and validation rules.
- `auth-and-authorization`: sign-in, sessions, roles and policies.
- `queues-and-workflows`: jobs, workflows, events, listeners and schedules.
- `testing-laravel-rust-apps`: feature tests, fakes and factories.
- `inertia-frontend`: pages, forms, shared props and front-end checks.
- `upgrading-laravel-rust`: moving to a new `laravel-rust` release.
- `ai-sdk`: AI features. None are planned.
- `impeccable`: UI and UX design, critique and polish.
- `tdd`: building or fixing something test-first.
- `diagnosing-bugs`: hard bugs and slow code.
- `codebase-design`: module boundaries and interfaces.
- `domain-modeling`: the glossary and decision records.
- `grilling`: testing a plan with one question at a time.
- `prototype`: a throwaway build that answers a design question.
- `research`: questions that need primary sources.
- `writing-for-agents`: changing skills, `AGENTS.md` or `CLAUDE.md`.
- `wizard`: steps only a person can do, such as setting up an outside service.
- `pr`: pull request text. Not used while work goes straight to `main`.

**Started by the owner, by name:**

- Plan: `/grill-me`, `/grill-with-docs`, `/to-spec`, `/to-tickets`, `/wayfinder`, `/to-questionnaire`.
- Build: `/implement`, `/implement-spec`, `/improve-codebase-architecture`.
- Track and hand over: `/triage`, `/handoff`, `/retro`, `/wait-what`.
- Learn: `/ask-matt` (which skill to use), `/teach`.
- Set up: `/setup-matt-pocock-skills`. Already done; its answers are below.

## Agent skills

### Issue tracker

`docs/planning/ROADMAP.md` holds the work items. Smaller tickets for one item are GitHub issues. See `docs/agents/issue-tracker.md`.

### Triage labels

The five default labels. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context, with the glossary in `docs/planning/`. See `docs/agents/domain.md`.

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
| `tests/support.rs` | Visits by the Tourkada team that a company allowed, and how they end |
| `tests/team.rs` | The Tourkada team managing itself |
| `tests/tenancy.rs` | Companies can't reach each other through sessions, addresses, links or the database |
| `tests/isolation.rs` | Every route, opened with another company's records, as each role and signed out |
| `tests/companies.rs` | The Tourkada team's site, new companies, suspension, settings and the front door |
| `tests/access.rs` | Sign-in, blocked guesses, limits per connection, password links and which role opens which page |
| `tests/account.rs` | Your own name and password |
| `tests/two_step.rs` | Two-step sign-in: codes, recovery codes, resets and who must use it |
| `tests/staff.rs` | Invitations, suspension, removal and limits on Admins |
| `tests/packages.rs` | Prices, downpayment rules, required details and package states |
| `tests/pictures.rs` | Logos and photos: what is accepted, how it is redrawn, and that it opens only at its own company |
| `tests/messages.rs` | Conversations with customers: who may open one, answers and private notes, emails, and the chat |
| `tests/blog.rs` | Blog posts: drafts, scheduled posts, categories and tags |
| `tests/search_engines.rs` | Titles, descriptions, the sitemap, and pages that stay out of search results |
| `tests/my_booking.rs` | A customer's own booking: finding it, the emailed code, corrected details, added guests, another date, cancelling and limits |
| `tests/booking_site.rs` | The public site: which trips and dates appear, booking without an account, the terms, false bookings and affiliate codes |
| `tests/date_changes.rs` | Moving or cancelling a departure: held seats, answers by link or phone, refunds without a fee, and silence |
| `tests/departure_alerts.rs` | One email to the Managers when a trip is below its minimum on its decision date |
| `tests/departures.rs` | Dates in Philippine time, seats, and the only status changes that are possible |
| `tests/browser_rules.rs` | What browsers may run and keep, compression, and the main photo of a trip |
| `tests/guest_details.rs` | Encryption of private details, and finding, downloading and deleting what is kept about a guest |
| `tests/data_exports.rs` | The download of everything a company owns, and its link |
| `tests/departure_calendar.rs` | The calendar and the list show the same departures and numbers |
| `tests/departure_staff.rs` | Who runs a departure, and warnings about two trips at once |
| `tests/referrals.rs` | What each agent brought in, and their points |
| `tests/reports.rs` | Totals, the chosen period and the download |
| `tests/schedules.rs` | Departures created by a schedule, never twice, and blackout dates |
| `tests/bookings.rs` | Taking, holding, confirming and cancelling bookings, their history and search |
| `tests/discounts.rs` | Affiliate codes, and discounts that agents ask for |
| `tests/guest_emails.rs` | Confirmations, messages, reminders and changes to a trip: who gets them, once, and what happens when one fails |
| `tests/guest_lists.rs` | Who is on a guest list, and that every export is recorded |
| `tests/cancellation_fees.rs` | The fee table, its limits in Philippine time and what each booking keeps |
| `tests/cancellation_requests.rs` | Requests to cancel confirmed guests, and their answers |
| `tests/check_ins.rs` | What a guide sees and marks on the day, and overriding a no-show |
| `tests/seat_races.rs` | Many people taking the last seat at the same moment. It commits to its own database, named like yours with `_races` at the end |
| `tests/agents.rs` | What agents may do, and that each reaches only their own bookings |
| `tests/audit_log.rs` | History, its filters, and the database refusing to change it |

## In a browser

`scripts/check-browser.sh` starts the app with fresh sample data and opens it in Chromium, at a desktop size and at 390px wide. The tests are in `tests/browser/`. Run it after a change to a page, once `npm run build` has finished. Add a file name to run only that file.

- `pages.spec.ts` opens every page each person can reach, and looks for accessibility problems and anything wider than the screen.
- `tasks.spec.ts` does the main tasks with the keyboard only.
- `every-page.spec.ts` fails when a file in `resources/js/pages/` was never opened. Add a new page to one of the two files above.
- `speed.spec.ts` fails when a first visit to the booking site downloads too much, or asks another company for something.
- `support.ts` holds the helpers. Emails are read from the app's log.

## Before each push

```bash
scripts/check.sh
```

GitHub runs these on every push to `main`, and once a week. If one fails, the next commit is the fix.

| Check | Fails when |
| --- | --- |
| `scripts/check-ignored-tests.sh` | A test is switched off |
| `scripts/check-instructions.py` | A document or skill names a file, link, script or test that doesn't exist |
| `scripts/check-migrations.sh` | A migration or the sample data needs a database superuser, a new server's own login isn't made or can skip row policies, a company table shows its rows, or the audit log can be rewritten |
| `scripts/check-coverage.py` | Tests cover less of the code than before. GitHub only |
| `scripts/check-browser.sh` | A page has an accessibility problem, doesn't fit a phone or was never opened, or a main task stops working. Not in `check.sh`, because it takes about two minutes |
| `cargo deny check` | A Rust package has a known problem, or a licence that `deny.toml` doesn't allow. GitHub only |
| `npm audit` | A front-end package has a serious known problem. GitHub only |
| Gitleaks | A secret is anywhere in the history. GitHub only |
| CodeQL | Never. Its findings are in the repository's Security tab |

`scripts/check-the-checks.sh` proves that these checks can fail: it plants a mistake for each and expects it to be caught. GitHub runs its three parts (`code`, `browser` and `coverage`) side by side, weekly and when a check changes.

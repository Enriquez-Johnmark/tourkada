# Roadmap and work items

Every piece of work on Tourkada, from the first line of code to launch. This file is the work tracker: it says what is done, what comes next and what is on hold.

**Now:** 156 work items: 136 done, 5 partly done, 13 pending and 2 on hold.
**Next:** the owner tries Laravel Cloud (W14.1, [steps](../laravel-cloud.md)).

There are no dates. The order comes from stages, gates and what each item depends on.

## Contents

1. [How to read this](#1-how-to-read-this)
2. [Rules for every work item](#2-rules-for-every-work-item)
3. [Stages](#3-stages)
4. [Gates](#4-gates)
5. [Index](#5-index)
6. [Work items](#6-work-items)
7. [Quality track](#7-quality-track)
8. [Definition of done](#8-definition-of-done)
9. [Keeping this true](#9-keeping-this-true)

## 1. How to read this

| Prefix | Means | Where |
| --- | --- | --- |
| `W` | Work item: `W<stage>.<number>` | This file |
| `Q` | Quality work that runs across all stages | [Section 7](#7-quality-track) |
| `BR` | Business rule | [BUSINESS-RULES.md](BUSINESS-RULES.md) |
| `D` | Decision | [DECISION-LOG.md](DECISION-LOG.md) |
| `OQ` | Question for the owner | [OPEN-QUESTIONS.md](OPEN-QUESTIONS.md) |

Numbers are permanent. A new item takes the next free number in its stage, and a dropped item keeps its number.

| Status | Means |
| --- | --- |
| **Done** | Every acceptance box is checked, and the code is on `main` |
| **Partly done** | Some boxes are checked. The item says what is left |
| **Pending** | Not finished, whether or not it has started |
| **On hold** | Must not be built until the owner reopens it (D-005, D-114) |

An item that waits for an answer names the question, such as OQ-003, under "Depends on" or "Rules".

## 2. Rules for every work item

1. **Companies stay apart.** Every new company table is isolated, and another company's record answers 404 (D-003).
2. **A seat is never sold twice.** Anything that takes a seat checks and holds it in one transaction (BR-14b).
3. **Every change is recorded** in the audit log or the booking's history, in the same transaction.
4. **Money counts once.** Only someone who saw it arrive accepts a payment, and accepted money never changes (BR-5d).
5. **Phone first for guests and field staff**, and usable on a phone for everyone else.
6. **Guest details are private.** They never appear in logs, web addresses, error reports or the public repository.
7. **Checks pass before every push** (`TESTING.md`).

## 3. Stages

| Stage | Theme | Ends with | Status |
| --- | --- | --- | --- |
| 0 | Foundation | The project runs, is checked and is written down | Done |
| 1 | Companies | Many companies use one app without seeing each other | 14 of 18 done, 1 on hold |
| 2 | Staff and security | The right people can get in, and every change is known | Done |
| 3 | Packages | A company describes what it sells | 12 of 12 done |
| 4 | Departures | Tours get dates and seats | 8 of 10 done |
| 5 | Bookings by staff | Staff take bookings without selling a seat twice | Done |
| 6 | Public booking site | Guests find a tour and book it | 23 of 24 done |
| 7 | Manage My Booking | Guests help themselves without an account | Done |
| 8 | Changes and cancellations | Plans change without losing guests | Done |
| 9 | Field staff | The day itself runs from a phone | Done |
| 10 | Agents | Agents bring and manage their own customers | 5 of 6 done, 1 on hold |
| 11 | Emails and support | Guests hear from the company and can reach it | 5 of 12 done, 3 partly done |
| 12 | Content and reports | Guests find the company, and the company sees how it is doing | Done |
| 13 | Payments | Guests pay in the app | 6 of 9 done |
| 14 | Launch | Real companies and guests can rely on it | 1 of 7 done, 1 partly done |
| 15 | Growth | Companies sell in more places and languages | Pending |
| 16 | Boats and vans | Companies rent out a whole boat or van | Done |

```mermaid
flowchart TD
    S1["1 Companies"] --> S4["4 Departures"]
    S2["2 Staff and security"] --> S3["3 Packages"]
    S3 --> S4
    S4 --> S5["5 Bookings by staff"]
    S5 --> S9["9 Field staff"]
    S5 --> S10["10 Agents"]
    S5 --> S8["8 Changes and cancellations"]
    S11["11 Emails and support"] --> S8
    S5 --> G1{{"Gate 1: staff use it"}}
    S14["14 Launch"] --> G1
    G1 --> G2{{"Gate 2: guests book"}}
    S5 --> S6["6 Public booking site"]
    S6 --> S7["7 Manage My Booking"]
    S6 --> S12["12 Content and reports"]
    S7 --> G2
    S8 --> G2
    G2 --> S13["13 Payments"]
    S13 --> G3{{"Gate 3: guests pay"}}
```

A stage may start before the one above it ends. A gate never moves: nobody new uses the app until its gate is passed.

## 4. Gates

These gates are proposed. The owner confirms them, and signs each one when it is passed.

### Gate 1: Red Carabao's staff use it for real departures

- [ ] Stages 4 and 5 are done, and W1.8.
- [ ] Staff can sign in with two steps (W2.5), and emails are delivered (W11.1).
- [ ] Hosting, backups and alerts work (W14.1 to W14.3), and the two-company check is done (W14.4).
- [ ] Guest details are protected (W14.5), and a lawyer has read the privacy policy (W14.6).

### Gate 2: guests book on a company's public site

- [ ] Gate 1 is passed, and the owner agrees to open before payments (D-056).
- [ ] Stages 6 and 7 are done, except the affiliate code field (W6.6), and W8.3 to W8.5.
- [ ] Q3, Q4 and W14.7 are done.

### Gate 3: guests pay in the app

- [ ] OQ-018 to OQ-023 are answered.
- [ ] Stage 13, refunds (W8.6) and balances on arrival (W9.3) are done.

## 5. Index

**Stage 0: Foundation**

| ID | Work item | Depends on | Status |
| --- | --- | --- | --- |
| [W0.1](#w01-app-skeleton) | App skeleton | — | Done |
| [W0.2](#w02-plan-and-working-instructions) | Plan and working instructions | W0.1 | Done |

**Stage 1: Companies**

| ID | Work item | Depends on | Status |
| --- | --- | --- | --- |
| [W1.1](#w11-keep-companies-apart) | Keep companies apart | W0.1 | Done |
| [W1.2](#w12-a-web-address-for-each-company) | A web address for each company | W1.1 | Done |
| [W1.3](#w13-add-suspend-and-close-companies) | Add, suspend and close companies | W1.2 | Done |
| [W1.4](#w14-invite-a-companys-first-admin) | Invite a company's first Admin | W1.3, W2.3 | Done |
| [W1.5](#w15-company-settings-and-brand-color) | Company settings and brand color | W1.2 | Done |
| [W1.6](#w16-file-storage-and-company-logo) | File storage and company logo | W1.5, OQ-003 | Done |
| [W1.7](#w17-setup-checklist) | Setup checklist | W1.5, W3.3 | Done |
| [W1.8](#w18-check-every-route-for-leaks) | Check every route for leaks | W1.1 | Done |
| [W1.9](#w19-tourkada-team-page) | Tourkada team page | W1.3, W2.5 | Done |
| [W1.10](#w110-support-access-to-a-company) | Support access to a company | W1.9 | Done |
| [W1.11](#w111-a-companys-own-web-address) | A company's own web address | W1.2, W14.1 | Pending |
| [W1.12](#w112-self-sign-up) | Self sign-up | W1.7, W1.13 | Pending |
| [W1.13](#w113-plans-and-limits) | Plans and limits | W1.3, OQ-011 | Pending |
| [W1.14](#w114-data-export-for-a-company) | Data export for a company | W5.8 | Done |
| [W1.15](#w115-subscription-billing) | Subscription billing | W1.13 | On hold |
| [W1.16](#w116-tourkadas-own-website) | Tourkada's own website | W14.1 | Done |
| [W1.17](#w117-bring-packages-and-bookings-along) | Bring packages and bookings along | W5.8 | Done |
| [W1.18](#w118-help-and-news-for-companies) | Help and news for companies | W1.9 | Done |
| [W1.19](#w119-a-menu-and-settings-that-are-easy-to-find) | A menu and settings that are easy to find | W1.4 | Done |
| [W1.20](#w120-forms-that-are-easy-to-understand) | Forms that are easy to understand | W1.19 | Done |

**Stage 2: Staff and security**

| ID | Work item | Depends on | Status |
| --- | --- | --- | --- |
| [W2.1](#w21-sign-in-and-password-links) | Sign-in and password links | W0.1 | Done |
| [W2.2](#w22-roles) | Roles | W2.1 | Done |
| [W2.3](#w23-manage-staff) | Manage staff | W2.2 | Done |
| [W2.4](#w24-audit-log) | Audit log | W2.1 | Done |
| [W2.5](#w25-two-step-sign-in) | Two-step sign-in | W2.1 | Done |
| [W2.6](#w26-change-your-own-password) | Change your own password | W2.1 | Done |

**Stage 3: Packages**

| ID | Work item | Depends on | Status |
| --- | --- | --- | --- |
| [W3.1](#w31-package-details) | Package details | W2.2 | Done |
| [W3.2](#w32-prices-and-downpayment-rules) | Prices and downpayment rules | W3.1 | Done |
| [W3.3](#w33-draft-publish-and-archive) | Draft, publish and archive | W3.1 | Done |
| [W3.4](#w34-photos) | Photos | W1.6, W3.1 | Done |
| [W3.5](#w35-keep-the-price-and-terms-a-booking-was-sold-with) | Keep the price and terms a booking was sold with | W5.1 | Done |
| [W3.6](#w36-places-and-kinds-of-trips) | Places and kinds of trips | W3.1, W6.2 | Done |
| [W3.7](#w37-extras) | Extras | W3.2, W5.3, W6.5 | Done |
| [W3.8](#w38-copy-a-package) | Copy a package | W3.1 | Done |
| [W3.9](#w39-activity-level-and-highlights) | Activity level and highlights | W3.1, W6.2 | Done |
| [W3.10](#w310-who-a-trip-suits) | Who a trip suits | W3.9 | Done |
| [W3.11](#w311-videos) | Videos | W3.4 | Done |
| [W3.12](#w312-fees-that-go-to-someone-else) | Fees that go to someone else | W3.7 | Done |

**Stage 4: Departures**

| ID | Work item | Depends on | Status |
| --- | --- | --- | --- |
| [W4.1](#w41-departures) | Departures | W3.3 | Done |
| [W4.2](#w42-schedules-and-blackout-dates) | Schedules and blackout dates | W4.1 | Done |
| [W4.3](#w43-calendar-and-list) | Calendar and list | W4.1 | Done |
| [W4.4](#w44-decision-date-alert) | Decision date alert | W4.1, W5.1, W11.1 | Done |
| [W4.5](#w45-assign-field-staff) | Assign field staff | W4.1 | Done |
| [W4.6](#w46-a-price-of-its-own-for-a-date) | A price of its own for a date | W3.2, W4.1 | Done |
| [W4.7](#w47-vans-boats-and-guides) | Vans, boats and guides | W4.5 | Done |
| [W4.8](#w48-dates-still-to-be-decided) | Dates still to be decided | W4.1, W6.9 | Done |
| [W4.9](#w49-how-early-guests-can-book) | How early guests can book | W4.1 | Done |
| [W4.10](#w410-cancel-a-whole-day-for-weather) | Cancel a whole day for weather | W8.2, W11.4 | Done |

**Stage 5: Bookings by staff**

| ID | Work item | Depends on | Status |
| --- | --- | --- | --- |
| [W5.1](#w51-bookings-and-guests) | Bookings and guests | W4.1, W1.8 | Done |
| [W5.2](#w52-seat-holds) | Seat holds | W5.1 | Done |
| [W5.3](#w53-take-a-booking-as-staff) | Take a booking as staff | W5.2 | Done |
| [W5.4](#w54-go-over-capacity) | Go over capacity | W5.2 | Done |
| [W5.5](#w55-confirm-a-booking-by-hand) | Confirm a booking by hand | W5.2 | Done |
| [W5.6](#w56-change-and-cancel-guests) | Change and cancel guests | W5.1 | Done |
| [W5.7](#w57-guest-list) | Guest list | W5.1 | Done |
| [W5.8](#w58-booking-list-and-history) | Booking list and history | W5.1 | Done |
| [W5.9](#w59-requests-and-office-notes) | Requests and office notes | W5.1, W6.5 | Done |
| [W5.10](#w510-customers) | Customers | W5.8 | Done |
| [W5.11](#w511-pick-up) | Pick-up | W5.9, W4.1 | Done |
| [W5.12](#w512-rooms) | Rooms | W5.7 | Done |
| [W5.13](#w513-passenger-list-for-the-coast-guard) | Passenger list for the Coast Guard | W5.7 | Done |

**Stage 6: Public booking site**

| ID | Work item | Depends on | Status |
| --- | --- | --- | --- |
| [W6.1](#w61-site-design-and-shell) | Site design and shell | W1.6, W3.4 | Done |
| [W6.2](#w62-find-a-tour) | Find a tour | W6.1, W4.1 | Done |
| [W6.3](#w63-tour-pages) | Tour pages | W6.1 | Done |
| [W6.4](#w64-live-availability) | Live availability | W6.2, W5.2 | Done |
| [W6.5](#w65-checkout-without-an-account) | Checkout without an account | W6.3, W6.4 | Done |
| [W6.6](#w66-affiliate-code-field) | Affiliate code field | W6.5, W10.3 | Done |
| [W6.7](#w67-reference-and-booking-email) | Reference and booking email | W6.5, W11.1 | Done |
| [W6.8](#w68-ask-for-a-private-trip) | Ask for a private trip | W6.3, W11.6 | Done |
| [W6.9](#w69-waiting-list) | Waiting list | W6.4, W5.2 | Done |
| [W6.10](#w610-promo-codes) | Promo codes | W10.3 | Done |
| [W6.11](#w611-booking-button-for-another-website) | Booking button for another website | W6.5 | Done |
| [W6.12](#w612-prices-in-other-currencies) | Prices in other currencies | W6.3 | Done |
| [W6.13](#w613-calendar-with-prices-and-seats) | Calendar with prices and seats | W6.4 | Done |
| [W6.14](#w614-fuller-trip-page) | Fuller trip page | W6.3, W12.6 | Done |
| [W6.15](#w615-route-map-and-what-each-day-includes) | Route map and what each day includes | W6.14 | Done |
| [W6.16](#w616-a-page-for-each-place) | A page for each place | W3.6, W12.5 | Done |
| [W6.17](#w617-the-first-page-in-the-companys-own-words) | The first page in the company's own words | W6.1, W12.6 | Done |
| [W6.18](#w618-a-companys-own-text-about-a-place) | A company's own text about a place | W6.16, W12.6 | Done |
| [W6.19](#w619-themes-for-the-booking-site) | Themes for the booking site | W6.1, W1.5 | Done |
| [W6.20](#w620-links-to-the-parts-of-a-trip) | Links to the parts of a trip | W6.2 | Done |
| [W6.21](#w621-kinds-of-trips-with-photos) | Kinds of trips with photos | W3.6, W6.1 | Done |
| [W6.22](#w622-a-trip-on-paper) | A trip on paper | W6.2 | Done |
| [W6.23](#w623-where-a-company-runs-trips) | Where a company runs trips | W3.6, W6.16 | Done |
| [W6.24](#w624-our-impact) | Our impact | W12.6 | Done |
| [W6.25](#w625-local-times-and-a-map-for-trips-abroad) | Local times and a map for trips abroad | W6.23, W6.15 | Done |

**Stage 7: Manage My Booking**

| ID | Work item | Depends on | Status |
| --- | --- | --- | --- |
| [W7.1](#w71-find-a-booking) | Find a booking | W6.5 | Done |
| [W7.2](#w72-one-time-code) | One-time code | W7.1, W11.1 | Done |
| [W7.3](#w73-change-guest-details) | Change guest details | W7.2 | Done |
| [W7.4](#w74-ask-for-another-date) | Ask for another date | W7.2 | Done |
| [W7.5](#w75-ask-to-cancel) | Ask to cancel | W7.2, W8.4 | Done |
| [W7.6](#w76-ticket-and-calendar) | Ticket and calendar | W7.2, W9.2 | Done |
| [W7.7](#w77-waiver) | Waiver | W7.2 | Done |

**Stage 8: Changes and cancellations**

| ID | Work item | Depends on | Status |
| --- | --- | --- | --- |
| [W8.1](#w81-move-or-merge-a-departure) | Move or merge a departure | W5.1, W11.1 | Done |
| [W8.2](#w82-guests-answer-by-link) | Guests answer by link | W8.1 | Done |
| [W8.3](#w83-cancel-a-departure) | Cancel a departure | W5.6, W11.1 | Done |
| [W8.4](#w84-cancellation-fees) | Cancellation fees | W3.5, W5.6 | Done |
| [W8.5](#w85-cancellation-requests) | Cancellation requests | W8.4 | Done |
| [W8.6](#w86-refunds) | Refunds | W8.5, W13.1 | Done |

**Stage 9: Field staff**

| ID | Work item | Depends on | Status |
| --- | --- | --- | --- |
| [W9.1](#w91-my-departures) | My departures | W4.5, W5.7 | Done |
| [W9.2](#w92-arrived-or-no-show) | Arrived or no-show | W9.1 | Done |
| [W9.3](#w93-collect-balances) | Collect balances | W9.1, W13.6 | Done |
| [W9.4](#w94-work-without-a-signal) | Work without a signal | W9.2 | Done |
| [W9.5](#w95-trip-report) | Trip report | W9.2 | Done |

**Stage 10: Agents**

| ID | Work item | Depends on | Status |
| --- | --- | --- | --- |
| [W10.1](#w101-agent-accounts-and-portal) | Agent accounts and portal | W5.8 | Done |
| [W10.2](#w102-book-for-a-customer) | Book for a customer | W10.1, W5.3 | Done |
| [W10.3](#w103-affiliate-codes) | Affiliate codes | W10.1 | Done |
| [W10.4](#w104-discount-requests) | Discount requests | W10.2 | Done |
| [W10.5](#w105-referrals-and-points) | Referrals and points | W10.3 | Done |
| [W10.6](#w106-agent-credit) | Agent credit | W10.2 | On hold |

**Stage 11: Emails and support**

| ID | Work item | Depends on | Status |
| --- | --- | --- | --- |
| [W11.1](#w111-real-email-delivery) | Real email delivery | W1.5 | Partly done |
| [W11.2](#w112-booking-confirmation) | Booking confirmation | W5.5, W11.1 | Done |
| [W11.3](#w113-reminders-and-change-notices) | Reminders and change notices | W11.1, W5.1 | Done |
| [W11.4](#w114-message-a-departure) | Message a departure | W11.1, W5.7 | Done |
| [W11.5](#w115-email-history) | Email history | W11.1 | Partly done |
| [W11.6](#w116-support-requests) | Support requests | W11.1, W7.2 | Partly done |
| [W11.7](#w117-web-chat) | Web chat | W11.6 | Done |
| [W11.8](#w118-text-messages-and-whatsapp) | Text messages and WhatsApp | W11.1, OQ-014 | Pending |
| [W11.9](#w119-a-companys-own-email-service) | A company's own email service | W11.1 | Done |
| [W11.10](#w1110-group-chat-after-confirmation) | Group chat after confirmation | W11.2 | Done |
| [W11.11](#w1111-meet-again-after-the-trip) | Meet again after the trip | W11.3, W12.5 | Done |
| [W11.12](#w1112-an-email-when-a-guest-cancels) | An email when a guest cancels | W11.2 | Done |

**Stage 12: Content and reports**

| ID | Work item | Depends on | Status |
| --- | --- | --- | --- |
| [W12.1](#w121-blog) | Blog | W6.1 | Done |
| [W12.2](#w122-search-engines) | Search engines | W6.3 | Done |
| [W12.3](#w123-reports) | Reports | W5.8 | Done |
| [W12.4](#w124-sales-reports) | Sales reports | W12.3, W13.6 | Done |
| [W12.5](#w125-reviews) | Reviews | W7.2, W11.1 | Done |
| [W12.6](#w126-about-page-and-common-questions) | About page and common questions | W6.1 | Done |
| [W12.7](#w127-today-page) | Today page | W5.8, W4.4 | Done |
| [W12.8](#w128-costs-and-profit) | Costs and profit | W12.3 | Done |
| [W12.9](#w129-visits) | Visits | W6.1 | Done |
| [W12.10](#w1210-news-by-email) | News by email | W11.1 | Done |

**Stage 13: Payments**

| ID | Work item | Depends on | Status |
| --- | --- | --- | --- |
| [W13.1](#w131-payment-provider-and-each-companys-account) | Payment provider and each company's account | W6.5 | Done |
| [W13.2](#w132-pay-at-checkout) | Pay at checkout | W13.1 | Done |
| [W13.3](#w133-payment-links) | Payment links | W13.1 | Done |
| [W13.4](#w134-transfer-with-proof) | Transfer with proof | W13.6 | Done |
| [W13.5](#w135-pay-for-added-guests) | Pay for added guests | W13.6 | Done |
| [W13.6](#w136-payment-history-and-balance) | Payment history and balance | W5.1 | Done |
| [W13.7](#w137-receipts-invoices-and-vat) | Receipts, invoices and VAT | W13.6 | Done |
| [W13.8](#w138-disputes-and-matching) | Disputes and matching | W13.1 | Done |
| [W13.9](#w139-gift-vouchers) | Gift vouchers | W13.2 | Done |

**Stage 14: Launch**

| ID | Work item | Depends on | Status |
| --- | --- | --- | --- |
| [W14.1](#w141-hosting-and-web-addresses) | Hosting and web addresses | W0.1 | Partly done |
| [W14.2](#w142-backups) | Backups | W14.1 | Pending |
| [W14.3](#w143-error-and-downtime-alerts) | Error and downtime alerts | W14.1 | Pending |
| [W14.4](#w144-two-company-check-by-hand) | Two-company check by hand | W14.1, W1.8 | Pending |
| [W14.5](#w145-protect-guest-details) | Protect guest details | W5.1 | Partly done |
| [W14.6](#w146-privacy-policy-and-terms) | Privacy policy and terms | W14.5 | Pending |
| [W14.7](#w147-speed-security-and-accessibility-review) | Speed, security and accessibility review | W6.7, Q4 | Done |

**Stage 15: Growth**

| ID | Work item | Depends on | Status |
| --- | --- | --- | --- |
| [W15.1](#w151-sell-through-other-travel-sites) | Sell through other travel sites | W6.4, W14.1 | Pending |
| [W15.2](#w152-connect-other-programs) | Connect other programs | W14.1 | Pending |
| [W15.3](#w153-more-languages) | More languages | W6.1 | Pending |

**Stage 16: Boats and vans**

| ID | Work item | Depends on | Status |
| --- | --- | --- | --- |
| [W16.1](#w161-boats) | Boats | W3.4, W6.1 | Done |
| [W16.2](#w162-book-a-whole-boat) | Book a whole boat | W16.1, W5.2, W13.6 | Done |
| [W16.3](#w163-vans-on-their-own) | Vans on their own | W4.7, W13.6 | Done |

## 6. Work items

### Stage 0: Foundation

#### W0.1 App skeleton

**Status:** Done · **Depends on:** — · **Rules:** D-001

**Scope:** Laravel for Rust with Inertia, React, TypeScript, Tailwind, shadcn/ui and PostgreSQL.

- [x] The app builds, migrates an empty database and serves pages.
- [x] Formatting, lint and type checks pass.

#### W0.2 Plan and working instructions

**Status:** Done · **Depends on:** W0.1 · **Rules:** D-023, D-024

**Scope:** Roadmap, business rules, decision log, glossary, open questions, ADRs, `PRODUCT.md`, `DESIGN.md`, `TESTING.md`, `AGENTS.md` and `CLAUDE.md`. Agent skills in one folder.

- [x] Every work item has a status, scope and acceptance criteria.
- [x] Every agreed business rule is in `BUSINESS-RULES.md`.
- [x] Every link between documents works.

### Stage 1: Companies

#### W1.1 Keep companies apart

**Status:** Done · **Depends on:** W0.1 · **Rules:** D-003, ADR 0001

**Scope:** The company guard, row policies on every company table, and tests that try to break them.

- [x] The database refuses to read, change or move another company's rows (`the_database_itself_keeps_companies_apart`).
- [x] A new table without the policy fails a test (`every_company_table_is_isolated`).
- [x] Another company's record answers 404 (`an_admin_cannot_reach_another_companys_records`).
- [x] The app works when its database user is not a superuser. Checked by hand.

#### W1.2 A web address for each company

**Status:** Done · **Depends on:** W1.1 · **Rules:** D-004, ADR 0002

**Scope:** `<company>.<domain>`, `admin.<domain>` for the Tourkada team, and a front door that finds a company.

- [x] An unknown or closed company answers 404.
- [x] A session or email link from one company doesn't work at another.
- [x] Reserved and unusable addresses are refused.

#### W1.3 Add, suspend and close companies

**Status:** Done · **Depends on:** W1.2 · **Rules:** D-009

**Scope:** The Tourkada team's site: list, search, add, suspend, reinstate, close and reopen. Every change is recorded.

- [x] Suspending shuts the site and keeps every record.
- [x] Only the Tourkada team can open these pages.
- [x] The Tourkada team can't open a company's staff, packages or settings.

#### W1.4 Invite a company's first Admin

**Status:** Done · **Depends on:** W1.3, W2.3 · **Rules:** D-009

**Scope:** An invitation when a company is added, and later if its Admins can no longer sign in.

- [x] The link points to the company's own address and works once.
- [x] The company's audit log shows that Tourkada sent it.

#### W1.5 Company settings and brand color

**Status:** Done · **Depends on:** W1.2 · **Rules:** D-025

**Scope:** Contact details, address, tourism accreditation number, brand color, email sender name, booking terms and cancellation policy.

- [x] Only Admins can change them, and each change is recorded.
- [x] A color that makes white text hard to read is refused.

#### W1.6 File storage and company logo

**Status:** Done · **Depends on:** W1.5, OQ-003

**Scope:** Private file storage with a folder per company, and a logo on the portal, emails and booking site.

- [x] A company can never open or guess another company's file (`a_picture_opens_only_at_its_own_company`).
- [x] Only images of an allowed type and size are accepted, checked by their content (`only_real_pictures_of_an_allowed_kind_and_size_are_kept`).
- [x] Replacing or removing a logo is recorded.

**Note:** Files are on the server's own disk. Before launch, choose where they live (OQ-003) and set `FILESYSTEM_DISK`. The code stays the same.

#### W1.7 Setup checklist

**Status:** Done · **Depends on:** W1.5, W3.3

**Scope:** What a new company still has to do, shown until it is done.

- [x] A new company's Admin starts on the checklist.
- [x] Each step links to where it is done and ticks itself.

#### W1.8 Check every route for leaks

**Status:** Done · **Depends on:** W1.1 · **Rules:** D-003

**Scope:** One list of every route and who may use it, and tests that open each one with another company's IDs, as each role and signed out (`tests/isolation.rs`).

- [x] A new route without an entry in the list fails the tests (`every_route_is_listed`).
- [x] Every route with an ID answers 404 for another company's record, and that company's records stay unchanged (`another_companys_ids_answer_404_and_change_nothing`).
- [x] No page or search shows another company's records (`no_page_shows_another_companys_records`).
- [x] Every route answers 403 for a role that may not use it, and changes nothing (`tests/isolation.rs`, one test for each role).
- [x] Every private route sends someone who isn't signed in to the sign-in page (`nothing_private_opens_without_signing_in`).

#### W1.9 Tourkada team page

**Status:** Done · **Depends on:** W1.3, W2.5

**Scope:** Invite, suspend and remove Tourkada team members. Today they are created with the `platform:admin` command.

- [x] The last team member can't be removed (`the_last_team_member_cannot_be_removed`).
- [x] Every change is recorded, in the team's own history (`the_team_invites_a_new_member_who_belongs_to_no_company`).

#### W1.10 Support access to a company

**Status:** Done · **Depends on:** W1.9 · **Rules:** D-009, D-050

**Scope:** A time-limited visit to a company's account, started with a reason.

- [x] The company's audit log shows who came, when, why and what they changed (`the_company_sees_who_came_when_why_and_what_they_changed`).
- [x] Access ends by itself (`a_visit_ends_by_itself`).
- [x] A company can see that a visit is open. Every page says so to its Admins and Managers.

#### W1.11 A company's own web address

**Status:** Pending · **Depends on:** W1.2, W14.1 · **Rules:** ADR 0002

**Scope:** A company's own domain next to its Tourkada address, with an automatic HTTPS certificate.

- [ ] A domain works only after the company proves it owns it.
- [ ] Sign-in, links and emails use the chosen address.

#### W1.12 Self sign-up

**Status:** Pending · **Depends on:** W1.7, W1.13

**Scope:** A company signs itself up.

- [ ] The email address is confirmed before the site opens.
- [ ] Repeated or automated sign-ups are limited.

#### W1.13 Plans and limits

**Status:** Pending · **Depends on:** W1.3, OQ-011

**Scope:** Plans that limit things such as staff or packages.

- [ ] Reaching a limit says what the limit is and what to do.
- [ ] Moving to a smaller plan never deletes anything.

#### W1.14 Data export for a company

**Status:** Done · **Depends on:** W5.8 · **Rules:** D-044

**Scope:** Everything a company owns, in files it can open elsewhere.

- [x] Only an Admin can ask for it, with their password, and the request is recorded (`the_link_is_only_for_an_admin_of_that_company_and_expires`).
- [x] The download link expires and works only for that company.

#### W1.15 Subscription billing

**Status:** On hold · **Depends on:** W1.13 · **Rules:** D-005

**Scope:** Subscriptions, free trials and invoices for companies.

#### W1.16 Tourkada's own website

**Status:** Done · **Depends on:** W14.1 · **Rules:** D-080, D-102

**Scope:** The main address explains Tourkada to tour companies and lets them ask for a demonstration. Prices wait for OQ-011.

- [x] A company can ask for a demonstration, and the Tourkada team is told.
- [x] It claims nothing that isn't true yet.

#### W1.17 Bring packages and bookings along

**Status:** Done · **Depends on:** W5.8 · **Rules:** BR-14q, D-080, D-099

**Scope:** A company that starts reads its packages, coming departures and bookings in from a spreadsheet.

- [x] A mistake in the file is shown by line, and then nothing is saved.
- [x] A seat is never sold twice.

#### W1.18 Help and news for companies

**Status:** Done · **Depends on:** W1.9 · **Rules:** D-080, D-101

**Scope:** Short help pages for staff, and notices from the Tourkada team, such as planned maintenance.

- [x] Every staff page links to help about it.

#### W1.19 A menu and settings that are easy to find

**Status:** Done · **Depends on:** W1.4 · **Rules:** D-121

- [x] The menu shows its pages in a few named groups. On a phone, one button opens it, so a page starts at the top of the screen.
- [x] Someone with four pages or fewer sees them all, without a button.
- [x] Settings is one list of every setting with a line about each. Each setting has a page of its own with one thing to save.
- [x] While customers book on the site, the terms, the policy and the office's email can't be emptied.

#### W1.20 Forms that are easy to understand

**Status:** Done · **Depends on:** W1.19 · **Rules:** D-149

- [x] Every page of the office where someone adds or changes something has the same design: white panels, larger fields, and the explanation next to what it explains.
- [x] A departure and the details of a booking show what is known first. Change opens the form in the same place, with Save and Cancel together.
- [x] Days of an itinerary and optional parts fold up, and say what is inside. One that needs attention opens by itself.
- [x] The whole row of a choice can be pressed.
- [x] A form says when changes aren't saved, and asks before they are lost.
- [x] Every one of these pages works at 390px and with the keyboard only.

### Stage 2: Staff and security

#### W2.1 Sign-in and password links

**Status:** Done · **Depends on:** W0.1

**Scope:** Sign in, sign out, forgotten password and a limit on repeated guesses.

- [x] Repeated guesses are blocked, even when the last one is right.
- [x] An unknown email gets the same answer as a known one.
- [x] Suspended staff can't sign in.

#### W2.2 Roles

**Status:** Done · **Depends on:** W2.1

**Scope:** Admin, Manager and Field staff, each with their own pages.

- [x] Each role opens only its own pages (`each_role_opens_only_its_own_pages`).

#### W2.3 Manage staff

**Status:** Done · **Depends on:** W2.2

**Scope:** Invite, edit, suspend, reinstate, sign out and delete staff.

- [x] An invitation expires after 72 hours and works once.
- [x] Suspending someone ends their open sessions.
- [x] Admins can't remove their own access, so a company always keeps one.

#### W2.4 Audit log

**Status:** Done · **Depends on:** W2.1

**Scope:** Who did what, when and from where, with the old and new values.

- [x] The entry is saved together with the change.
- [x] The database refuses to edit or delete entries.
- [x] Admins can filter and search it.

#### W2.5 Two-step sign-in

**Status:** Done · **Depends on:** W2.1 · **Rules:** D-038 to D-040, D-074

**Scope:** An authenticator app code for Admins and the Tourkada team, with recovery codes. Optional for others.

- [x] An Admin can't skip it (`an_admin_cannot_skip_setting_it_up`).
- [x] A code works once (`a_code_works_once`), and so does each recovery code.
- [x] Another Admin can reset it for someone who lost their phone, and that is recorded (`another_admin_resets_it_for_someone_who_lost_their_phone`).

#### W2.6 Change your own password

**Status:** Done · **Depends on:** W2.1

**Scope:** A page for your own name and password.

- [x] The current password is needed (`changing_your_password_needs_the_current_one_and_signs_out_other_devices`).
- [x] Other devices are signed out (the same test).

### Stage 3: Packages

#### W3.1 Package details

**Status:** Done · **Depends on:** W2.2

**Scope:** Title, summary, itinerary, what is included, meeting point, times, guest limits, booking cutoff and search text.

- [x] Impossible values, such as a minimum above the maximum, are refused.
- [x] An edit records only what changed.

#### W3.2 Prices and downpayment rules

**Status:** Done · **Depends on:** W3.1 · **Rules:** BR-5a, BR-11, BR-12

**Scope:** One standard price, extra rates, and a downpayment as a percentage, an amount or in full.

- [x] Prices are kept to the exact centavo.
- [x] Each downpayment rule can be saved.

#### W3.3 Draft, publish and archive

**Status:** Done · **Depends on:** W3.1

**Scope:** Package states.

- [x] An incomplete package can't be published.
- [x] A published package can't lose what it needs.
- [x] Archived packages leave the main list.

#### W3.4 Photos

**Status:** Done · **Depends on:** W1.6, W3.1

**Scope:** A main photo and a gallery for each package.

- [x] Photos load quickly on a phone. Each is kept in three sizes, and the browser takes the smallest that is sharp.
- [x] Each photo has a text description.
- [x] The order can be changed with the keyboard.

#### W3.5 Keep the price and terms a booking was sold with

**Status:** Done · **Depends on:** W5.1 · **Rules:** BR-11

**Scope:** A copy of the rates, terms and cancellation fees on each booking.

- [x] Changing a package never changes an existing booking (`a_manager_takes_a_booking_with_its_price_and_terms`).
- [x] The cancellation fees are kept too (`a_booking_keeps_the_fees_it_was_sold_with`).

#### W3.6 Places and kinds of trips

**Status:** Done · **Depends on:** W3.1, W6.2 · **Rules:** D-080

**Scope:** A package has a place and kinds, such as Bohol, Diving or For families. Guests search by them.

- [x] Guests find trips
- [x] Only places

#### W3.7 Extras

**Status:** Done · **Depends on:** W3.2, W5.3, W6.5 · **Rules:** D-088, BR-10e, BR-11b

**Scope:** Things to add to a booking for a price, such as a kayak or a private boat, per guest or per booking.

- [x] A booking keeps the price of its extras.
- [x] Extras count in the total, the cancellation fee and the guest list.

#### W3.8 Copy a package

**Status:** Done · **Depends on:** W3.1 · **Rules:** D-080

**Scope:** Start a new package from one that exists.

- [x] The copy is a draft with its own web address, and changing it leaves the first one alone, photos included (`a_copied_package_has_photos_of_its_own`).

#### W3.9 Activity level and highlights

**Status:** Done · **Depends on:** W3.1, W6.2 · **Rules:** D-111

**Scope:** A package says how active the trip is, in five steps, and names its best moments. Guests read both before they book.

- [x] A Manager sets both, and may leave both out (`a_manager_says_how_active_a_trip_is_and_names_its_highlights`).
- [x] The level is on the trip's card and page, in words and not only as a picture (`a trip says how active it is and what is best about it`).
- [x] Changing them emails nobody, because the trip stays the same (`guests_hear_what_changed_about_a_trip_they_booked`).

#### W3.10 Who a trip suits

**Status:** Done · **Depends on:** W3.9 · **Rules:** D-112

**Scope:** A package says who enjoys the trip and who should choose another one. Guests read it under "Is this trip right for you?".

- [x] A Manager writes both lists, and may leave them out (`a_manager_says_who_a_trip_suits`).
- [x] The trip's page shows them together with how active the trip is, and a link to ask the company (`a trip says who it suits`).
- [x] They advise and never stop a booking. Changing them emails nobody (`guests_hear_what_changed_about_a_trip_they_booked`).

#### W3.11 Videos

**Status:** Done · **Depends on:** W3.4 · **Rules:** D-132

**Scope:** A trip shows videos as well as photos.

- [x] A video starts only when a guest presses it, and nothing loads from another site before that (`a video of a trip plays only when a guest presses it`).

#### W3.12 Fees that go to someone else

**Status:** Done · **Depends on:** W3.7 · **Rules:** D-130

**Scope:** Environmental, lagoon and terminal fees: in the price, or paid on the day.

- [x] A guest sees every fee before they book, and what to bring on the day (`guests_see_the_fees_before_they_book`).
- [x] Reports keep these fees apart from what the company earns (`fees_in_the_price_are_not_what_the_company_earns`).

### Stage 4: Departures

#### W4.1 Departures

**Status:** Done · **Depends on:** W3.3 · **Rules:** BR-6, BR-6a

**Scope:** A departure of a package on a date, with its own capacity, minimum, decision date and status.

- [x] Several departures can share a date without sharing seats (`departures_on_the_same_date_have_their_own_seats`).
- [x] Only the status changes in BR-6a are possible (`only_the_agreed_status_changes_are_possible`).
- [x] Dates and times are in Philippine time (`the_list_changes_day_at_midnight_in_the_philippines`).
- [x] Every change is recorded, with the old and new values.
- [x] The package, date and time are fixed once a departure is scheduled (D-026).
- [x] The database refuses a departure of another company's package.

**Note:** Moving guests is W8.1, and telling them about a cancelled departure is W8.3.

#### W4.2 Schedules and blackout dates

**Status:** Done · **Depends on:** W4.1

**Scope:** Repeating patterns, such as Monday, Wednesday and Friday, that create departures, and dates when nothing runs.

- [x] Running it twice never creates a departure twice (`saving_a_schedule_again_never_creates_a_departure_twice`).
- [x] Changing a schedule leaves confirmed, past and cancelled departures alone (`changing_a_schedule_leaves_decided_departures_alone`).
- [x] Changing a schedule leaves departures with bookings alone (`a_change_leaves_departures_with_bookings_alone`).
- [x] A blackout date warns about departures already on it (`new_blackout_dates_warn_about_departures_already_on_them`).

#### W4.3 Calendar and list

**Status:** Done · **Depends on:** W4.1

**Scope:** Month and list views with filters, showing booked, minimum and maximum guests.

- [x] Both views show the same numbers (`both_views_show_the_same_numbers`).
- [x] The calendar works at 390px wide and with the keyboard. On a phone it lists the busy days instead of a grid.

#### W4.4 Decision date alert

**Status:** Done · **Depends on:** W4.1, W5.1, W11.1 · **Rules:** BR-6, D-016

**Scope:** An alert when a departure hasn't reached its minimum on its decision date.

- [x] Only guests on confirmed bookings count (`managers_hear_once_about_a_trip_below_its_minimum`).
- [x] The Manager gets one alert, not one each day.
- [x] The three choices are to run, move or cancel it.

#### W4.5 Assign field staff

**Status:** Done · **Depends on:** W4.1 · **Rules:** BR-15b

**Scope:** Choose who runs a departure.

- [x] Two departures at the same time for one person show a warning (`the_page_warns_when_someone_already_runs_a_trip_on_those_days`).
- [x] Suspended staff can't be chosen (`suspended_and_other_companies_staff_cannot_be_chosen`).
- [x] Every change is recorded with the names before and after.

**Note:** Any active person of the company can run a departure, not only Field staff. The page that Field staff open on their phone is W9.1.

#### W4.6 A price of its own for a date

**Status:** Done · **Depends on:** W3.2, W4.1 · **Rules:** D-080, BR-11

**Scope:** A departure can cost more or less than its package, such as in Holy Week.

- [x] The booking site and new bookings use the price of the date.
- [x] Bookings that exist keep theirs.
- [x] Someone who read the old price sees the new one before they book.

#### W4.7 Vans, boats and guides

**Status:** Done · **Depends on:** W4.5 · **Rules:** D-089, BR-14k

**Scope:** A list of vehicles and boats with their seats, and who and what is on each departure.

- [x] Nothing and nobody is on two departures at the same time without a warning.
- [x] A departure with more guests than its vehicles have seats says so.

#### W4.8 Dates still to be decided

**Status:** Done · **Depends on:** W4.1, W6.9 · **Rules:** D-124

**Scope:** A trip that is planned but has no day yet.

- [x] A guest can ask to hear when the day is set, and hears it once.
- [x] A trip with a word about when, such as "March 2027", is on the first page under "Coming later".
- [x] The address is deleted after the email, when the guest asks, and after a year.

#### W4.9 How early guests can book

**Status:** Done · **Depends on:** W4.1 · **Rules:** D-123

**Scope:** A company opens a date a number of days before it, such as 30.

- [x] The calendar says when booking opens. Neither guests nor agents can book before.
- [x] The office can always book, and so can the group of a private departure.

#### W4.10 Cancel a whole day for weather

**Status:** Done · **Depends on:** W8.2, W11.4 · **Rules:** BR-2d, BR-7a, D-128

**Scope:** One step for every trip on a day, such as when the Coast Guard closes the port.

- [x] Every booking gets one email, and its guests choose another date or their money back (`bad_weather_cancels_every_trip_of_a_day_at_once`).
- [x] They have time for it, also when the port closes in the morning (`guests_have_three_days_to_choose_after_a_late_cancellation`).

### Stage 5: Bookings by staff

#### W5.1 Bookings and guests

**Status:** Done · **Depends on:** W4.1, W1.8 · **Rules:** BR-1c

**Scope:** The booking with its reference, lead guest, guests and emergency contact.

- [x] A reference can't be guessed from another one (`references_say_nothing_about_each_other`).
- [x] A guest may have one name, and any country's phone and address format (`a_guest_may_have_one_name_and_details_from_any_country`).
- [x] Guests' personal details never appear in logs. The app logs a page's path but never its search or form, and the audit log only names what changed (`personal_details_stay_out_of_the_history`).

**Note:** The hosting in W14.1 must not log the part of an address after `?`, because searches hold names and phone numbers.

#### W5.2 Seat holds

**Status:** Done · **Depends on:** W5.1 · **Rules:** BR-14 to BR-14c, D-012, D-030

**Scope:** Seats held for a limited time and released by themselves.

- [x] Many people taking the last seat at once: exactly one gets it, checked with real simultaneous requests (`tests/seat_races.rs`).
- [x] An expired hold stops counting at once (`a_hold_that_ran_out_frees_its_seats_at_once`). There is no cleanup job to run late, because every count looks at the time.
- [x] A confirmation and an expiry at the same moment never sell the seat twice (`tests/seat_races.rs`).

#### W5.3 Take a booking as staff

**Status:** Done · **Depends on:** W5.2

**Scope:** Bookings from walk-ins, calls and social media, with where they came from.

- [x] A Manager can make a booking on a phone during a call. Only the lead guest's name and one way to reach them are needed (checked at 390px).
- [x] A full departure says so before the form is filled in, in the list of departures and above the form.

#### W5.4 Go over capacity

**Status:** Done · **Depends on:** W5.2 · **Rules:** BR-14d

**Scope:** A Manager books past capacity with a reason.

- [x] The reason is required and recorded (`going_over_capacity_needs_a_reason_that_is_kept`).
- [x] The departure shows that it is over capacity.

#### W5.5 Confirm a booking by hand

**Status:** Done · **Depends on:** W5.2 · **Rules:** BR-14, D-005

**Scope:** How a booking is confirmed while payments are on hold.

- [x] Only a Manager or Admin can confirm (`tests/isolation.rs`, one test for each role).
- [x] A booking whose hold ran out is confirmed only if seats are still free (`a_hold_that_ran_out_frees_its_seats_at_once`), or with a reason to go over capacity.

#### W5.6 Change and cancel guests

**Status:** Done · **Depends on:** W5.1 · **Rules:** BR-2, BR-3

**Scope:** Add, edit or cancel guests, or cancel the whole booking.

- [x] Cancelling some guests leaves the rest unchanged (`cancelling_some_guests_leaves_the_rest_alone`).
- [x] Cancelled seats are free at once (`cancelling_some_guests_leaves_the_rest_alone`).

**Note:** Fees and refunds are W8.4 and W8.6. The lead guest can be cancelled only with the whole booking, or after someone else becomes the lead guest.

#### W5.7 Guest list

**Status:** Done · **Depends on:** W5.1 · **Rules:** BR-15b

**Scope:** View, print and export the guests of a departure.

- [x] Only confirmed guests are listed unless asked otherwise (`the_guest_list_shows_who_is_coming`).
- [x] Each export is recorded (`each_export_is_recorded_and_holds_no_formulas`).
- [x] It prints on A4.

**Note:** The export is a CSV file that Excel opens. It is for Admins and Managers. What Field staff see on the day is W9.1.

#### W5.8 Booking list and history

**Status:** Done · **Depends on:** W5.1

**Scope:** Search bookings, and see everything that happened to one.

- [x] The history shows who, when, and the old and new values (`the_history_shows_who_did_what`). Personal details are only named (D-032).
- [x] Search finds a booking by reference, name, email or phone (`search_finds_a_booking_by_reference_name_email_or_phone`).

#### W5.9 Requests and office notes

**Status:** Done · **Depends on:** W5.1, W6.5 · **Rules:** D-080

**Scope:** Guests write what the company should know, such as food, health or their hotel. The office keeps private notes on a booking.

- [x] Field staff see a guest's request, and a guest or an agent never sees an office note (`a_guide_never_receives_details_that_stay_in_the_office`, `an_agent_keeps_details_up_to_date_but_not_prices`).
- [x] The office is told when a request changes later, without its words (`guests_correct_their_details`).
- [x] Both are encrypted, stay out of the history and are deleted with the guest's details (`personal_details_stay_out_of_the_history`, `guest_details` tests).

#### W5.10 Customers

**Status:** Done · **Depends on:** W5.8 · **Rules:** D-080, D-067

**Scope:** Everyone who booked, found by name, email or number, with their earlier and coming trips.

- [x] Someone who booked before is recognised.
- [x] A new booking can start with their details.

#### W5.11 Pick-up

**Status:** Done · **Depends on:** W5.9, W4.1 · **Rules:** D-080

**Scope:** A package can offer pick-up at places with their times. Guests choose one, and staff get a list in order.

- [x] The pick-up list shows who waits where, and when.
- [x] The reminder tells a guest their own place and time.

#### W5.12 Rooms

**Status:** Done · **Depends on:** W5.7 · **Rules:** D-080

**Scope:** Who shares a room on a trip with a night, with a list for the hotel.

- [x] Every guest is in one room or named as without one.
- [x] The list can be exported.

#### W5.13 Passenger list for the Coast Guard

**Status:** Done · **Depends on:** W5.7 · **Rules:** D-129

**Scope:** A list of everyone on board, ready to print for the port.

- [x] It has only what the port asks for, and only the office and the trip's own staff open it (`the_port_gets_everyone_on_board_and_nothing_else`).

### Stage 6: Public booking site

#### W6.1 Site design and shell

**Status:** Done · **Depends on:** W1.6, W3.4

**Scope:** The look of a company's public site, with its logo, color, contact details and accreditation number.

- [x] The owner approves the design (approved on 2026-12-22, after the other pages were built).
- [x] It passes the accessibility checks with several brand colors (six, in `tests/browser/pages.spec.ts`).

**Note:** The owner asked for a more modern site after seeing the first design, so it was drawn again (D-077). `DESIGN.md` describes it.

#### W6.2 Find a tour

**Status:** Done · **Depends on:** W6.1, W4.1

**Scope:** Choose a date and number of guests, then see the tours that fit.

- [x] Only published packages with open departures appear (`a_visitor_finds_only_trips_with_seats_for_everyone`).

#### W6.3 Tour pages

**Status:** Done · **Depends on:** W6.1 · **Rules:** BR-12

**Scope:** Itinerary, photos, what is included, price and terms.

- [x] The full price is clear before anyone starts to book. The page lists every rate and the fees for cancelling.
- [x] An archived package's page says it is no longer offered (`an_archived_trip_says_so_and_a_draft_stays_hidden`).

#### W6.4 Live availability

**Status:** Done · **Depends on:** W6.2, W5.2 · **Rules:** BR-14b

**Scope:** Seats left, and why a date is unavailable.

- [x] The number always matches what staff see, because both use `seats::taken` (`a_tour_page_says_why_a_date_cannot_be_booked`).
- [x] Full, past the cutoff and not running each say so, and also a date whose guests are asked to move.

#### W6.5 Checkout without an account

**Status:** Done · **Depends on:** W6.3, W6.4 · **Rules:** BR-1, BR-1c, BR-14, D-030

**Scope:** Guest details, terms and the booking itself.

- [x] A mistake never clears what was typed (`a customer books for two`, in the browser).
- [x] The terms and fees must be accepted, and the accepted version is kept (`a_customer_books_without_an_account`, `nobody_accepts_terms_or_prices_that_changed_meanwhile`).
- [x] It says how long the seats are held, and that the company will confirm.
- [x] Automated bookings are limited (`one_person_or_program_cannot_hold_every_seat`).

**Note:** Off until an Admin turns it on in Settings (D-056). Limits and questions are in D-057.

#### W6.6 Affiliate code field

**Status:** Done · **Depends on:** W6.5, W10.3 · **Rules:** BR-10, BR-10a

**Scope:** An optional code at checkout.

- [x] A wrong or expired code says so and doesn't block the booking (`an_affiliate_code_lowers_the_price_and_a_wrong_one_stops_nobody`).

#### W6.7 Reference and booking email

**Status:** Done · **Depends on:** W6.5, W11.1

**Scope:** A page and an email with the reference and what happens next.

- [x] The page can be reloaded without booking twice (`a_booking_can_be_seen_again_but_never_by_someone_else`).

**Note:** The email also goes to the company. Real delivery waits for an email service (OQ-001).

#### W6.8 Ask for a private trip

**Status:** Done · **Depends on:** W6.3, W11.6 · **Rules:** D-080

**Scope:** A family, school or office asks for a trip of their own. The office answers with an offer that can become a booking.

- [x] A request says
- [x] An accepted offer

#### W6.9 Waiting list

**Status:** Done · **Depends on:** W6.4, W5.2 · **Rules:** D-080, BR-14

**Scope:** A guest leaves an email address for a full date and is told when seats are free.

- [x] Freed seats are offered in the order people asked.
- [x] No seat is promised or held by waiting.
- [x] Whoever booked, or whose trip has left, is off the list.
- [x] The office sees who waits, and can take someone off.

#### W6.10 Promo codes

**Status:** Done · **Depends on:** W10.3 · **Rules:** D-080, BR-10, BR-10a

**Scope:** A code of the company itself, without an agent, with dates and a limit on its use.

- [x] A code stops
- [x] The larger

#### W6.11 Booking button for another website

**Status:** Done · **Depends on:** W6.5 · **Rules:** D-080, D-100

**Scope:** A company that has a website already adds a button that opens its trips here.

- [x] The button works on a plain web page and shows only that company.

#### W6.12 Prices in other currencies

**Status:** Done · **Depends on:** W6.3 · **Rules:** D-133, BR-12, D-007

**Scope:** A guide price in the guest's own currency, with the daily rates of the European Central Bank.

- [x] The page says that the price in pesos counts (`a guest also sees prices in their own currency`).
- [x] A failure keeps the last rates for a week at most, and then only pesos show (`a_failure_keeps_the_rates_until_they_are_too_old`).

#### W6.13 Calendar with prices and seats

**Status:** Done · **Depends on:** W6.4 · **Rules:** D-105, BR-11a

**Scope:** Every day that a trip leaves shows its price and the seats left, on the trip's page and for a week on the first page.

- [x] A day shows the lowest price and the most seats of what leaves then (`a_week_shows_the_price_and_seats_of_each_day`).
- [x] A full day leads to the waiting list, and any other day that can't be booked says why.
- [x] Choosing the number of guests shows the total, and the booking form starts with as many places (`a_trip_page_leads_to_booking_for_the_group_and_to_other_trips`).
- [x] Private trips never appear in it.
- [x] It works at 390px wide, with the keyboard and with a screen reader.

#### W6.14 Fuller trip page

**Status:** Done · **Depends on:** W6.3, W12.6 · **Rules:** D-105

**Scope:** What the owner likes on other travel sites ([list](INSPIRATION.md)), as far as we know it already.

- [x] The booking card stays beside the text.
- [x] A trip of more than three days shows the titles first, and each day opens.
- [x] The company's common questions, and up to three other trips, those of the same place first.
- [x] A button sends the trip to friends or copies its link.

#### W6.15 Route map and what each day includes

**Status:** Done · **Depends on:** W6.14 · **Rules:** D-105, D-107

**Scope:** The place, meals and bed of each day, entered with the package, and a map drawn from the places. The map loads nothing from another address.

- [x] A trip shows its number of places, meals and nights at a glance.
- [x] A package without these details still looks complete, also one from before this work (`a_package_from_before_the_route_map_still_works`).
- [x] Each stop has its number on the map and in its day, and a line joins the stops in order.
- [x] Staff find a stop by its name or paste its position from Google Maps, and see the map before saving (`publishes a package` in the browser checks).
- [x] A position outside the Philippines is refused (`impossible_packages_are_refused`).
- [x] Guests who booked hear about a new stop, meal or bed, but not about a stop that only moved on the map (`guests_hear_what_changed_about_a_trip_they_booked`).

#### W6.16 A page for each place

**Status:** Done · **Depends on:** W3.6, W12.5 · **Rules:** D-105, D-108

**Scope:** One page for each place, such as Bohol, with its trips, next dates, reviews and articles.

- [x] Search engines find it, and it disappears when no trip goes there (`a_place_is_found_until_no_trip_goes_there`).
- [x] Trips that can be booked come first, and one without open dates says so.
- [x] Its reviews, score and articles are only those of the place (`a_place_has_its_trips_photos_reviews_and_posts`).
- [x] The first page shows the places when there are two or more, and each trip leads to its place.

#### W6.17 The first page in the company's own words

**Status:** Done · **Depends on:** W6.1, W12.6 · **Rules:** D-106

**Scope:** An Admin chooses the large photo, the headline and the line under it.

- [x] An Admin sees the first page as it will look before saving it, also with a photo that isn't sent yet (`an Admin sees the first page before saving it`).
- [x] A company that writes nothing keeps our words and the photo of its next trip (`a_company_chooses_the_top_of_its_first_page`).
- [x] When someone sends the site to a friend, the company's own photo goes with it.

#### W6.18 A company's own text about a place

**Status:** Done · **Depends on:** W6.16, W12.6 · **Rules:** D-109

**Scope:** An Admin writes a short introduction for each place, which shows above its trips.

- [x] An Admin writes, changes and removes a text, and the audit log keeps each change (`an_admin_writes_about_a_place`).
- [x] A text outlives the last trip there, and can be written before the first one is published.
- [x] Two companies that go to the same place never see each other's text (`a_place_shows_only_its_own_company`).

#### W6.19 Themes for the booking site

**Status:** Done · **Depends on:** W6.1, W1.5 · **Rules:** D-110

**Scope:** An Admin chooses one of four looks and a color for the booking site, also while setting up the company.

- [x] An Admin sees their own trips in a theme before saving it, and each theme comes with colors that suit it (`an Admin chooses the look of the site`).
- [x] Only a listed theme and a color that white words are easy to read on are saved (`an_admin_chooses_the_look_of_the_site`).
- [x] Every theme passes the accessibility checks on the pages that sell a trip, on a computer and a phone (`the booking site in Lagoon` and the others).
- [x] A company that chooses nothing keeps the look it had.

#### W6.20 Links to the parts of a trip

**Status:** Done · **Depends on:** W6.2 · **Rules:** none

**Scope:** A trip's page is long, so a row of links stays at the top. It leads to each part and marks the one on the screen.

- [x] Each link stops with its heading in view, on a computer and a phone (`links lead to the parts of a trip and say where you are`).
- [x] Only the parts that the trip has get a link.
- [x] On a screen that is not high, the row goes away with the page, so it never covers what someone reads.

#### W6.21 Kinds of trips with photos

**Status:** Done · **Depends on:** W3.6, W6.1 · **Rules:** D-113

**Scope:** The first page shows the kinds of trips that someone can book, each with a photo. Pressing one narrows the list.

- [x] The kinds with the most trips come first, up to eight, each with a photo of its own while there are enough (`the_first_page_shows_each_kind_of_trip_with_a_photo`).
- [x] Pressing one keeps the chosen date and group, and leads to the list of trips (`a kind of trip on the first page narrows the list`).
- [x] A company with one kind or none sees nothing new.

#### W6.22 A trip on paper

**Status:** Done · **Depends on:** W6.2, W6.15 · **Rules:** none

**Scope:** A guest prints a trip or saves it as a PDF, for the people who travel along.

- [x] The paper has every day, the map, the next 12 dates with prices, the terms, and how to reach the company (`a trip on paper has all its days, dates and the way to book`).
- [x] What only works on a screen stays off it, such as menus, the calendar and the booking card.
- [x] It says that dates and prices can change, because paper gets old.

#### W6.23 Where a company runs trips

**Status:** Done · **Depends on:** W3.6, W6.16 · **Rules:** D-116, D-120

**Scope:** One area, one country or several countries. The site's menu and search follow from it.

- [x] Setup asks it once, and the answer is in the settings under **Where you run trips** (`an_admin_changes_it_at_any_time_and_loses_nothing`).
- [x] One area: trips come first, and no menu of places (`a_company_in_one_area_shows_its_trips_first`).
- [x] One country: a menu of places, with a page for each. One place alone is no choice, so then there is no menu (`a_company_in_one_country_has_a_menu_of_places`).
- [x] Several countries: a country, then its places, then their trips (`a_company_in_several_countries_shows_those_first`). A package asks for its country, and guests search by it (`guests_search_by_country`).
- [x] A company can change it at any time and loses nothing.
- [x] Prices are in pesos everywhere, and a trip abroad says so to its guests. Its times and its map came with W6.25.

#### W6.24 Our impact

**Status:** Done · **Depends on:** W12.6 · **Rules:** none

**Scope:** A page about what the company does for the place and its people.

- [x] It is in the menu only once the company wrote it.

#### W6.25 Local times and a map for trips abroad

**Status:** Done · **Depends on:** W6.23, W6.15 · **Rules:** D-131

**Scope:** A trip in another country leaves at the time on the clock there, and has a map.

- [x] Every time of such a trip is local time, and says whose. Deadlines and reminders follow it (`a_trip_abroad_leaves_at_the_time_there`).
- [x] Its stops are on a map of that country.

### Stage 7: Manage My Booking

#### W7.1 Find a booking

**Status:** Done · **Depends on:** W6.5 · **Rules:** BR-1, BR-1b

**Scope:** Open a limited view with the reference and last name.

- [x] Names are masked and other personal details are hidden.
- [x] Repeated tries are blocked.
- [x] A failed try never says which part was wrong.

#### W7.2 One-time code

**Status:** Done · **Depends on:** W7.1, W11.1 · **Rules:** BR-1a

**Scope:** A code by email before details are shown or changed.

- [x] It works for 10 minutes and locks after 5 wrong tries.
- [x] A new code cancels the earlier one.

#### W7.3 Change guest details

**Status:** Done · **Depends on:** W7.2 · **Rules:** BR-1a

**Scope:** Correct names and contact details, or add a guest.

- [x] Changing the lead guest's email needs a code sent to the old address.
- [x] Added guests follow the seat hold rules.

**Note:** Paying for an added guest is W13.5, on hold.

#### W7.4 Ask for another date

**Status:** Done · **Depends on:** W7.2 · **Rules:** BR-7c, D-019

**Scope:** Choose another departure and see the price difference.

- [x] Nothing moves until a Manager approves.

#### W7.5 Ask to cancel

**Status:** Done · **Depends on:** W7.2, W8.4 · **Rules:** BR-2 to BR-2f, D-010

**Scope:** See the days left and the fee, then ask with a reason.

- [x] The fee shown is the same one staff see.
- [x] The request can be withdrawn until it is decided.

#### W7.6 Ticket and calendar

**Status:** Done · **Depends on:** W7.2, W9.2 · **Rules:** D-080

**Scope:** A confirmed guest gets a ticket with a code to scan, to print or keep on the phone, and adds the trip to their calendar.

- [x] Field staff scan a ticket to mark an arrival.
- [x] A ticket of another company, date or a cancelled guest is refused, and says why.
- [x] Without a camera, field staff type the reference.
- [x] The calendar entry has the right time in every country.

#### W7.7 Waiver

**Status:** Done · **Depends on:** W7.2 · **Rules:** D-080

**Scope:** Guests read and sign the company's waiver on their phone before a trip that needs one.

- [x] The guest list shows who hasn't signed.
- [x] A signed waiver keeps the words that were signed and when.

### Stage 8: Changes and cancellations

#### W8.1 Move or merge a departure

**Status:** Done · **Depends on:** W5.1, W11.1 · **Rules:** BR-7 to BR-7b, D-017

**Scope:** Propose another date, or combine two departures, with a reason and a deadline.

- [x] The new departure has enough seats before anyone is asked (`guests_are_asked_only_about_a_date_that_can_take_them`).
- [x] Seats there are held until each booking answers (`guests_move_only_after_they_accept`).
- [x] A proposal can be withdrawn while nobody has moved (`a_date_change_can_be_withdrawn_until_someone_moves`).

**Note:** Two departures are combined by moving the guests of one to the other. Both must be of the same package.

#### W8.2 Guests answer by link

**Status:** Done · **Depends on:** W8.1 · **Rules:** BR-7a, BR-2d

**Scope:** Accept or decline from the email, and choose what happens after declining.

- [x] The link stops working once it is used.
- [x] No booking moves without an answer (`silence_is_reported_once_and_never_moves_a_booking`).
- [x] The Manager sees who accepted, declined or hasn't answered.

**Note:** Whoever has the link can answer, so its page shows no names or contact details.

#### W8.3 Cancel a departure

**Status:** Done · **Depends on:** W5.6, W11.1 · **Rules:** BR-2d

**Scope:** Cancel a whole departure for weather, safety or too few guests.

- [x] Every guest is told, and it shows who couldn't be reached (`cancelling_a_departure_tells_everyone_and_leaves_them_the_choice`).
- [x] Each booking keeps its choice of a refund or a free move.

**Note:** Paying refunds back is W8.6, which is on hold.

#### W8.4 Cancellation fees

**Status:** Done · **Depends on:** W3.5, W5.6 · **Rules:** BR-2b, BR-2c, D-011, D-021

**Scope:** The fee table, with settings for a company and for a package.

- [x] The same booking and date always give the same fee (`the_fee_counts_from_the_day_the_guest_asked`).
- [x] Each row of the table is tested on both sides of its limit, in Philippine time (`each_row_ends_at_midnight_in_the_philippines`).
- [x] The fee is never more than the price (`a_fee_is_at_least_the_minimum_and_never_more_than_the_price`).

#### W8.5 Cancellation requests

**Status:** Done · **Depends on:** W8.4 · **Rules:** BR-2, BR-2e, BR-2f, D-049

**Scope:** A list of requests for staff to decide.

- [x] Seats are released when it is decided (`seats_are_released_when_a_manager_accepts`).
- [x] Dismissing needs a reason (`dismissing_needs_a_reason_and_keeps_the_booking`).

**Note:** Agents send requests, and so do guests from their own page (W7.5).

#### W8.6 Refunds

**Status:** Done · **Depends on:** W8.5, W13.6 · **Rules:** BR-2g, D-115, D-127

**Scope:** The refund amount, approval and payout.

- [x] The office writes down money it sent back, never more than was paid (`a_refund_is_never_more_than_what_was_paid`).
- [x] The booking suggests the amount after a cancellation, and an Admin can say how much Managers may give back (`above_the_limit_only_an_admin_gives_money_back`).
- [x] A payment that came in online is sent back through the provider, and the provider is asked once (`money_goes_back_the_way_it_came`, `a_provider_hears_about_a_refund_once`, `xendit_gives_back_the_way_it_wants`).
- [x] A refund that fails, or that nobody knows about, reaches the office (`a_refund_that_fails_reaches_the_office`).

**Note:** Maya payments go back by hand (D-127). Nobody has tried a refund with a real PayMongo or Xendit account yet.

### Stage 9: Field staff

#### W9.1 My departures

**Status:** Done · **Depends on:** W4.5, W5.7 · **Rules:** BR-15b

**Scope:** The departures someone runs, with their guests.

- [x] They see only their own departures (`field_staff_see_only_the_trips_they_run`).
- [x] Birthdays and addresses are never sent to their phone (`a_guide_never_receives_details_that_stay_in_the_office`).
- [x] It is readable outdoors and usable with one hand. Text is dark and large, and the two buttons for each guest fill the width of a phone (checked at 390px).

**Note:** Balances came later, with W9.3. A mark that isn't saved because of a weak signal says so.

#### W9.2 Arrived or no-show

**Status:** Done · **Depends on:** W9.1 · **Rules:** BR-15, D-018, D-035 to D-037

**Scope:** Mark each guest on arrival.

- [x] A mark can be undone until the departure is completed (`a_mark_can_be_undone_until_the_departure_is_completed`).
- [x] Marking the same guest from two phones doesn't cause an error (`marking_the_same_guest_from_two_phones_is_fine`).
- [x] A Manager can override a no-show with a reason (`a_manager_overrides_a_no_show_with_a_reason`).

#### W9.3 Collect balances

**Status:** Done · **Depends on:** W9.1, W13.6 · **Rules:** BR-15a, BR-15j, D-125

**Scope:** Record money collected on arrival.

- [x] A guest who owes money can't be marked as arrived until the guide has it (`a_guest_joins_once_the_guide_has_the_money`).
- [x] The same money sent twice from a phone counts once, also without a signal (the same test, and `a guide takes the rest of the money without a signal` in the browser).
- [x] A Manager can let guests join who owe money, with a reason (`a_manager_lets_a_guest_join_who_owes_money`).
- [x] Only those who run the trip take money, from its day until it is completed (`only_those_who_run_the_trip_take_money_and_only_during_it`).
- [x] The page says how much cash each person took.

#### W9.4 Work without a signal

**Status:** Done · **Depends on:** W9.2 · **Rules:** D-080

**Scope:** The guest list and check-in keep working at sea or on a mountain, and send the marks later.

- [x] Marks made without a signal arrive once, in order.
- [x] Guest details leave the phone when the trip is completed or the person signs out.

#### W9.5 Trip report

**Status:** Done · **Depends on:** W9.2 · **Rules:** D-080

**Scope:** What field staff report after a trip: incidents, lost things and photos.

- [x] A Manager is told about an incident at once.
- [x] Nobody from outside the office and the guides of the trip reads a report or opens its photo.
- [x] Nothing of the report stands in the email or in the history.

### Stage 10: Agents

#### W10.1 Agent accounts and portal

**Status:** Done · **Depends on:** W5.8 · **Rules:** BR-9a, BR-9c, D-045

**Scope:** Agents sign in at the company's address to their own pages.

- [x] An agent sees only their own bookings (`an_agent_reaches_only_their_own_bookings`).
- [x] Suspending an agent ends their sessions and keeps their bookings (`suspending_an_agent_signs_them_out_and_keeps_their_bookings`).

#### W10.2 Book for a customer

**Status:** Done · **Depends on:** W10.1, W5.3 · **Rules:** BR-9a, BR-9b, D-045

**Scope:** Agents book and manage those bookings.

- [x] The seat rules are the same as for everyone (`agents_get_the_same_seat_rules_as_everyone`).

**Note:** While payments are on hold, a Manager confirms these bookings.

#### W10.3 Affiliate codes

**Status:** Done · **Depends on:** W10.1 · **Rules:** BR-10, BR-10a, D-015, D-046

**Scope:** Codes with an optional discount and dates.

- [x] Only the larger of two discounts applies (`only_the_larger_of_two_discounts_applies`).
- [x] A code records the referral even without a discount (`a_code_records_the_referral_even_without_a_discount`).

#### W10.4 Discount requests

**Status:** Done · **Depends on:** W10.2 · **Rules:** BR-9, D-047

**Scope:** An agent asks, and a Manager decides.

- [x] Nothing changes before approval (`a_requested_discount_changes_nothing_until_a_manager_approves_it`).
- [x] An agent can't approve their own request (`nobody_approves_their_own_request`).

#### W10.5 Referrals and points

**Status:** Done · **Depends on:** W10.3 · **Rules:** BR-10b, D-014, D-048

**Scope:** What each agent brought in, and their points.

- [x] Points are given once, when the departure is completed (`points_are_given_once_when_the_departure_is_completed`).
- [x] Cancelled bookings earn nothing (`guests_who_did_not_travel_earn_nothing`).

#### W10.6 Agent credit

**Status:** On hold · **Depends on:** W10.2 · **Rules:** BR-8, D-005, D-013

**Scope:** A limit, a history and repayments.

### Stage 11: Emails and support

#### W11.1 Real email delivery

**Status:** Partly done · **Depends on:** W1.5 · **Rules:** OQ-001

**Scope:** Connect an email service, with each company's name as the sender and its address for replies.

- [x] An email that fails is tried again and then shown as failed (`an_address_that_never_works_ends_as_failed`).
- [x] Emails are sent from a queue, so pages don't wait.
- [ ] Test emails reach Gmail, Outlook and Yahoo inboxes.

**Note:** The sender's name, logo and address for replies are the company's. The email service itself is still to choose (OQ-001), so the last box waits. Until then, emails are written to the log. A failed email to a guest is shown on its booking. One to staff, such as an invitation, is only in the server's list of failed jobs.

#### W11.2 Booking confirmation

**Status:** Done · **Depends on:** W5.5, W11.1

**Scope:** Sent by a Manager to one booking or a whole departure.

- [x] Only confirmed bookings receive it, and it shows who was skipped and why.
- [x] Sending again asks first.

#### W11.3 Reminders and change notices

**Status:** Done · **Depends on:** W11.1, W5.1 · **Rules:** BR-7, OQ-014

**Scope:** Trip reminders and notices when a date or itinerary changes.

- [x] Nobody receives the same reminder twice (`guests_are_reminded_once_when_their_trip_is_near`).
- [x] Cancelled bookings receive none.

**Note:** A change to the date is part of moving a departure (W8.1). WhatsApp stays a contact detail for now (OQ-014).

#### W11.4 Message a departure

**Status:** Done · **Depends on:** W11.1, W5.7

**Scope:** One message to a departure or chosen bookings.

- [x] The number of people is shown before sending.
- [x] Guests don't see each other's addresses (`a_message_goes_to_each_booking_on_its_own`).

#### W11.5 Email history

**Status:** Partly done · **Depends on:** W11.1

**Scope:** What was sent, delivered or returned.

- [ ] A returned email is shown on the booking.

**Note:** Every email is listed on its booking and on the Emails page as on its way, sent or not delivered. Knowing that an inbox sent one back needs the email service (OQ-001).

#### W11.6 Support requests

**Status:** Partly done · **Depends on:** W11.1, W7.2

**Scope:** A contact form that becomes a conversation, on the site and by email.

- [x] The site has a contact form, and what someone sends becomes a conversation.
- [ ] A reply by email reaches the same conversation.
- [x] Reopening one needs the emailed link or a one-time code.
- [x] Staff can assign, add private notes, resolve and reopen.

**Note:** Staff call it Messages, because support already means a visit by the Tourkada team (D-064). A reply by email needs an email service that also receives email (OQ-001). Until then every email has a button to the conversation, and a reply goes to the company's contact address.

#### W11.7 Web chat

**Status:** Done · **Depends on:** W11.6

**Scope:** Live chat on the public site, kept in the same conversation.

- [x] While someone has Messages open, the site offers a chat, and answers appear without opening the page again.
- [x] When nobody is available, it becomes a support request.

**Note:** The chat is the same conversation, read again every few seconds (D-065).

#### W11.8 Text messages and WhatsApp

**Status:** Pending · **Depends on:** W11.1, OQ-014 · **Rules:** D-080

**Scope:** Reminders and date changes by text message, for guests who don't read email. Needs a paid service.

- [ ] A guest who said no gets none.

#### W11.9 A company's own email service

**Status:** Done · **Depends on:** W11.1 · **Rules:** D-117, D-119

**Scope:** An Admin enters the company's own SMTP details, so guests get email from the company's own address.

- [x] The password is encrypted, never shown again and never in an export, and a wrong one is never saved (`a_wrong_password_is_never_saved_and_a_right_one_never_shown`).
- [x] A test email proves that it works before guests depend on it (`an_admin_sees_a_test_email_before_guests_depend_on_it`).
- [x] When it stops working, the office is told once and the email still goes out (`a_service_that_stops_never_costs_a_guest_their_email`, `the_office_hears_once_that_its_service_stopped`).
- [x] It only connects to real email servers, never into our own network (`only_a_real_email_server_can_be_asked`, `a_company_can_never_reach_into_our_own_network`).

**Note:** Tested against a small mail server of our own. Nobody has sent through a real Gmail account yet. Tourkada's own service is still to choose (OQ-001).

#### W11.10 Group chat after confirmation

**Status:** Done · **Depends on:** W11.2 · **Rules:** D-122

**Scope:** A WhatsApp or other group link for one date, in the confirmation email.

- [x] Only confirmed guests of that date see it, in the confirmation, in the reminder and with their booking.

#### W11.11 Meet again after the trip

**Status:** Done · **Depends on:** W11.3, W12.5 · **Rules:** D-122

**Scope:** An email after the trip: where everyone meets, and a request for a review.

- [x] A company turns it on for a trip and writes the text itself.
- [x] Guests get it once, on the last day, when they are back. The request for a review stays an email of its own (W12.5).

#### W11.12 An email when a guest cancels

**Status:** Done · **Depends on:** W11.2 · **Rules:** BR-2, D-122

**Scope:** The guest hears that their seat is cancelled and what it costs.

- [x] It goes out once, whoever cancelled, with the fee and what is left to pay.

### Stage 12: Content and reports

#### W12.1 Blog

**Status:** Done · **Depends on:** W6.1 · **Rules:** OQ-015

**Scope:** Posts with drafts, scheduling, categories and tags.

- [x] A scheduled post appears on time (`a_scheduled_post_appears_on_time`).
- [x] A post can't contain harmful code (the browser test "writes a post, and nothing harmful in it runs").

**Note:** A post is written in Markdown (D-062). Its page and the list are at `/blog`, and staff write at `/posts`.

#### W12.2 Search engines

**Status:** Done · **Depends on:** W6.3

**Scope:** Titles, descriptions, a sitemap and structured data for each company.

- [x] The portal and booking pages stay out of search results (`portal_and_booking_pages_stay_out_of_search_results`).

**Note:** `robots.txt` names each company's `sitemap.xml` (D-063). Submitting it to Google Search Console waits for a live address (W14.1).

#### W12.3 Reports

**Status:** Done · **Depends on:** W5.8 · **Rules:** D-043

**Scope:** Bookings, seats filled and cancellations, with an export. What each agent brought in comes with W10.5.

- [x] The totals match the lists they come from (`the_totals_match_the_departures_and_bookings_they_come_from`).

#### W12.4 Sales reports

**Status:** Done · **Depends on:** W12.3, W13.6 · **Rules:** D-126

**Scope:** Sales and revenue.

- [x] What came in and went out adds up by how it was paid and by package, next to the same number of days before (`the_money_of_a_period_adds_up`).
- [x] It lists who still has to pay for a coming trip, with the next trip first (the same test).
- [x] Every payment is in one download, without names (the same test).
- [x] A company sees only its own money (`a_company_never_sees_another_companys_money`).

#### W12.5 Reviews

**Status:** Done · **Depends on:** W7.2, W11.1 · **Rules:** BR-17, D-078

**Scope:** An email after the trip, a page to write a review, the company's answers, and reviews on the booking site.

- [x] Only guests who travelled are asked, once each, and only when the company turned it on (`guests_who_travelled_are_asked_once`, `nobody_is_asked_until_an_admin_turns_it_on`).
- [x] A review needs the link of its own booking, and the history never holds the words (`a_review_needs_the_link_of_a_guest_who_travelled`, `a_guest_writes_changes_and_deletes_a_review`).
- [x] A review leaves the site only for a fixed reason, and then stops counting (`a_manager_replies_and_takes_a_review_off_the_site`).
- [x] It is deleted when the guest asks (`a_review_stays_until_the_guest_asks`).

**Note:** Search results can show a trip's average, which starts with a live address (W14.1).

#### W12.6 About page and common questions

**Status:** Done · **Depends on:** W6.1 · **Rules:** D-079

**Scope:** Pages of the booking site that the company writes itself.

- [x] An Admin writes both pages, and there is no page or link without text (`an_admin_writes_the_pages_that_visitors_read`).
- [x] A page shows only its own company (`the_pages_of_another_company_stay_there`).

#### W12.7 Today page

**Status:** Done · **Depends on:** W5.8, W4.4 · **Rules:** D-080

**Scope:** The first page for Admins and Managers: today's trips, what waits for an answer, and departures that need a decision.

- [x] It shows today's trips, the next 7 days and what waits (`today_shows_the_trips_and_what_waits`).
- [x] Every number opens the list it counts.
- [x] The page says so when nothing waits.

#### W12.8 Costs and profit

**Status:** Done · **Depends on:** W12.3 · **Rules:** D-080

**Scope:** What a departure costs, such as boats, food and guides, next to what its guests owe. Not payments.

- [x] The profit of a departure matches its list of costs and bookings.
- [x] Only Managers and Admins see it.
- [x] A trip can start with the costs of the last one.

#### W12.9 Visits

**Status:** Done · **Depends on:** W6.1 · **Rules:** D-080, D-071

**Scope:** How many people see a trip, start a booking and finish it. Without cookies and without other companies.

- [x] Nothing is kept that points to a person.
- [x] Programs, staff and private trips are not counted.
- [x] Each company sees only its own numbers.

#### W12.10 News by email

**Status:** Done · **Depends on:** W11.1 · **Rules:** BR-14p, D-080, D-098

**Scope:** Offers to guests who agreed to get them.

- [x] Nobody gets one without having said yes, and one press stops them.

### Stage 13: Payments

The owner reopened guests' payments (D-114). Money always goes to the company's own account, never through Tourkada.

#### W13.1 Payment provider and each company's account

**Status:** Done · **Depends on:** W6.5 · **Rules:** D-114

**Scope:** An Admin chooses a provider and enters the company's own keys. Cards, GCash and QR Ph, paid to that company.

- [x] The keys are encrypted, never shown again and never in an export, and a wrong one is never saved (`a_wrong_key_is_never_saved_and_a_right_one_never_shown`).
- [x] A test mode that only an Admin can use, so a company tries it before guests see it (`test_money_never_reaches_a_guest`).
- [x] The office hears once when the provider stops working (`a_provider_that_fails_is_known_to_the_office_once`).

**Note:** Built from the providers' own documentation, and tested against answers written like theirs. Nobody has paid through a real account yet. The owner or the first company does that with **Try a payment** before launch (gate 3).

#### W13.2 Pay at checkout

**Status:** Done · **Depends on:** W13.1 · **Rules:** BR-5, BR-5a

**Scope:** A downpayment or the full price.

- [x] A payment counts only after we asked the provider itself, and only once (`a_guest_pays_online_and_has_their_seat_at_once`).
- [x] A guest who never comes back from their e-wallet still has their seat (`money_that_needs_a_person_reaches_the_office`, `keys_go_once_nothing_waits_for_them`).
- [x] Paying at the same moment, or from many tabs, counts once and never sells a seat twice (`many_people_taking_the_last_seat_never_sell_it_twice`).
- [x] Pressing twice opens one page (`pressing_twice_opens_one_page_and_another_amount_closes_it`).

#### W13.3 Payment links

**Status:** Done · **Depends on:** W13.1 · **Rules:** BR-5

**Scope:** A link for a booking or a balance.

- [x] Each booking with money left has a signed link, which staff copy into a chat (`a customer picks a day on the calendar and books for the group`).
- [x] It asks for the downpayment or the balance, whichever is left, and is gone once everything is paid.

#### W13.4 Transfer with proof

**Status:** Done · **Depends on:** W13.6 · **Rules:** BR-5, BR-14

**Scope:** Guests see where to send money and show the receipt. The office checks it.

- [x] An accepted payment that covers the downpayment confirms the seats (`a_guest_shows_that_they_paid_and_the_office_confirms_the_seats`, `less_than_the_downpayment_confirms_nothing`).
- [x] A receipt counts once, also when several people accept it at the same moment (`one_payment_never_counts_twice`, `many_people_taking_the_last_seat_never_sell_it_twice`).
- [x] Money for seats that are gone never sells them again (`money_for_seats_that_are_gone_never_sells_them_twice`).
- [x] An Admin says where guests send money, and only the office opens a receipt (`an_admin_says_how_guests_pay`, `another_companys_ids_answer_404_and_change_nothing`).

#### W13.5 Pay for added guests

**Status:** Done · **Depends on:** W13.6 · **Rules:** BR-3, BR-5c

**Scope:** An extra payment when a guest is added.

- [x] An added guest raises what is due, and paying it confirms their seat (`an_added_guest_is_paid_for_and_confirmed`).

#### W13.6 Payment history and balance

**Status:** Done · **Depends on:** W5.1 · **Rules:** BR-5c

**Scope:** Every payment, what is still owed, and reminders.

- [x] What is left is always worked out, and accepted money can't be changed or deleted (`an_accepted_payment_can_never_be_changed`).
- [x] One reminder before the rest is due (`guests_hear_once_that_the_rest_is_due`).

#### W13.7 Receipts, invoices and VAT

**Status:** Done · **Depends on:** W13.6 · **Rules:** OQ-023, D-156 to D-161, BR-21

**Scope:** What the tax rules ask for, without making the invoice itself.

- [x] An Admin fills in the company's tax details, and chooses what guests and the office get.
- [x] A guest and the office open and print a payment receipt for a booking. It says that it isn't the invoice.
- [x] A guest says whose name goes on the invoice, and sees its number once it's there.
- [x] The office writes down the number and day of each invoice. A number that is used already is refused.
- [x] A list shows which bookings still need an invoice. A Manager can say why one needs none.
- [x] The invoices of a period download as a spreadsheet.
- [x] The booking site shows the company's BIR certificate.
- [x] A company that uses none of it never sees any of it.

**Note:** Companies that sell online must send electronic invoices by 31 December 2026, unless they are micro businesses (RMC 98-2026). To do that from here needs a provider that the BIR accredited, and is a work item of its own once a company asks.

#### W13.8 Disputes and matching

**Status:** Done · **Depends on:** W13.1 · **Rules:** D-162 to D-167, BR-22

**Scope:** Card disputes, and comparing our records with the provider's.

- [x] Every online payment is compared with the provider every day for a week, then every week for 90 days, and when a Manager asks.
- [x] A payment that only the provider has is counted by itself, once, also when two checks run at the same moment.
- [x] Money that went back at the provider is shown, and written down with one press.
- [x] A provider that doesn't answer changes nothing.
- [x] A dispute is shown with its reason and the last day to answer, and the office is emailed in time.
- [x] Each dispute has a page to print with the facts that help to answer it.
- [x] A lost dispute is written down like money that went back.
- [x] When everything matches, the page says so in one line.

#### W13.9 Gift vouchers

**Status:** Done · **Depends on:** W13.2 · **Rules:** D-080, D-150 to D-155, BR-20

**Scope:** Someone buys a trip for someone else.

- [x] A visitor chooses an amount, pays online or by transfer, and gets the voucher by email, to forward or print.
- [x] A guest types the code where they pay for their booking. It confirms the seats like any other payment, and the rest stays on the voucher.
- [x] Every peso of a voucher is used once, also when two people use it at the same moment.
- [x] A voucher never expires.
- [x] The office sells a voucher itself, looks one up, uses it for a guest, sends it again and gives the money back.
- [x] A refund of a booking goes back onto the voucher that paid for it.
- [x] The money report counts a voucher once, and says how much is still to be used.
- [x] A company without vouchers never sees any of it.

### Stage 14: Launch

#### W14.1 Hosting and web addresses

**Status:** Partly done · **Depends on:** W0.1 · **Rules:** OQ-004, D-103, D-104

**Scope:** A host, the domain, a wildcard certificate, and a safe way to release.

- [ ] A release can be undone.
- [ ] The app's database user is not a superuser, and can't skip row policies ([why](HOSTING.md#the-database-login)).
- [ ] Secrets are kept outside the repository.

**Note:** The app is ready for a trial on Laravel Cloud, with [the steps](../laravel-cloud.md). The boxes are ticked once they are seen there.

#### W14.2 Backups

**Status:** Pending · **Depends on:** W14.1

**Scope:** Automatic backups of the database and files.

- [ ] A restore has been tried and timed.

#### W14.3 Error and downtime alerts

**Status:** Pending · **Depends on:** W14.1

**Scope:** A message when something breaks.

- [ ] A test error reaches the owner within minutes.
- [ ] Alerts contain no guest details.

#### W14.4 Two-company check by hand

**Status:** Pending · **Depends on:** W14.1, W1.8 · **Rules:** D-003

**Scope:** A person tries to reach one company's data from another, on the live setup.

- [ ] The steps and results are written down.

#### W14.5 Protect guest details

**Status:** Partly done · **Depends on:** W5.1 · **Rules:** OQ-008

**Scope:** Encrypt sensitive details, and export or delete a guest's details on request.

- [x] The most private details are encrypted, and an Admin can download or delete everything about a guest.
- [x] Deleting removes them everywhere except where the law requires a record.
- [x] Old details are removed by themselves after the time that a company chooses.
- [ ] A lawyer has said how long to keep them (OQ-008).

**Note:** See D-066 to D-069. Backups still hold deleted details until they expire, so W14.1 must decide how long backups are kept.

#### W14.6 Privacy policy and terms

**Status:** Pending · **Depends on:** W14.5 · **Rules:** OQ-009

**Scope:** Privacy policy, cookie notice, and terms for companies and guests.

- [ ] A lawyer has read them.
- [ ] There is a plan for reporting a data breach within 72 hours.

**Note:** [The breach plan](../data-breach-plan.md) is drafted, and `platform:sign-everyone-out` ends every session. Its box stays open until a lawyer has read it and the people in it are named.

#### W14.7 Speed, security and accessibility review

**Status:** Done · **Depends on:** W6.7, Q4 · **Rules:** D-070 to D-076

**Scope:** A review of the whole app before guests use it.

- [x] No serious finding is open. A review of the whole app found 6 medium and 4 low problems, and none that lets one company see another. All are fixed, each with a test.
- [x] Pages open quickly on a mid-range phone with slow mobile data. The home page shows its main content in 1.9 seconds and a tour in 2.3 (D-070, `tests/browser/speed.spec.ts`).

**Note:** Accessibility is checked on every page by the browser tests (Q4). Someone should still try the public site with a screen reader before launch.

### Stage 15: Growth

#### W15.1 Sell through other travel sites

**Status:** Pending · **Depends on:** W6.4, W14.1 · **Rules:** D-080

**Scope:** Seats and bookings shared with sites such as Klook, Viator or GetYourGuide. Each needs an agreement.

- [ ] A seat sold there is gone here.

#### W15.2 Connect other programs

**Status:** Pending · **Depends on:** W14.1 · **Rules:** D-080

**Scope:** A documented way for a company's other programs to read and send bookings.

- [ ] A key reaches only its own company, and can be taken back.

#### W15.3 More languages

**Status:** Pending · **Depends on:** W6.1 · **Rules:** D-080, OQ-025

**Scope:** The booking site in more languages than English.

- [ ] A guest chooses, and emails follow the choice.

### Stage 16: Boats and vans

The owner decided how whole boats work (D-134 to D-140), and how private vans do (D-141 to D-148).

#### W16.1 Boats

**Status:** Done · **Depends on:** W3.4, W6.1 · **Rules:** BR-18, BR-18b

**Scope:** A page for each boat: photos, videos, cabins, length, and how many guests by day and overnight.

- [x] An Admin turns it on, and until then nobody sees anything about whole boats.
- [x] The office describes a boat, adds photos and videos, and chooses its trips and their prices.
- [x] Guests find the boats in the menu, on the page of each trip and in search engines.

#### W16.2 Book a whole boat

**Status:** Done · **Depends on:** W16.1, W5.2, W13.6 · **Rules:** BR-18a to BR-18f

**Scope:** A price for the boat with a number of guests, and a price for each extra guest. A guest books it right away, and it is held while they pay the deposit (D-134).

- [x] A guest chooses a trip, a free day and how many are coming, and sees the whole price before they book.
- [x] Two groups that book the same boat at the same moment never both get it.
- [x] A shared trip and a whole boat never have the same boat on the same day.
- [x] A hold that runs out frees the days, and money that comes late counts only while the boat is still free.
- [x] The office closes days of a boat, books it for someone on the phone, and moves a trip to another day.
- [x] After a cancelled trip, the group chooses another free day or a refund.

#### W16.3 Vans on their own

**Status:** Done · **Depends on:** W4.7, W13.6 · **Rules:** BR-19 to BR-19g

**Scope:** A van with its driver that someone books without a trip: from one place to another, or for some hours (D-141). Prices at night, extra stops, two vans in one booking and following flights live are for later. Vans with a price for each seat need nothing new, because they are packages with dates.

- [x] An Admin turns it on, and until then nobody sees anything about private vans.
- [x] The office adds a ride with its price, its time and the vans that can do it, and closes days of a van.
- [x] A guest finds the rides in the menu and in search engines, and chooses a day, a time and how many are coming.
- [x] A time without a free van can't be chosen, and two guests at the same moment never both get the last van.
- [x] A shared trip and a ride never have the same van at the same time.
- [x] After booking, the way back starts with the details filled in.
- [x] The office books a ride for someone on the phone, gives it another van, and moves it to another time.
- [x] The driver sees the time, the place, the name, the phone number and the flight on a phone.
- [x] After a cancelled ride, the guest chooses another free day or a refund.

## 7. Quality track

This work runs beside every stage, so that problems are found before a client finds them.

#### Q1 Checks on every push

**Status:** Partly done

**Scope:** GitHub runs formatting, lint, types, tests and the build on every push to `main`.

- [x] The checks run on every push to `main`.
- [ ] The owner is told when they fail, and the next commit is the fix.
- [x] Known problems in dependencies are checked for, on every push and once a week.
- [x] Secrets in the history, switched-off tests, falling coverage and instructions that name missing things fail the checks.
- [x] Each check was shown to fail on a planted mistake (`scripts/check-the-checks.sh`).

#### Q2 Tests that can fail

**Status:** Done

**Scope:** The rules in `TESTING.md`, followed by every work item.

- [x] Refusals are tested with two companies.
- [x] Each new test was seen to fail once. The first 44 were checked later, in December 2026: 40 deliberate mistakes, and every one was caught.

#### Q3 Browser tests

**Status:** Done

**Scope:** The main tasks run in a real browser.

- [x] Sign-in, adding a company, publishing a package and taking a booking run in a browser on every push (`tests/browser/tasks.spec.ts`).
- [x] They also run at 390px wide.

#### Q4 Accessibility

**Status:** Done

**Scope:** Automatic checks on every page, and a keyboard check of each new screen.

- [x] Form field borders have a contrast of at least 3:1. They are 3.2:1.
- [x] An automatic check covers every page (`tests/browser/every-page.spec.ts` finds one that is left out).
- [x] Each task can be done with the keyboard only. The browser tests don't use the mouse.

**Note:** Automatic checks find only some problems. Someone should still try the public site with a screen reader before launch.

#### Q5 Migrations on a realistic database

**Status:** Done

**Scope:** Migrate and seed as an ordinary database user on every push. `scripts/check-migrations.sh` does this.

- [x] A migration that needs a superuser fails the checks.

## 8. Definition of done

A work item is **Done** only when all of these are true:

1. Every acceptance box is checked, with a test or a written record behind it.
2. The code is on `main`, and the checks passed there.
3. New company data was tested with two companies.
4. Every new action writes its history entry.
5. New screens were checked at 390px wide, with the keyboard and with a second brand color.
6. Words on screens follow the [glossary](GLOSSARY.md).
7. This roadmap, and any rule or decision that changed, were updated in the same piece of work.

## 9. Keeping this true

- Change an item's status in the same piece of work that finishes it, in both the item and the index, and update the counts.
- Never mark an item done because someone says so. Check it.
- When a question is answered, update every item that names it.
- A new feature gets a work item here before it is built. If it changes a rule, the rule changes first.

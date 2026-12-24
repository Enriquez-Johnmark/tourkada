# Product

<!-- impeccable:product-schema 1 -->

Facts for design work. They come from `docs/planning/`; decision numbers point to `docs/planning/DECISION-LOG.md`, and words follow `docs/planning/GLOSSARY.md`.

## Platform

web

## Users

- **Admins and Managers** of Philippine tour operators. They set up packages, watch departures fill and answer guests all day, at a desk or on a phone.
- **Field staff**, who run a departure on the day. They stand outdoors with a phone, often with weak signal.
- **Guests**, both Filipino and foreign (D-006). They choose a tour, book it and later check or change the booking, mostly on a phone.
- **Agents**, who book for their own customers.
- **The Tourkada team**, who add, suspend and close companies and never see their business records (D-009).

## Product Purpose

Tourkada runs a tour operator's day: packages, departures, seats, bookings, guests and agents, with a booking site of the company's own. It succeeds when a seat is never sold twice, and staff always know who is coming and what happens next.

## Positioning

- Each company has its own web address, brand color, staff and records. The database itself keeps companies apart (D-003, D-004).
- It follows how Philippine tour operators work: minimum guests before a trip runs, downpayments, agents, walk-ins and messages from social media.
- Every change to staff and business data is kept in an audit log that nobody can edit.

## Operating Context

- Offices in the daytime, and boats, vans and meeting points in bright sun.
- Short, interrupted sessions: a call or message comes in while someone is halfway through a form.
- Phones matter as much as desktops, for staff and guests.

## Capabilities and Constraints

- Prices are in Philippine pesos (D-007). Times are in Philippine time and labelled so. A trip abroad follows the clock there and says whose (D-131).
- The same email address can have a separate account at each company (D-008).
- Guests send money to the company's own account and show the receipt (D-115). They pay online only when the company connected its own provider (D-118), so no screen may promise it otherwise.
- Built with Laravel for Rust, Inertia, React, TypeScript, Tailwind and shadcn/ui (D-001).
- Undecided: the Tourkada logo, and where uploaded pictures are stored (OQ-003).

## Brand Commitments

- The name is **Tourkada**: tour and *barkada* (D-002). There is no logo or brand guide yet.
- A company's site shows the company's name and color, not Tourkada's.
- Voice: plain English in short sentences. Messages say what happened and what to do next.

## Evidence on Hand

- Red Carabao is the planned first client. There are no testimonials, figures or photos from real use. Do not invent any.

## Product Principles

1. It is always clear which company you are in.
2. Seat counts are never in doubt. A full trip looks full.
3. Say what a person can do next, especially when something is refused.
4. A guest never needs an account to book or to check a booking.
5. Anything that can't be undone says so before it happens.

## Accessibility & Inclusion

WCAG 2.2 AA, full keyboard use and phone-friendly layouts in current Chrome, Edge, Firefox and Safari. Many readers use English as a second language, so copy stays short and literal. Names follow what people enter, including single names and any country's phone or address format.

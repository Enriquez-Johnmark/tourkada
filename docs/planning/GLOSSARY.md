# Glossary

The words Tourkada uses in code, screens and documents. "Avoid" lists words that mean the same thing or that confuse.

## Companies and people

**Company**: A tour operator that uses Tourkada. Every staff member, package, booking and audit entry belongs to one company.
_Avoid_: tenant (except in `src/tenancy.rs`), client, operator, account

**Web address**: Where a company's site lives, such as `red-carabao.tourkada.com`. The first part is chosen when the company is added and can't be changed later.
_Avoid_: domain, subdomain, slug (on screens)

**Front door**: The page at the main address, under `/sign-in`, where staff find their company's sign-in.

**Tourkada team**: The people who run Tourkada. They add, suspend and close companies. In code: `platform_admin`.
_Avoid_: super admin, owner

**Suspended company**: A company whose site is paused. Nothing is deleted.

**Closed company**: A company that has left. Its address answers "not found". Its records and address are kept.
_Avoid_: deleted company

**Staff**: The people who work at a company. Each has one role:

- **Admin**: everything in the company, including staff, settings and the audit log.
- **Manager**: packages and departures, and later bookings and cancellations.
- **Field staff**: runs a departure on the day.

**Agent**: Someone outside the company who books for their own customers and has credit with the company.
_Avoid_: affiliate, reseller

**Guest**: A person who travels. A booking has one or more.
_Avoid_: passenger, participant; "pax", except in the column names `min_pax` and `max_pax`

**Lead guest**: The guest who made the booking and receives its emails.

**Guest details**: What says who a guest is: name, birthday, address, email, phone numbers, emergency contact and what they wrote. Deleting them leaves the booking.
_Avoid_: personal data, PII

**Customer**: The person who books and pays. In the list of customers, the lead guest of a booking, who counts once for all their bookings.

## Trips

**Package**: A tour the company sells: itinerary, prices, limits and terms. It has no date.
_Avoid_: tour (on its own), product

**Place** and **kinds**: Where a package goes, such as Bohol, and what sort of trip it is, such as Diving. Guests search by them.
_Avoid_: destination (except for the menu of the booking site, which has places or countries), category, tag (a blog post has those)

**Where a company runs trips**: One area, one country or several countries. The menu and the search of its site follow from it. In code: `trip_reach`.

**Activity level**: How much of their body a package asks of guests, in five steps: easy, light, moderate, active and hard.
_Avoid_: difficulty, fitness, grade

**Highlights**: The best moments of a package, up to six short lines.

**Good for, not for**: Who enjoys a package and who should choose another one, in the company's own words. Advice, not a rule.
_Avoid_: requirements, restrictions

**Departure**: One package on one date, with its own seats, status and staff.
_Avoid_: trip date, slot, batch

**Private departure**: A departure for one group, who book it with its link. "Private trip" on screens.
_Avoid_: charter, exclusive tour

**Whole boat**: A boat that one group has to itself on a package's days. "The whole boat" on screens. In code, a departure with a `boat_id` and no `busy_from`.
_Avoid_: charter, rental, exclusive use

**Boat trip**: A package that a boat sails for one group, with the price for it.

**Ride**: A drive that guests book for only themselves, from one place to another or for a number of hours, with one price for the whole van. "Private vans" is the page that lists them. In code, a package with `is_ride` and its row in `rides`. A booked one is a departure with a `busy_from`.
_Avoid_: transfer, charter, rental, hire

**Way back**: The ride with the same two places the other way round.
_Avoid_: return, round trip

**Schedule**: A repeating pattern, such as every Monday, Wednesday and Friday, that creates departures.

**Blackout date**: A day when nothing runs at a company, such as in Holy Week.

**Capacity**: The most guests a departure can take.

**Decision date**: The day the company decides whether a departure has enough guests to run.

**Booking cutoff**: The last moment to book a departure or add a guest.

**Pick-up place**: Where the van stops for guests before the trip, some minutes before the departure time. Guests who choose none come to the meeting point.
_Avoid_: hotel transfer, stop

**Room**: Where guests sleep on a trip with a night, with the number of guests it sleeps.
_Avoid_: accommodation, unit

**Waiver**: The words a guest signs before some trips, about its risks and what they promise.
_Avoid_: disclaimer, consent form

**Trip report**: What a guide tells the office about one trip: an incident, something lost or found, or something else.
_Avoid_: incident form, log

## Bookings

**Booking**: One or more guests on one departure, with a reference and one lead guest.
_Avoid_: reservation, order

**Seat hold**: Seats kept for a limited time while the company waits for something, such as a confirmation or an answer.
_Avoid_: lock, temporary booking

**Confirmed**: The booking's seats are secured. This is separate from how much was paid.

**Expired**: A seat hold ran out before anyone confirmed. Others can book the seats.
_Avoid_: lapsed, timed out

**Over capacity**: More seats are taken than the departure has, because a Manager allowed it with a reason.
_Avoid_: overbooked

**Guest list**: Everyone on a departure, for staff to view, print or export.
_Avoid_: manifest

**No-show**: A guest who didn't arrive, or who couldn't join because a balance was unpaid.

**Manage My Booking**: The page where a customer sees and changes a booking without an account.

**One-time code**: Six digits sent to the lead guest's email before personal details are shown or changed.
_Avoid_: OTP, PIN

## Changes

**Date-change proposal**: The company asks the guests of a departure to move to another date. Each booking answers for itself.

**Conversation**: A customer's question and everything written about it since, under one reference. Staff find it under Messages. It is open or resolved.

**Waiting list**: People who asked to hear when a full departure has seats again. They hold no seat.
_Avoid_: standby, reserve list

**Date wish**: What someone leaves who wants to hear when a trip without a date gets one. They get one email, and are then forgotten.
_Avoid_: waiting list, which is for a full departure

**Ticket**: What a confirmed guest shows at the meeting point: the trip, the guests of the booking, its reference and a code to scan.
_Avoid_: voucher, boarding pass

**Request**: What the guests of a booking want the company to know, such as an allergy. Field staff read it too.
_Avoid_: remark, special request

**Office note**: What the office writes on a booking for itself. Guests, agents and field staff never see it.
_Avoid_: private note, which is on a conversation

**Review**: What a guest who travelled wrote about a trip, with a rating from 1 to 5. It appears on the booking site.
_Avoid_: testimonial, feedback

**Theme**: The letters, corners and shades of a company's booking site. An Admin chooses one of four: Island, Lagoon, Fiesta or Heritage. The company's color is a separate choice.
_Avoid_: template, skin

**Private note**: Something staff write in a conversation that the customer never sees.

**Post**: A story or tip on a company's blog. It is a draft, scheduled for a later time, or published.

**Move request**: A customer asks to go on another date. Nothing changes until a Manager approves.
_Avoid_: date change (that is the company's own proposal)

**Cancellation request**: A customer asks to cancel some or all guests.

**Cancellation fee**: The part of the price a customer still owes after cancelling. It depends on the days left before the departure.

## Money

**Downpayment**: The part of the price paid to secure a booking.

**Balance**: What is still owed.

**Payment**: Money for a booking. It waits until the office checks it, and only then counts.

**Receipt**: The picture or number with which a guest shows that they paid.
_Avoid_: proof of payment

**Payment receipt**: The page that says what a booking costs, what was paid and what is left. It is made here, and is no tax invoice.
_Avoid_: official receipt, acknowledgement

**Invoice**: The company's own proof of a sale for the BIR, from its booklet or program. Only its number, day and amount are kept here.
_Avoid_: bill, official receipt

**Tax details**: The company's name, TIN and address as its BIR certificate has them, and whether it is VAT-registered.

**Way to pay**: Where guests send money, such as the company's GCash number.

**Dispute**: A guest asks their bank to take back a card payment. The company has a number of days to answer, or the money is lost.

**Refund**: Money that the company sent back.

**Provider**: The business that takes cards and e-wallets for a company, such as PayMongo.
_Avoid_: gateway, processor

**Agent credit**: What an agent may book without paying first. Repaid later.

**Affiliate code**: A code that shows which agent brought a customer and may give a discount.
_Avoid_: referral code

**Vehicle**: A van, bus, car or boat that carries guests, with its number of seats. On screens it is "van" or "boat". One that is no longer used is _out of use_.
_Avoid_: fleet, asset, resource

**Extra**: Something a guest adds to a booking for a price, such as a kayak. It is for one guest or for the whole booking.
_Avoid_: add-on, upsell

**Promo code**: A code of the company itself that gives a discount. In code: an `AffiliateCode` without an agent.
_Avoid_: voucher, coupon

**Gift voucher**: Money for a company's trips that someone buys, often as a present. Its _code_ pays, and its _number_, such as GV-ABCD2345, only names it.
_Avoid_: gift card, gift check, coupon

**Subscriber**: Someone who said yes to a company's news from their own inbox. They don't have to be a guest.
_Avoid_: contact, lead

**News**: An email about new trips and offers for every subscriber. In code: a `Newsletter`.
_Avoid_: campaign, blast

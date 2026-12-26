# Business rules

What the owner agreed about how tours, bookings and agents work. Code, screens and tests follow this file.

- Numbers marked **setting** are starting values that a company will be able to change.
- **On hold** means the rule is agreed but waits until the owner reopens it (D-005, D-114).
- Decision numbers point to [DECISION-LOG.md](DECISION-LOG.md). Words follow [GLOSSARY.md](GLOSSARY.md).

The rule numbers come from the first specification, so they have gaps.

## Customers

- **BR-1.** Customers don't need an account. The booking reference and a guest's last name open a limited view of the booking. Personal details and changes also need a one-time code sent to the lead guest's email, which opens them for one hour (D-058).
- **BR-1a.** A one-time code has 6 digits, works for 10 minutes and locks after 5 wrong tries. Changing the lead guest's email needs a code sent to the old address. If the customer can't reach it, a Manager checks who they are and makes the change.
- **BR-1b.** Failed look-ups never say which detail was wrong, and each connection and booking allows only so many tries (D-058).
- **BR-1c.** For each guest, checkout asks for full name, birthday, address, nationality, email, contact number and WhatsApp number. It also asks for one emergency contact per booking. Only the lead guest needs an address, email and contact number (D-057). Names are entered as on the guest's passport or ID, and a guest may have only one name. A booking a Manager takes needs only the lead guest's name and an email address or contact number to start (D-034).

- **BR-1d.** The booking site takes bookings only after an Admin turned that on. A customer accepts the terms and fees shown, and the booking keeps them with the time they were accepted (D-056).
- **BR-1e.** An online booking is for up to 10 guests. One email address can have 3 unconfirmed ones (D-057), and one connection can hold 10 seats of a departure in a day (D-072).
- **BR-1g.** Guests can write one request on their booking, such as food, health or their hotel. Whoever books, the office and the trip's field staff read it. An office note is only for Managers and Admins (D-081).
- **BR-1f.** A customer can change the lead guest's email 3 times a day, and send 10 requests an hour to move or cancel (D-073).

## Seats

- **BR-14.** An unconfirmed booking holds its seats for a limited time, and held seats count against capacity.
  - Bookings a Manager creates: 24 hours, or a deadline the Manager sets (**setting**, D-012).
  - Online payment: 30 minutes. A guest who sends a receipt keeps the seats for at least 24 more hours (D-012, D-115).
  - A hold ends at the booking cutoff if that comes first.
- **BR-14b.** Seats left = capacity − confirmed seats − active holds. Checking and holding happen in one database transaction, so a seat is never sold twice.
- **BR-14c.** An expired hold stops counting at once, even if the job that cleans it up runs late.
- **BR-14d.** A Manager may go over capacity, with a recorded reason. A departure's capacity can't be set lower than the seats taken (D-033).
- **BR-14e.** Every guest has a seat of their own: Held, Confirmed, Expired or Cancelled. The booking shows the first of Confirmed, Held, Expired and Cancelled that any of its guests has (D-031).
- **BR-14f.** An expired booking can be confirmed or held again only while its seats are free. A cancelled one can't come back (D-031).
- **BR-14g.** After the booking cutoff, a Manager can still add bookings and guests until the trip leaves, but only confirmed ones (D-033).
- **BR-14h.** Anyone can ask to hear when a full date has enough seats for them. Waiting holds no seat. People are told in the order they asked, and a group that needs more than what is free keeps its place while the next one is told (D-083).
- **BR-14i.** Someone who was told has 24 hours before others hear about the same seats. They are told once, and wait again only if they ask again (D-083).
- **BR-14j.** A private departure is for one group. Only someone with its link can see and book it on the site, and only the office sees it otherwise. A group can take every seat in one booking. Whether a departure is private can't change once it is scheduled (D-085).
- **BR-3.** Guests can be added until the booking cutoff if seats are free. An added guest holds a seat until confirmed. The other guests are not affected. A customer can do this too, up to 10 guests on the booking (D-059).

### Whole boats

- **BR-18.** The office puts a boat on offer, which needs a photo and at least one trip with a price. Each trip is a published package (D-135, D-138).
- **BR-18a.** The price is one amount for the first guests, and an amount for each guest after them. The booking keeps the prices it was sold with (D-135, D-139).
- **BR-18b.** A boat takes as many guests as it has seats, or as many as can sleep on board when the trip has more than one day.
- **BR-18c.** A day is free when the boat has no other trip on any day of the new one, is not closed, nothing stops the company that day, and the booking cutoff hasn't passed. A shared trip counts even while it is a draft (D-136).
- **BR-18d.** Checking that a boat is free and holding it happen in one database transaction, with the boat locked, so it is never sold twice.
- **BR-18e.** When a hold runs out, the days are free at once. The group can still pay while nobody else has the boat. A day later, its empty trip is cancelled by itself (D-137).
- **BR-18f.** A trip with a whole boat has one booking only. Nobody else can join it.

### Private vans

- **BR-19.** A ride goes from one place to another, or is a van with its driver for a number of hours. It has one price for the whole van, and says which vans can do it. Guests see it once the office turns it on and one of its vans is in use (D-141, D-147).
- **BR-19a.** A van is busy from the time it needs to reach the pick-up, through the ride, until it is back and the driver has rested. The office sets each of these for the ride, and a booking keeps the ones it was made with (D-142).
- **BR-19b.** A van is free for a ride when nothing else keeps it busy in that time. A shared trip counts for every whole day of it, even while it is a draft, and so does a closed day. Nothing can be booked on a day when the company runs no trips.
- **BR-19c.** The largest van of the ride sets how many guests can come. The app takes the smallest free van that has a seat for each of them (D-141).
- **BR-19d.** Checking that a van is free and holding it happen in one database transaction, with the van locked, so it is never sold twice.
- **BR-19e.** A van with a ride can't go on a shared trip that day, and its day can't be closed. Between shared trips it stays a warning, as in D-089.
- **BR-19f.** When a hold runs out, the time is free at once. The guest can still pay while nobody else has the van. A day later, the empty ride is cancelled by itself.
- **BR-19g.** A ride has one booking only. The way back is another ride with a booking of its own (D-143).

### A booking from the site

It is held for 24 hours (D-030). An accepted payment that covers the downpayment confirms it, or a Manager does by hand. Otherwise its seats are free again when the hold runs out. No money moves through Tourkada.

## Departures

- **BR-6.** Each departure has a minimum number of guests and a decision date, 7 days before it by default (**setting**, D-016). Only guests on confirmed bookings count. If the minimum isn't met on that day, the Manager is alerted and then runs it anyway, moves its bookings, or cancels it. The alert is one email to every active Manager and Admin (D-054).
- **BR-6a.** A departure is Draft, Scheduled, Confirmed or Completed, or else Cancelled or Moved. An open date-change proposal doesn't change its status. Only these changes are possible:
  - Draft → Scheduled, when its package is published and the date is still to come (D-027).
  - Scheduled → Confirmed, when the Manager decides that it will run.
  - Confirmed → Completed, after its departure time.
  - Scheduled or Confirmed → Cancelled, with a reason (D-027).
  - Scheduled or Confirmed → Moved, when its bookings have gone to another departure.
- **BR-6b.** The package, date and time of a departure are fixed once it is Scheduled (D-026). Its capacity, minimum and decision date can still change until it is Completed, Cancelled or Moved.
- **BR-6c.** A schedule creates a Scheduled departure on each of its days, for at most one year, and never twice for the same day. Changing or deleting it updates or removes only upcoming departures that are still Scheduled and have no bookings (D-028).
- **BR-6d.** Nothing can be planned on a blackout date. Departures already on it stay until a Manager cancels them (D-028).
- **BR-7.** Guests are told about every change to their date or itinerary, and it is recorded in the booking's history.
- **BR-7a.** A date change needs an answer from each booking, through its lead guest, within 72 hours or by a deadline the Manager sets (**setting**, D-017). Seats on the new departure are held until then.
  - **Accept:** the booking moves at no extra cost.
  - **Decline:** the guest chooses a full refund or another date.
  - **No answer:** the Manager is alerted to contact the guest. A booking is never moved without an answer. If there is still none by the original date, it is cancelled with a full refund. When the trip was cancelled less than 72 hours before it left, the guests still have 72 hours to choose and the office a day more to call them (D-128).
- **BR-7b.** The Manager may withdraw a proposal before anyone has moved.
- **BR-7d.** While guests are asked to move, the departure keeps its status but takes no bookings, and a guest who leaves pays no fee. After the last answer it is Moved if anyone went to another date, or else Cancelled. If the offered date is cancelled too, the guests choose again (D-053).
- **BR-7c.** A customer may ask to move their own booking. A Manager approves it if seats are free, and the price difference changes the total (D-019). The total is the one the customer saw when they asked, or stays the same for a rate the package no longer has. No seat is held on the new date before that (D-060).

## Cancellations

- **BR-2.** A customer may cancel some guests or the whole booking at any time before departure. The Manager decides how much is refunded, not whether the customer may cancel (D-010). A request can be dismissed only as a duplicate or a mistake, with a reason. A booking that nobody confirmed is cancelled at once, without a request (D-061).
- **BR-2b.** The cancellation fee depends on the calendar days left, in Philippine time (**setting**, D-021):

  | Days before departure | Fee |
  | --- | --- |
  | 14 or more | None |
  | 7 to 13 | 50% of the price |
  | 3 to 6 | 75% of the price |
  | Fewer than 3, or a no-show | 100% of the price |

- **BR-2c.** The fee is a share of the price of the cancelled guests, not of what was paid so far (D-011). A package may also set a minimum non-refundable amount. The higher of the two applies, but never more than the price.
- **BR-2d.** When the company cancels, for any reason including weather, the guest chooses a full refund or a free move. No fee applies. The office can cancel all the trips of a day in one step (D-128).
- **BR-2e.** Seats are released when the Manager records the decision. The customer may withdraw the request until then. The remaining guests keep their booking.
- **BR-2f.** Days are counted from the day the customer asked. If a customer moved to a later date first, cancelling can't cost less than it did on the day they asked to move (D-060).
- **BR-2h.** Only a confirmed seat has a fee. Each booking keeps the fee table and minimum it was sold with, from its package if that has its own, or else from the company (D-041).
- **BR-2g.** The office sends money back itself and writes it down, or sends it back through the provider that took it. It is never more than was paid (D-115, D-127). A Manager can give money back, up to the limit for a booking that an Admin may set. An Admin always can. The suggested refund is the amount paid minus the new total, never less than zero.

## On the day

- **BR-15.** Staff mark each guest as arrived or no-show. A no-show counts as cancelling with zero days left, unless a Manager overrides it with a reason (D-018).
- **BR-15a.** A guest whose balance is unpaid at check-in can't join and counts as a no-show, unless a Manager makes an exception with a reason (D-022, D-125). It applies once a company says how guests can pay. The exception counts for the whole booking.
- **BR-15j.** Whoever runs a trip can write down cash from the day of the trip until it is completed, never more than what is left. It counts at once, it can't be changed, and it never confirms a seat. A payment by bank or GCash still needs the office (D-125).
- **BR-15b.** Field staff see only their assigned departures. They see each guest's name, contact number, emergency contact and balance, and what the guests asked for, never birthdays, addresses or proof of payment. There are two exceptions. One is the passenger list for the port, with ages and addresses, from the day before a trip they run (D-129). The other is a private ride, whose driver sees where to pick up and drop off its guests, and their flight (D-145). They can't change prices, edit bookings, give refunds or export guests.
- **BR-15c.** Marks can be made and changed from the day of the trip until the departure is completed. A Manager can override a no-show even after that (D-035).
- **BR-15d.** Field staff lose access to a trip's guests once it is completed (D-036).
- **BR-15e.** A booking has a ticket while it has a confirmed guest and its trip is still to run. The ticket always shows how the booking is now, so a printed one can be out of date (D-082).
- **BR-15f.** A ticket is refused when the booking is of another company, cancelled, not confirmed, for another date, or for a trip the person who scans doesn't run. The page says which, and shows no guests (D-082).
- **BR-15g.** A mark made without a signal counts from the moment it was made. It never undoes what someone decided later, and it is refused once the trip is completed (D-094).
- **BR-15h.** A phone keeps the list of guests from the day before the trip until its last day, and never after the trip is completed or the person signed out (D-094).
- **BR-15i.** Guides report about a trip from its first day. An incident emails every Manager and Admin at once, without its words (D-095).

## Emails

- **BR-16.** Emails about a booking go to its lead guest, or to its agent when the lead guest has no address. If there is neither, the booking says so (D-052).
- **BR-16a.** Only confirmed bookings get a confirmation, and a second one only when a Manager asks for it (D-052).
- **BR-16b.** Confirmed guests are reminded once, 3 days before the trip, if the company confirmed the departure or it reached its minimum (D-052).
- **BR-16c.** When the itinerary, what is included, the meeting point or the check-in information changes, everyone with a seat on a coming departure is told what changed, unless only the wording changed (D-052).
- **BR-16d.** Every email is kept with its booking. One that is no longer true when its turn comes isn't sent (D-052).

## Reviews

- **BR-17.** Only the lead guest of a booking can review a trip, once it is over and at least one confirmed guest of theirs wasn't a no-show. A booking has one review, which the guest can change or delete for 60 days (D-078).
- **BR-17a.** Guests are asked once, the day after the trip, and never more than 14 days after it. Nobody is asked until an Admin turns it on (D-078).
- **BR-17b.** Every rating counts and stays. A Manager can take a review off the site only for offensive words, private details, another subject, or because the guest asked. The reason goes in the audit log (D-078).
- **BR-17c.** A review stays when a guest's details are deleted by themselves, because the guest wrote it for everyone. It is deleted when the guest asks (D-078).

## Agents

- **BR-9a.** An agent books for their own customers and sees only those bookings. Their bookings hold seats for the usual 24 hours, and a Manager confirms them (D-045).
- **BR-9b.** An agent may keep guests' details up to date until the trip leaves, add guests until the booking cutoff, and cancel a booking that nobody confirmed yet. For confirmed guests they send a request to cancel (D-049). Prices, confirmed bookings and going over capacity are for a Manager (D-045).
- **BR-9c.** A suspended agent loses access at once, and their bookings stay. An agent who brought bookings can't be deleted (D-045).
- **BR-9.** A discount an agent asks for has no effect until a Manager approves it. Above 10% of any guest's price, an Admin has to. Nobody answers their own request (D-047).
- **BR-10.** A Manager sets the discount of each affiliate code: none, a percentage or a fixed amount, with optional dates. The code records the referral even without a discount, or outside its dates. A booking keeps the discount it got when it was made (D-046).
- **BR-10c.** A promo code belongs to the company, not to an agent. It always has a discount, gives nobody points, and stops working outside its dates. Agents can't use it (D-087).
- **BR-10d.** A code can have a limit: how many bookings can have its discount. A booking counts while someone in it has a seat. At the limit, a promo code stops, and an agent's code still records the referral (D-087).
- **BR-10e.** Discounts and codes come off the price of the seat, never off an extra (D-088).
- **BR-10a.** Only one discount applies to a booking: the larger one, for each guest (D-015, D-046).
- **BR-10b.** Points are given when the departure is completed, based on the final total: 1 point for every ₱100 paid by guests who travelled (D-014, D-048).
- **BR-8.** Agent credit is paid later, covers the full price and is blocked at the limit. Repayments restore it once a Manager checks them. Refunds go back to the credit, never to the guest (D-013, on hold).

## Prices and payments

- **BR-11.** A package has one standard price and may have extra rates, such as foreign guest, child or senior. The booking keeps the price and terms it was sold with.
- **BR-14k.** Every guest needs a seat on the road and a seat on the water, when a departure has both. So the seats of vans and of boats are counted apart, for confirmed and held guests. Too few is a warning, not a refusal (D-089).
- **BR-14l.** A customer is the lead guest of a booking. Two bookings belong to one customer when they have the same email address, or the same number and no address. A new booking brings along their birthday, address, nationality and WhatsApp number only while the last name stays the same (D-090).
- **BR-14m.** Every booking is picked up at one of its package's places, or comes to the meeting point. The time is the departure time minus the minutes of the place. The office hears when a guest or an agent changes it (D-091).
- **BR-14n.** A guest has at most one room, and only on the departure they travel on. When a room is removed or their booking moves to another date, they are without one (D-092).
- **BR-14o.** Every confirmed guest of a package with a waiver signs it once, before the trip is over. Without a signature they are named as missing, and the guide decides (D-093).
- **BR-14p.** News goes only to people who said yes from their own inbox. One press stops it at once. Emails about their bookings still come (D-098).
- **BR-14q.** A booking made before Tourkada comes in confirmed, at the price agreed then, and takes a seat like any other. The company's old number can come in only once (D-099).
- **BR-11b.** An extra keeps the price of the day it was added. It counts in the total, the cancellation fee and the points. When a booking moves to another date, its extras go with it at the same price. Only the office changes the extras of a guest who is on the booking already (D-088).
- **BR-11a.** A departure can have a standard price of its own. The package's extra rates then go up or down in the same proportion, rounded to whole pesos. Bookings that exist keep their prices (D-084).
- **BR-12.** Prices are in Philippine pesos (D-007). The site may show US dollars as a guide only.
- **BR-12a.** The profit of a departure is what its guests owe minus its costs. A confirmed guest owes the price, and someone who cancelled or never came owes the fee. A no-show that a Manager excused owes nothing (D-096).
- **BR-5a.** The downpayment is set per package, with a default of 30% of the price. The balance is due by check-in, or a number of days before the trip that the company chooses. A booking keeps the downpayment and the day it was sold with (D-020, D-115).
- **BR-5.** A payment confirmed by the payment provider confirms the booking. Transfers and cash need a Manager or an Admin to check them (D-115).
- **BR-5c.** Payment status is worked out from the total and the payments, never typed in.
- **BR-5d.** A payment counts once. The same receipt number is refused for any other booking of the company, and accepted money can't be changed or deleted (D-115).
- **BR-5e.** Money for seats that someone else has by now is kept as paid, and never confirms those seats. The office then offers another date or gives it back (D-115).
- **BR-5f.** An online payment counts when the provider itself says that the money is there (D-118).

### Gift vouchers

- **BR-20.** A gift voucher holds an amount in pesos. It pays for any trip, boat or van of the company that sold it, in as many parts as the holder likes (D-150).
- **BR-20a.** Every peso on a voucher pays once. Using it locks the booking and then the voucher, and the database refuses more than the voucher holds.
- **BR-20b.** A voucher never expires, and what is left on it stays usable. Whoever has the code can see how much that is (D-151).
- **BR-20c.** It works once the company has the money: the provider says so, or a Manager or an Admin checked it. Before that, nobody sees its code (D-152).
- **BR-20d.** Money that a voucher paid goes back onto the same voucher, and never out as cash (D-152).
- **BR-20e.** The buyer can get the money back from the office while nothing is used. The voucher then stops working (D-153).
- **BR-20f.** Whoever has the code can use it, so only the buyer and the office see it. It stays out of logs and the audit log.
- **BR-20g.** Nothing is taken from a voucher when the seats of a booking are gone.

### Receipts and invoices

- **BR-21.** Tourkada makes no tax invoice. No page, button or email calls something of ours an invoice or an official receipt (D-156).
- **BR-21a.** A payment receipt shows the seller's registered name, TIN and address, and in bold: "THIS DOCUMENT IS NOT VALID FOR CLAIM OF INPUT TAX." (D-157).
- **BR-21b.** The number of an invoice belongs to one booking. A booking can have more than one invoice, such as when guests are added later.
- **BR-21c.** A booking needs an invoice when its trip has left and someone owes for it, when a cancelled booking keeps a fee, or when its guest asked. One invoice is enough to take it off the list, and so is a Manager who writes why none is needed (D-159).
- **BR-21d.** The page of a booking says so when its invoices and what the guests owe differ. The company corrects that in its own books.
- **BR-21e.** The name, address and TIN of the buyer are personal details. They are encrypted, and go when the guest's details go.

### Comparing payments with the provider

- **BR-22.** Every day for a week, and then every week for 90 days, Tourkada asks the company's provider about each online payment. A Manager can ask at any time. A payment that the provider has and we don't counts at once, like any other online payment (D-162, D-163).
- **BR-22a.** Money that went back at the provider, and isn't written down, waits for the office. A Manager writes it down once, or leaves it with a reason (D-164). It comes back when more goes back to the guest. The limit for refunds counts here too.
- **BR-22b.** A payment that we counted and the provider doesn't have is shown to the office. It stays counted, because accepted money never changes by itself.
- **BR-22c.** When a provider doesn't answer, nothing changes, and the page says when it was last asked.
- **BR-22d.** A card dispute is shown from the day the provider tells us, with the last day to answer. The office gets an email when it comes, at least two days before the last day, and when it ends (D-165).
- **BR-22e.** The company answers a dispute at the provider. A lost one waits as money that went back, and the guest gets no email about it (D-167).
- **BR-22f.** Payments and disputes at the provider that have nothing to do with Tourkada are never shown.

## Not decided

Anything not listed here or in the decision log is undecided. See [OPEN-QUESTIONS.md](OPEN-QUESTIONS.md).

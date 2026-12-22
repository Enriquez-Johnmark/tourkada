# Decision log

Decisions are numbered once and never renumbered. A changed decision gets a new row, and the old one says which row replaced it.

**Decided by:** "Owner" means the owner chose or confirmed it. "Built, to confirm" means it was needed to build something and the owner can still change it. "Accepted in advance" means the owner agreed on 2026-12-22 to every recommended answer, so that work could go on, and can still change it.

| ID | Date | Decision | Decided by | Why | Look again if |
| --- | --- | --- | --- | --- | --- |
| D-001 | 2026-12-22 | One app in Laravel for Rust with Inertia, React, TypeScript, Tailwind and shadcn/ui, on PostgreSQL. | Owner | One codebase serves the portal, the booking site and the agent portal. | The framework, still before version 1.0, blocks something we need |
| D-002 | 2026-12-22 | The product is **Tourkada**. Red Carabao is one of its client companies. | Owner | The product is for many tour operators. | A trademark or business name check finds a conflict (OQ-006) |
| D-003 | 2026-12-22 | Many companies share one PostgreSQL database, and row-level security keeps them apart ([ADR 0001](../adr/0001-one-database-with-row-level-security.md)). | Owner chose many companies on PostgreSQL; the method is built, to confirm | A forgotten filter in code still can't leak data. | A client needs its own database |
| D-004 | 2026-12-22 | Each company has its own web address under the main domain. It can't be changed after the company is added ([ADR 0002](../adr/0002-the-web-address-chooses-the-company.md)). | Built, to confirm | Links in emails and bookmarks keep working. | Companies ask to rename it |
| D-005 | 2026-12-22 | Everything about payments is **on hold**, including subscription billing. | Owner | The owner reopens it when ready. | The owner reopens it |
| D-006 | 2026-12-22 | Guests are both Filipino and foreign. | Owner | It affects names, phone numbers, addresses and later payments. | — |
| D-007 | 2026-12-22 | Prices are in Philippine pesos only. Times are in Philippine time. | Built, to confirm | The companies are in the Philippines. | A company outside the Philippines signs up (OQ-005) |
| D-008 | 2026-12-22 | The same email address has a separate account and password at each company ([ADR 0003](../adr/0003-a-separate-account-at-each-company.md)). | Built, to confirm | Companies never learn about each other's staff. | People who work for several companies find it a burden |
| D-009 | 2026-12-22 | The Tourkada team can't open a company's staff, packages or bookings. Help inside an account needs W1.10, which records every visit. | Built, to confirm | Companies must be able to trust us with their guests' details. | Support is impossible without it |
| D-010 | 2026-12-22 | Customers can cancel. The Manager decides only how much is refunded. | Owner | The two first documents disagreed. | — |
| D-011 | 2026-12-22 | The cancellation fee is a share of the price, not of the amount paid. | Owner | Otherwise people who paid only a downpayment lose less. | — |
| D-012 | 2026-12-22 | Unpaid seats are held 30 minutes for online payment and 24 hours for manual proof. | Owner | Unpaid bookings must not block seats for days. | Real use shows the times are wrong |
| D-013 | 2026-12-22 | Agent credit is paid later, covers the full price and is blocked at the limit. | Owner | Staff must not ask the guest to pay again. | — |
| D-014 | 2026-12-22 | Agent points are given only after the departure has run. | Owner | Points never need to be taken back. | — |
| D-015 | 2026-12-22 | Only one discount applies to a booking. | Owner | Stacked discounts are hard to predict. | — |
| D-016 | 2026-12-22 | Whether a departure runs is decided 7 days before it. | Owner | Guests need time to change plans. | A package needs longer |
| D-017 | 2026-12-22 | Guests get 72 hours to answer a proposed date change. | Owner | Seats on the new date can't be held forever. | — |
| D-018 | 2026-12-22 | A no-show counts as cancelling with zero days left. | Owner | One fee table covers both. | — |
| D-019 | 2026-12-22 | Moving one booking to another date needs a Manager's approval. | Owner | Seats and prices may differ. | — |
| D-020 | 2026-12-22 | The downpayment is 30% by default. The balance is due by check-in. | Owner | A starting value that each package can change. | — |
| D-021 | 2026-12-22 | Cancellation fees are none at 14 or more days, 50% at 7 to 13, 75% at 3 to 6, and 100% under 3. | Owner | Starting values that can be changed in settings. | — |
| D-022 | 2026-12-22 | A guest who can't pay the balance on arrival is a no-show, unless a Manager makes an exception. | Owner | Field staff need a clear rule. | — |
| D-023 | 2026-12-22 | Work goes straight to `main` in small commits, written and signed by the owner. | Owner | A simple history that is easy to read. | More people join the project |
| D-024 | 2026-12-22 | Documents and agent skills follow the layout of the owner's Recordant project. | Owner | The owner and the agents already know it. | — |
| D-025 | 2026-12-22 | A brand color is accepted only if white text on it is easy to read (4.5:1). | Built, to confirm | Buttons stay readable whatever color a company picks. | A company can't use its real color |
| D-026 | 2026-12-22 | The package, date and time of a departure are fixed once it is scheduled. | Accepted in advance | A date change needs an answer from every booking (BR-7a), so it can't be a quiet edit. | Managers often fix mistakes before anyone has booked |
| D-027 | 2026-12-22 | A departure can be scheduled only if its package is published, and cancelling one needs a reason. Only a draft can be deleted. | Accepted in advance | Guests can only book a published package, and they will ask why a trip was cancelled. | — |
| D-028 | 2026-12-22 | A schedule creates departures that are already Scheduled. A change rewrites those nobody has booked or decided about, even if they were edited one by one. Blackout dates cover the whole company, and only warn about departures already on them. | Accepted in advance | A year of departures can't be scheduled one by one, and a trip with guests must never disappear by itself. | One package needs its own blackout dates |
| D-029 | 2026-12-22 | Anyone active at the company can run a departure, not only Field staff. Two trips on the same days are allowed with a warning. | Accepted in advance | In small companies the Manager also guides, and a short trip can leave time for another one. | — |
| D-030 | 2026-12-22 | While payments are on hold, a booking made on the public site holds its seats for 24 hours, the same as one a Manager creates (answers OQ-002). | Accepted in advance | One rule is easy to explain, and a day gives the office time to answer. | Managers often confirm later than a day |
| D-031 | 2026-12-22 | Each guest holds a seat of their own, and the booking's status follows its guests: Confirmed if anyone is confirmed, then Held, Expired or Cancelled. A cancelled guest or booking can't come back. | Accepted in advance | An added guest can wait for a confirmation without putting the others at risk (BR-3). A cancelled seat may already be sold. | — |
| D-032 | 2026-12-22 | A booking's history keeps guests' names and prices, but says only which personal details changed, never what they were. | Accepted in advance | History can't be deleted, and guests may ask us to delete their details (W14.5). | A lawyer says more or less must be kept (OQ-008) |
| D-033 | 2026-12-22 | After the booking cutoff, a Manager can still book until the trip leaves, but must confirm the seats at once. The capacity can't be set lower than the seats taken. | Accepted in advance | Walk-ins come on the day. A hold after the cutoff would end at once. | — |
| D-034 | 2026-12-22 | A booking needs only the lead guest's name and an email address or contact number to start. Every other detail can follow. | Accepted in advance | A Manager must be able to save it during a call. | — |
| D-035 | 2026-12-22 | Guests can be marked as arrived or no-show from the day of the trip until the departure is completed. A Manager can override a no-show at any time, even later. | Accepted in advance | Guests gather before the departure time, and often explain an absence only days later. | — |
| D-036 | 2026-12-22 | Field staff see guests' names and numbers only while a trip they run isn't completed. WhatsApp numbers count as contact numbers. Managers can open the check-in of every departure. | Accepted in advance | The guide needs to call people on the day, and has no reason to keep their numbers after it. | — |
| D-037 | 2026-12-22 | Passports, IDs and waivers aren't checked at check-in (answers OQ-010). A package can ask for them in its check-in information. | Accepted in advance | Storing copies of IDs adds privacy duties, and day tours rarely need them. | A client sells trips that need them by law |

# Open questions

Questions only the owner, a lawyer or an accountant can answer. When one is answered, the answer goes in [DECISION-LOG.md](DECISION-LOG.md) and the row here says which decision it became. An item in the roadmap that waits for an answer names the question.

## Needed soon

| ID | Question | Suggested answer | Blocks |
| --- | --- | --- | --- |
| OQ-001 | Which email service sends real emails? Until then, emails are only written to the log. | Compare Postmark, Resend and Amazon SES by price and delivery before the first client uses the app | W11.1 |
| OQ-002 | While payments are on hold, how long does a booking from the public site hold its seats before a Manager confirms it? | 24 hours, the same as a booking a Manager creates | W5.2, W6.5 |
| OQ-003 | Where are pictures and logos stored? | A private S3-compatible storage bucket, with one folder per company | W1.6, W3.4 |
| OQ-004 | Where does Tourkada run? | A managed host with PostgreSQL, daily backups and a region close to the Philippines | W14.1 |

## Needed before launch

| ID | Question | Suggested answer | Blocks |
| --- | --- | --- | --- |
| OQ-005 | Are all client companies in the Philippines, and do they all charge in pesos? | Yes | D-007 |
| OQ-006 | Is the name Tourkada free to use as a trademark and business name? | Check with IPOPHL, DTI and SEC before paying for branding | D-002 |
| OQ-007 | Does the public booking site open before online payments exist? | Yes, for one company first, with a clear note on how to pay | Gate 2 |
| OQ-008 | How long are guest details kept after a trip? | Ask a lawyer; delete what the law doesn't require | W14.5 |
| OQ-009 | Must Tourkada and its companies register with the National Privacy Commission, and do privacy laws in guests' home countries apply? | Ask a lawyer | W14.6 |
| OQ-010 | Are passports, IDs or waivers needed at check-in? | No, unless a package asks for them | W9.2 |

## Needed for later stages

| ID | Question | Suggested answer | Blocks |
| --- | --- | --- | --- |
| OQ-011 | What does each plan include, such as number of staff, packages or bookings? | Decide after the first client has used it for a month | W1.13 |
| OQ-012 | What is the largest discount an agent may ask for, and when does it need an Admin? | Up to 10% by a Manager, more by an Admin | W10.4 |
| OQ-013 | How are agent points earned and used, and do agents also earn commission? | — | W10.5 |
| OQ-014 | Should WhatsApp send notifications, or is it only a contact detail? | Only a contact detail at first | W11.3 |
| OQ-015 | Does a blog post need approval before it is published? | No | W12.1 |
| OQ-016 | Which reports and exports do Admins and Managers need? | — | W12.3 |

## On hold with payments (D-005)

| ID | Question |
| --- | --- |
| OQ-017 | Which payment provider? PayMongo was recommended, because it takes foreign cards and refunds QR Ph. |
| OQ-018 | Do foreign and Filipino guests pay the same price? Packages already support extra rates. |
| OQ-019 | Which packages have supplier costs that can't be recovered, and need a higher downpayment or stricter fees? |
| OQ-020 | Who pays the provider's or bank's fee on a refund, and is travel credit offered instead of cash? |
| OQ-021 | Above what amount does a refund need an Admin? |
| OQ-022 | How often must agents repay their credit, and what happens when they are late? |
| OQ-023 | Is each company VAT-registered and accredited by the Department of Tourism, and what must its invoices show? Ask an accountant. |

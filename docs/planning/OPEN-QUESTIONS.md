# Open questions

Questions only the owner, a lawyer or an accountant can answer. When one is answered, the answer goes in [DECISION-LOG.md](DECISION-LOG.md) and the row here says which decision it became. An item in the roadmap that waits for an answer names the question.

## Needed soon

| ID | Question | Suggested answer | Blocks |
| --- | --- | --- | --- |
| OQ-001 | Which email service sends real emails? Until then, emails are only written to the log. | Compare Postmark, Resend and Amazon SES by price and delivery before the first client uses the app | W11.1 |
| OQ-003 | Where are pictures and logos stored? | A private S3-compatible storage bucket, with one folder per company | W1.6, W3.4 |
| OQ-004 | Where does Tourkada run? | Laravel Cloud in Singapore, after a trial. [The comparison](HOSTING.md) has the prices and the reasons | W14.1 |

## Needed before launch

| ID | Question | Suggested answer | Blocks |
| --- | --- | --- | --- |
| OQ-005 | Are all client companies in the Philippines, and do they all charge in pesos? | Yes | D-007 |
| OQ-006 | Is the name Tourkada free to use as a trademark and business name? | Check with IPOPHL, DTI and SEC before paying for branding | D-002 |
| OQ-008 | How long are guest details kept after a trip? | Ask a lawyer; delete what the law doesn't require | W14.5 |
| OQ-009 | Must Tourkada and its companies register with the National Privacy Commission, and do privacy laws in guests' home countries apply? | Ask a lawyer | W14.6 |

## Needed for later stages

| ID | Question | Suggested answer | Blocks |
| --- | --- | --- | --- |
| OQ-011 | What does each plan include, such as number of staff, packages or bookings? | Decide after the first client has used it for a month | W1.13 |
| OQ-014 | Should WhatsApp send notifications, or is it only a contact detail? | Only a contact detail at first | W11.3 |
| OQ-015 | Does a blog post need approval before it is published? | No | W12.1 |
| OQ-024 | Do the client companies also sell flights, hotels, visas or trips abroad, as many travel agencies do? Tourkada is for companies that run their own trips. | No at first. Such sales need other suppliers, licences and passport details | — |
| OQ-025 | Which languages should the booking site have besides English, and who checks each translation? | Wait for the first company, and start with the one language that most of its foreign guests read. Every later change must then be written in each language, and a wrong word about fees or safety is worse than English | W15.3 |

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

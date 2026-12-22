# If guest details leak

What to do when someone may have seen, taken, changed or lost personal details. **A lawyer hasn't read this yet (OQ-009).**

The clock starts when you know, or have good reason to believe, that it happened. The National Privacy Commission (NPC) must hear within **72 hours**. Don't wait until you know everything: tell them what you know, and add the rest later.

Keep names, phone numbers and passwords out of this file, because the repository is public. Write who does what in a private document that you can open when Tourkada is down.

## Who must report

Each tour company decides why its guests' details are collected, so the company reports to the NPC and to its guests. Tourkada keeps the details for them, so Tourkada tells each company at once and gives it the facts. A breach of the Tourkada team's own accounts is Tourkada's to report.

## The first hour

1. **Write down the time** and what made you notice. Keep a log of every step from now on.
2. **Stop it.**
   - One person's account: an Admin suspends them on the Staff page. For someone on the Tourkada team, use the team page. That also ends their visits to companies.
   - One company: suspend it on its page at the team's site. Its site and staff pages close, and nothing is deleted.
   - Stolen sessions, or you don't know: run the command below on the server. It signs out all staff and customers.
   - A stolen database password or other secret: replace it at the host, then restart the app.
   - A stolen `APP_KEY`: move it to `APP_PREVIOUS_KEYS`, make a new one, and encrypt the stored details again. Without the old key, encrypted details can't be read.
3. **Keep the evidence.** Save the server's logs and a copy of the database before you repair anything. Don't delete guests' details, because that also removes them from the history.

```bash
cargo run -- platform:sign-everyone-out
```

## The first day

1. **Find out what was reached.** The audit log shows who signed in, from where, and what they changed. It also shows most downloads. It doesn't show who only looked at a page, so check the server's logs too.
2. **List the companies and count the guests.** For each company, write down which details were reached: names, contact details, birthdays, addresses, nationalities, emergency contacts, messages.
   - Birthdays, addresses and emergency contacts are encrypted. A copy of the database without `APP_KEY` doesn't show them. Names, emails and phone numbers of guests aren't encrypted.
3. **Tell each company** by phone and by email, with the text below.
4. **Call the lawyer.** They decide with each company whether the breach must be reported. When in doubt, prepare the report.

## Within 72 hours

1. **Each company reports to the NPC** through its online system, the Data Breach Notification Management System. Make the account before you need it.
2. **Each company tells its guests**, one by one and not only on a website, when the breach could seriously harm them.

A delay is allowed only as long as it takes to find out how large the breach is, to stop more details from leaking, or to make the system safe again.

The report says:

- what happened, when, how it was found, and how many people it concerns
- which details were reached
- what it could mean for those people
- what was done to stop it, to lessen the harm, and to keep it from happening again
- who to contact, with a phone number and an email address

## Afterwards

- Write down what happened, what it caused and what was done, even when it didn't have to be reported. The NPC also expects a yearly summary of such incidents.
- Fix the cause, with a test that fails without the fix.
- Add what you learned to this plan.

## Text for a company

> Subject: Your guests' details may have been seen by someone else
>
> On [day and time, Philippine time] we found that [what happened, in one sentence].
>
> It concerns [number] of your guests. These details may have been seen: [list].
>
> We stopped it by [what was done] at [time]. We are still finding out [what isn't known].
>
> The law may ask you to tell the National Privacy Commission within 72 hours, and to tell your guests. We will send you the list of guests and the facts for your report by [time]. Call [name and number] with any question.

## Text for a guest

> Subject: Your details with [company] may have been seen by someone else
>
> On [day], someone may have seen details from your booking [reference]: [list].
>
> We have stopped it, and we [what was done].
>
> Be careful with messages that mention your trip and ask for money or a code. We never ask for a password. [What else they can do.]
>
> We're sorry. Call or write to [name, phone, email] with any question.

## Practice

Once before launch and then every year, take an hour and pretend that one Manager's laptop was stolen. Go through the first hour and the first day, and write down what was missing.

## What a lawyer must check

- Which breaches must be reported, and whether a small number of people changes that.
- Whether Tourkada or each company reports, and what their agreement must say about it.
- When the 72 hours start for a company: when Tourkada finds out, or when the company hears.
- How soon the full report is due after the first one, and when the yearly summary is due.
- How guests must be told, and whether laws in their home countries add something.

## Where the rules come from

NPC Circular 16-03 on personal data breach management, and NPC Advisory 2026-02 on the online system. Both are on [privacy.gov.ph](https://privacy.gov.ph). This plan was written in December 2026 from the NPC's and a law firm's summaries of them, not from their full text.

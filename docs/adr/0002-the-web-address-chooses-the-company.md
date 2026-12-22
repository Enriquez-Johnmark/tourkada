# 0002: The web address chooses the company

**Status:** In use since 2026-12-22 (D-004). To be confirmed by the owner.

## Context

Every request must know its company before anyone signs in, because the booking site is public. Guests should also see the company they are booking with, not Tourkada.

## Decision

- Each company has its own address, `<company>.<domain>`. The Tourkada team uses `admin.<domain>`. The main domain only helps staff find their company.
- The first part is chosen when the company is added and can't be changed.
- Some names are reserved, such as `www`, `api` and `support`.
- Sign-in cookies belong to one address, so being signed in at one company means nothing at another.

## Consequences

**Good**

- A booking site and its portal are clearly one company's.
- A company's own domain can be added later as a second address (W1.11).

**Bad**

- Hosting needs a wildcard domain name and a wildcard HTTPS certificate.
- A company that changes its name keeps its old address until renaming is built.
- Someone who works for two companies signs in twice.

## Alternatives

- **A path, such as `/red-carabao/packages`:** easier to host, but all companies would share cookies, and the site would look like Tourkada's.
- **A company switcher after sign-in:** doesn't work for a public booking site.

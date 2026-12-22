# 0003: A separate account at each company

**Status:** In use since 2026-12-22 (D-008). To be confirmed by the owner.

## Context

One person may work for two tour companies. Their email address could be one account with two memberships, or two accounts.

## Decision

An email address is unique within a company, not across Tourkada. A person at two companies has two accounts, each with its own password, role and history.

## Consequences

**Good**

- A company never learns that its staff also work elsewhere.
- An Admin can suspend, sign out or delete their staff without affecting another company.
- User records follow the same row policies as everything else.

**Bad**

- People at two companies keep two passwords.
- Joining accounts later would need a migration and a way to prove both belong to one person.

## Alternatives

- **One account with memberships:** handier for people at several companies. But sign-in would have to read across companies, and one company's Admin could affect an account another company relies on.

# Domain docs

How the engineering skills should use this repository's own documents.

## Read before exploring

- [`docs/planning/GLOSSARY.md`](../planning/GLOSSARY.md): the words to use, and the ones to avoid.
- [`docs/planning/BUSINESS-RULES.md`](../planning/BUSINESS-RULES.md): what the owner agreed for bookings, seats, cancellations and agents.
- [`docs/planning/DECISION-LOG.md`](../planning/DECISION-LOG.md): every confirmed decision, by number.
- [`docs/adr/`](../adr/README.md): the few decisions that are hard to reverse, with their reasons.

There is one context, so there is no `GLOSSARY-MAP.md`.

## When a skill writes documents

- A new term goes in `docs/planning/GLOSSARY.md`, not a `GLOSSARY.md` at the root.
- A decision goes in `docs/planning/DECISION-LOG.md` once the owner confirms it. Add an ADR only if it is hard to reverse, surprising without its background, and a real trade-off.
- A question for the owner goes in `docs/planning/OPEN-QUESTIONS.md`.

## Use the words, and point out conflicts

Use the glossary's terms in issue titles, test names, code and screens. If your work goes against a decision, say so by number ("this goes against D-016") instead of quietly overriding it.

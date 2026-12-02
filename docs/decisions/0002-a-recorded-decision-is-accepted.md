---
status: accepted
date: 2026-12-01
---

# A recorded decision is accepted

## Context and Problem Statement

Decision records usually carry statuses such as proposed, accepted or deprecated. Each one is another way for a record to say something the project no longer does. Which statuses should a record in `docs/decisions/` be allowed to have?

## Considered Options

* All MADR statuses
* Recorded means accepted

## Decision Outcome

Chosen option: "Recorded means accepted", because every other status is a way for a record to describe what the project no longer does.

Records are written in MADR 4.0, one file per record named `NNNN-title.md`, with `status` and `date` in the front matter. A record's status is `accepted`. It changes only once, to `superseded by ADR-NNNN`, when a newer record replaces it. A record is never edited after it is recorded, except to mark it superseded.

### Consequences

* Good, because a reader can trust any record not marked superseded.
* Bad, because proposals have to be discussed somewhere else until they are agreed.

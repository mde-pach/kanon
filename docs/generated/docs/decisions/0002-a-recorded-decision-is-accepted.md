# 0002 A recorded decision is accepted

Accepted · 2026-12-01
{: .kanon-meta }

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

## Scenarios tagged @adr-0002 {: #tagged }

<h3><a href="../../../compatibility/features/">Shared features</a></h3>

- [An accepted record with a scenario passes](../../compatibility/features/index.md#an-accepted-record-with-a-scenario-passes)
- [Only accepted and superseded are allowed](../../compatibility/features/index.md#only-accepted-and-superseded-are-allowed)
- [A superseded record names the record that replaces it](../../compatibility/features/index.md#a-superseded-record-names-the-record-that-replaces-it)
- [A record needs a date](../../compatibility/features/index.md#a-record-needs-a-date)


---
type: Requirement
id: REQ-SMT-039
name: "Hobsmith shall record usage in the units each ecosystem reports, and report it against results"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-037
breakdownAdr: ADR-SMT-018
amendments:
  - date: 2026-12-24
    by: claude
    reason: "An overview for a period in place of a report by goal; no figures of a gateway; approved by the owner on 24 December 2026"
    kind: scope-change
    ref: ADR-SMT-018
verificationMethod: test
---
1. {#record} For each attempt Hobsmith shall record tokens, cost and time, as far as the agent reports them.
2. {#unknown} What an agent does not report shall be shown as unknown, never as zero.
3. {#show} Hobsmith shall show usage for a period, by profile, model and kind of work, and how much of it went into attempts that did not finish.
4. {#no-stop} Hobsmith shall not stop work because of its accumulated usage.

## Rationale

The owner wants usage tracked now and budget limits left open (ADR-SMT-018). Ecosystems count use
in different units, so each is kept as reported.

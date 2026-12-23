---
type: Requirement
id: REQ-SMT-039
name: "Hobsmith shall record usage in the units each ecosystem reports, and report it against results"
status: review
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-037
breakdownAdr: ADR-SMT-018
verificationMethod: test
---

Hobsmith shall record the usage of every attempt and every planning round, and shall report it for
a goal and for a period.

1. {#units} Hobsmith shall record usage in each unit available: tokens, cost, an ecosystem's credits, and elapsed time.
2. {#unknown} Hobsmith shall record a figure as unknown where an ecosystem does not report it, and shall not record it as zero or estimate it.
3. {#report} Hobsmith shall report, for a goal and for a period: usage per accepted step, usage on attempts that did not pass, usage on planning, usage on checking agents, and each of these by ecosystem, model and task kind.
4. {#independent} Where a model gateway reports usage, Hobsmith shall use the gateway's figure in preference to the agent's.
5. {#blocked-rate} The report shall show, for each agent profile, how many attempts ended with the agent declaring the task blocked.
6. {#no-limit} Hobsmith shall not stop or refuse work on account of accumulated usage.

## Rationale

The owner wants usage tracked now and budget limits left open (ADR-SMT-018). Ecosystems count use
in different units, so each is kept as reported.

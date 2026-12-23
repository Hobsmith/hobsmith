---
type: Requirement
id: REQ-SMT-035
name: "Hobsmith shall verify and record the external tools it relies on"
status: review
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-038
breakdownAdr: ADR-SMT-015
verificationMethod: test
---

Hobsmith shall take from configuration which external tool serves each reused function: driving
each ecosystem's agent, the sandbox, the model gateway, and reading test and coverage reports.

1. {#startup} At start-up Hobsmith shall check that each configured external tool is present at the pinned version or within the pinned range, and shall refuse to run, naming the tool, when one is not.
2. {#recorded} Hobsmith shall record with each attempt the name and version of each external tool the attempt used.
3. {#formats} Hobsmith shall read test results and coverage from standard report formats, and shall not require a tool of its own inside the product's build.

## Rationale

Hobsmith reuses what ecosystems and existing tools provide (ADR-SMT-015). Many of those tools change
quickly, so what was used must be known and repeatable.

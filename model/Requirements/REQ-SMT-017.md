---
type: Requirement
id: REQ-SMT-017
name: "Changed content that no check covers shall fail the attempt unless a waiver is recorded"
status: review
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-003
breakdownAdr: ADR-SMT-010
verificationMethod: test
---
Hobsmith shall fail an attempt when content it changed is covered by no check. For code, coverage
is taken from the reports the checks produce. For an artefact in the model, covered means that
the model's validation finds it valid, linked to what it derives from or satisfies, and, where it
requires verification, verified by something.

1. {#waiver} A waiver shall be recorded with its reason and shown in the summary.
2. {#missing-report} A coverage report that is missing or empty, where one is required, shall fail the attempt.

## Rationale

Code that no check covers is a failure, not a pass. Scoping it to the change keeps it practical and
language-neutral (ADR-SMT-010).

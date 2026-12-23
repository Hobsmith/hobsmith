---
type: Requirement
id: REQ-SMT-003
name: "A result shall pass only on checks that its author cannot influence"
status: approved
reqClass: stakeholder
reqDomain: system
verificationMethod: test
---
Hobsmith shall treat a result as passed only when checks that the authoring agent could neither
change nor bypass have passed on exactly the content being judged.

## Rationale

Agents are known to weaken or special-case the tests that judge them. A pass must mean something.

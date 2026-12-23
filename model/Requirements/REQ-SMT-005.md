---
type: Requirement
id: REQ-SMT-005
name: "Every attempt shall be recorded, and the project shall not depend on Hobsmith's own state"
status: approved
reqClass: stakeholder
reqDomain: system
verificationMethod: test
---
Hobsmith shall record every attempt an agent makes, and shall keep everything needed to continue
the project in the model, so that losing Hobsmith's own records loses history and nothing else.

## Rationale

Runs must be explainable afterwards, and comparable across agents and models. The project must
outlive the tool's local database.

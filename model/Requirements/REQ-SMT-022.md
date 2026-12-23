---
type: Requirement
id: REQ-SMT-022
name: "Hobsmith shall record every attempt in its journal"
status: review
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-005
breakdownAdr: ADR-SMT-002
verificationMethod: test
---
For every attempt Hobsmith shall record: the work item, pipeline step and attempt number; the
AI ecosystem, the agent and its version; the model; the prompt version; the containment level; the base commits and resulting commits; each
check verdict; the result; tokens used and cost where known; and where the raw logs are kept.

## Rationale

Every attempt is recorded, so runs can be explained and agents and models compared (ADR-SMT-002).

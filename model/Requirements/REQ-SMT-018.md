---
type: Requirement
id: REQ-SMT-018
name: "The author of an artefact shall not produce its verification"
status: review
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-003
breakdownAdr: ADR-SMT-006
verificationMethod: test
---
Hobsmith shall refuse to run a pipeline in which a step that verifies an artefact uses the same
agent profile as the step that authored it, and shall run a verifying step in a session separate
from the authoring one.

Hobsmith shall record the agent profile of the author and of each verifier, and shall apply the
project's policy on whether they must use different model families.

## Rationale

The model that writes the code never writes its acceptance tests. Generalised to every artefact
(ADR-SMT-006).

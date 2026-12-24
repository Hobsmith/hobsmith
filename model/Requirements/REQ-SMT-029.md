---
type: Requirement
id: REQ-SMT-029
name: "Hobsmith shall build each agent's brief from the model and the task kind, from a versioned template"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-001
breakdownAdr: ADR-SMT-013
verificationMethod: test
---

For each agent step Hobsmith shall assemble the brief itself, within the limits of REQ-SMT-034, from: the step's instruction template,
the work item's briefing from the model, the paths the agent may and may not edit, the checks that
will judge the result, the failure digest on a retry, and how to report the outcome.

Hobsmith shall give the same brief to whichever agent runs the step, and shall record with the
attempt a prompt version that identifies the template and its content.

## Rationale

A deterministic brief keeps an LLM out of the control path and makes runs comparable across agents
and template versions (ADR-SMT-013).

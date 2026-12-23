---
type: Requirement
id: REQ-SMT-030
name: "Hobsmith shall learn an agent's outcome from a result file and supervise the run from outside"
status: review
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-001
breakdownAdr: ADR-SMT-013
verificationMethod: test
---

Hobsmith shall read an agent's outcome from a result file at a path named in the brief, stating
finished or blocked with a reason, and optionally questions for a person and notes for the next
attempt.

1. {#claim-only} Hobsmith shall judge the workspace whatever the result file says, and shall treat a missing or malformed result file as finished without notes when the agent exited normally.
2. {#abnormal} When the result file is missing or malformed and the agent exited abnormally or was stopped by Hobsmith, Hobsmith shall record the attempt as an agent error or a limit reached, and shall not judge the workspace.
3. {#no-result} For a checking or planning step, Hobsmith shall treat a missing or malformed result as a failed step.
4. {#questions} Hobsmith shall record questions from the result file on the work item in the model.
5. {#events} Hobsmith shall store the agent's event stream as it arrives, and shall stop an agent that produces no event for a configured time.
6. {#activity} Hobsmith shall count an agent's reported tool activity as events when judging whether it is silent.

## Rationale

A file is something every coding agent can write; wording of replies is not dependable (ADR-
SMT-013).

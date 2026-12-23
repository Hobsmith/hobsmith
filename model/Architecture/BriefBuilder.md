---
type: PartDef
name: BriefBuilder
domain: software
satisfies:
  - REQ-SMT-029
  - REQ-SMT-034
---

Assembles the brief for an agent step (ADR-SMT-013) from the task kind's instruction template,
the work item's briefing from the model, the editable and protected paths, the checks, the failure
digest and the result file's path and format. Computes the prompt version.

It keeps a brief short and pointing (ADR-SMT-016): identifiers, paths and lookup commands in
place of pasted content; a fixed order with changing content last; deterministic output; and a
size within the profile's context budget, or the step is returned to planning.

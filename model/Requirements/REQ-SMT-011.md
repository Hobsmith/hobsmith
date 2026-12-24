---
type: Requirement
id: REQ-SMT-011
name: "Hobsmith shall hand an item to a person when it ends without a pass"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-002
breakdownAdr: ADR-SMT-011
amendments:
  - date: 2026-12-24
    by: claude
    reason: "A question or a reason and an alarm in place of an escalation packet; the work is kept; approved by the owner on 24 December 2026"
    kind: scope-change
    ref: ADR-SMT-028
verificationMethod: test
---
When the work on an item ends without a pass, or its agent declares it blocked, and the workflow
provides no other way on, Hobsmith shall stop and hand the item to a person.

1. {#model-valid} The model shall stay valid, and the item shall not be marked done.
2. {#say-why} Hobsmith shall say why it stopped. Where it needs a decision, it shall record a question on the item in the model.
3. {#work-kept} The latest result shall be kept, so that the work can go on from it.
4. {#traceable} For each attempt a person shall be able to see its result, the checks and verdicts, what the agent said, and the usage, as far as the agent reports it.
5. {#tell} Hobsmith shall send an alarm if one is set up, and exit with a status of its own.

## Rationale

After a set number of failed attempts the task goes to a person (ADR-SMT-011). An explicit way to
say a task is impossible reduces cheating.

No packet of documents: all that would be in it can be looked up, and a copy would only grow old (the owner, 24 December 2026).

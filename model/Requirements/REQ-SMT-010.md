---
type: Requirement
id: REQ-SMT-010
name: "Hobsmith shall let an author go on after a failure, told what failed, within limits"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-001
breakdownAdr: ADR-SMT-011
amendments:
  - date: 2026-12-24
    by: claude
    reason: "Limits per step and a budget per item in place of early stops; unfinished work is continued; approved by the owner on 24 December 2026"
    kind: scope-change
    ref: ADR-SMT-034
  - date: 2026-12-30
    by: claude
    reason: "An item whose reviews find less each time goes on by itself, up to twice its budget; comparisons with sources use nothing of it; agreed by the owner on 30 December 2026"
    kind: scope-change
    ref: ADR-SMT-054
verificationMethod: test
---
When a result fails its checks or is sent back by a judge, Hobsmith shall let the author go on from
its own files, and tell it which checks failed, with their output, and what the judge found.

1. {#limits} The workflow shall be able to limit how often each step is visited and say where the work goes then. Each item shall have a budget of attempts and time.
2. {#budget} When the budget is used up, Hobsmith shall start no new run of the item and ask the owner. While the latest review found fewer blocking findings than the one before, the item shall go on without a question, up to twice its budget.
3. {#no-change} An author that changes nothing shall not simply be started again; the workflow shall say what follows.
4. {#unfinished} Work cut off by the time limit shall be kept and continued, a limited number of times in a row.
5. {#failed-once} A failed check shall be run a second time before it counts as failed.

## Rationale

Retries help up to a point; repeating an attempt that cannot succeed wastes time and money (ADR-
SMT-011).

Stopping at the same failure twice was left out: an author often comes closer while the same check still fails, and the limits end a loop all the same (the owner, 24 December 2026).

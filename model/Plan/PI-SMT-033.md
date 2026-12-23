---
type: PlanningItem
id: PI-SMT-033
name: "Slice 1: run loop for one work item"
status: blocked
itemType: task
parent: PI-SMT-026
blockedBy:
  - PI-SMT-029
  - PI-SMT-030
  - PI-SMT-031
---

`sysmith run <PI-id>` for one work item: claim, workspace, attempt, judge, and then pass, retry
or stop. Retries carry a failure digest and stop early on an empty diff, a repeated diff or a
repeated failure. A blocked result or exhausted attempts produce an escalation packet and leave
the model consistent (ADR-SMT-011). A step that needs the owner is recorded and the claim
released. Each action is computed from the model, the configuration and recorded verdicts, so a
killed run resumes correctly (ADR-SMT-012).

## Messaging (ADR-SMT-021, accepted 19 December 2026)

Built into the run loop: id blocks reserved per item in the journal (ten per prefix) and checked in
the scope check; a board of the other runs in flight in each brief; questions addressed to a role
answered by a fresh, read-only step of the role's profile, the asker restarted with the answers
without being charged an attempt; at most three questions per attempt and two rounds per run;
a role that says the question needs the owner sends it to the owner. Tried on the demo product:
OpenCode on Qwen asked the architect (Claude Haiku) twice; both times the model did not decide
the point, the architect said so, and the question went to the owner.

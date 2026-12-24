---
type: PlanningItem
id: PI-SMT-110
name: "See the brief before it runs, and why it is so"
status: done
itemType: task
parent: PI-SMT-036
priority: high
acceptance:
  - id: A1
    text: "`hobsmith brief <item> [<step>]` prints the brief that the step would get now, without running anything or changing the model, the journal or a workspace"
  - id: A2
    text: "For each skill it says why it is there or why it was left out; the variant, the sections and the size are named; `--json` gives the same"
evidence:
  - ref: TC-SMT-155
    criterion: [A1, A2]
---

The first of ADR-SMT-052.

## Done

24 December 2026: `hobsmith brief`, with `the_brief_can_be_seen_before_it_runs_and_is_the_one_the_agent_gets` in `tests/drive.rs`: the brief that is shown is, line for line, the one that the agent then
gets, but for the ids set aside at the start. The brief of a planning step cannot be shown yet.

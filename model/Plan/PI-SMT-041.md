---
type: PlanningItem
id: PI-SMT-041
name: "Mutation gate: tests must fail on planted faults"
status: todo
itemType: task
parent: PI-SMT-036
---

A product declares mutations in `components.toml`, such as adding `#include <stdio.h>` to a module source or removing a `STOP_SEC` line, each with the test that must catch it. Sysmith applies each to the agent's result and requires that test to fail. Deterministic; catches tests that pass for the wrong reason.

**Evidence.** The owner planted violations by hand to trust PI-EX-009's include check, and found that its `WILL_FAIL` tests would also pass if the script crashed.

Needs an ADR (amends ADR-SMT-010).

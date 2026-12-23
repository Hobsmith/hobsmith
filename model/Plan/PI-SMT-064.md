---
type: PlanningItem
id: PI-SMT-064
name: "Workflow graphs: Sysmith walks each kind's graph of command, agent, group, action and person nodes"
status: done
itemType: task
parent: PI-SMT-036
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # 6fcf251 before the history was made public
---

Build ADR-SMT-028 once it is accepted, in steps that each leave Sysmith working:

1. The graph in `kinds.toml` (`[kind.X.workflow]`, nodes, `on`, `limit`) and its checks in
   `sysmith check`: unknown names, unreachable nodes, cycles without a limit, no way to an end.
2. Today's fixed order read as the default graph, and the walker that runs it, with the journal
   recording each visit. Every existing test still passes.
3. Command nodes with JSON verdicts, groups (`all`, `any`), the built-in actions, the `person` node
   and `.sysmith/event.json`.
4. Agent nodes with `changes = false`, verdict files with product-defined names, `defer` and `failed`.
5. `sysmith init` writes the default graphs, including the `failing` path of ADR-SMT-026;
   `sysmith status` shows where each item is in its graph.
6. Remove the old settings after `sysmith check` has said how to rewrite them for a while.
7. Once ADR-SMT-029 is accepted: the walk's facts, selectors, node variants with rotation, content on
   edges, conditional sections, skills with `when`, node outputs, the journal's record of the content
   used, `sysmith status --content`, and their checks.

Done on 20 December 2026: steps 1 to 6 for driven kinds. Step 7 done the same day, except skills chosen by the graph, which wait
for ADR-SMT-024. The planned kinds' graph (planner, plan review, arbiter and the writing of the plan
as nodes) was done the same day. Skills (ADR-SMT-024) were built the same day: `src/skills.rs`, the
`{{skills}}` placeholder, `{{#when}}` sections and `when` in skills, a node variant's `skills`, lessons judged by the review
and appended at the merge, the three skills of `sysmith init`, and the checks of `sysmith check`. Nothing is left.

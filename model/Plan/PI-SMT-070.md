---
type: PlanningItem
id: PI-SMT-070
name: "Resume cut-short runs, an inbox for decisions, and a drive that stays (ADR-SMT-034)"
status: done
itemType: task
parent: PI-SMT-036
evidence:
  - commit: 7843c0d4fc7dcfdc84e811c015e212af661f2b69
---

Build ADR-SMT-034: the saved walk, `answer`, `accept`, `send-back`, `pause`, `resume` and `stop`, `drive --stay`,
the verdicts `unfinished` and `conflict`, the release of the claim before a merge, the signal rule for agents, and
`needs` and past sizes in planning. `run_item` is split into one method for each sort of node (`src/run.rs`), and
`tests/drive.rs` tests whole drives with a scripted agent.

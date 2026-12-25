---
type: PlanningItem
id: PI-SMT-118
name: "What a newcomer's first hour showed"
status: done
itemType: task
parent: PI-SMT-036
priority: medium
achieves:
  - REQ-SMT-048
  - REQ-SMT-011
acceptance:
  - id: A1
    text: "`hobsmith check` warns of agents that nothing confines, as the manual says"
  - id: A2
    text: "`hobsmith check` says that another product has the same name, before the first drive refuses it"
  - id: A3
    text: "What the review of a follow-up leaves open is said, and `hobsmith history` shows it"
  - id: A4
    text: "A test given by its name counts as evidence when its file is there"
  - id: A5
    text: "The manual says who approves plans and accepts ADRs when nothing is reserved"
evidence:
  - path: repo:src/acceptance.rs
    criterion: A4
  - path: repo:defaults/guide/setup.md
    criterion: A5
  - ref: TC-SMT-160
    criterion: [A1, A2]
  - ref: TC-SMT-161
    criterion: A3
---

The commands of the README were followed in new projects with the released 0.5.0, once with Claude Code and once with OpenCode
and a local model (25 December 2026).

## Done

Both got from `hobsmith init` to merged results with no setting changed: two items in 3 minutes with Claude Code, two in 30 minutes
with the local model. `hobsmith check` was silent about agents without a sandbox, and about a second project named `Demo`, which
the drive then refused. The findings that a passed review of a follow-up left were counted and shown nowhere.

A small Python project was then set up by OpenCode with `hobsmith guide setup`, in 5 minutes and rightly, and its first item on the
code was merged 2 minutes later. Its author was sent back once for naming a test instead of its file, and it told the person that
ADRs stay theirs, where `reserved = []` gives them to the workflow.

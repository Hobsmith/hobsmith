---
type: PlanningItem
id: PI-SMT-109
name: "Nothing that an agent leaves in its repository is run"
status: done
itemType: task
parent: PI-SMT-036
priority: high
acceptance:
  - id: A1
    text: "Hooks, filters and other commands that an agent puts into the repository of its workspace are not run by Hobsmith's git"
evidence:
  - commit: 08ab36c73ec1
    criterion: A1
  - path: repo:src/workspace.rs
    criterion: A1
---

Found on 24 December 2026, when the older requirements were read against the code before the owner reviewed them: REQ-SMT-014 asked for it, and a trial showed that a hook and a filter ran, outside the agent's sandbox. Now the settings of the repository are put back before each use, and hooks and the like are taken out.

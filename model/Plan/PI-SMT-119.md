---
type: PlanningItem
id: PI-SMT-119
name: "Less to read: the help, and what needs the owner"
status: done
itemType: task
parent: PI-SMT-036
priority: medium
achieves:
  - REQ-SMT-048
  - REQ-SMT-011
acceptance:
  - id: A1
    text: "`hobsmith --help` shows the commands of every day first, each command in one short line"
  - id: A2
    text: "Open questions on finished items are not shown as something that needs the owner, and can still be read and answered"
evidence:
  - ref: TC-SMT-162
    criterion: [A1, A2]
---

The help listed 37 commands one after the other, some with three sentences. The status of the press office named 14 questions on
finished items beside what really waits, and the page counted them in its title.

## Done

25 December 2026. The rest of each text is in `hobsmith help <command>`. The page folds the old questions, and `hobsmith status`
counts them.

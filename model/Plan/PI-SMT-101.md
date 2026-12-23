---
type: PlanningItem
id: PI-SMT-101
name: "A stranger gets from the README to a merged result"
status: todo
itemType: task
parent: PI-SMT-036
acceptance:
  - id: A1
    text: "In a clean Ubuntu, the README alone leads to a merged result"
  - id: A2
    text: "What is missing is said by `hobsmith check`, before the first run"
  - id: A3
    text: "Two products of the same name do not share their state unseen"
---

Walked through on 23 December 2026 in a container of Ubuntu 24.04, as a user who had nothing. What stood in the way, and is mended: no word of a C compiler; no example of a work item, and the first one that comes to mind is not valid without `achieves`; `check` said
"configuration ok" though the agent was not installed, and the run then failed without naming the program; a repository without a commit gave git's own error; six warnings on one model hid the two errors; the message on the sandbox named no way out.

The agent and the model of the walk were a script. Open: the same with a real model; and A3, since the state is kept by the product's name (`~/.local/state/hobsmith/demo`), so that a second "Demo" goes on with the attempts of the first.

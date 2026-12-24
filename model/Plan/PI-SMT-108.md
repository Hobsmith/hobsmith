---
type: PlanningItem
id: PI-SMT-108
name: "A note reaches an agent while it works"
status: todo
itemType: task
parent: PI-SMT-036
acceptance:
  - id: A1
    text: "An author in Claude Code has a note with its next step, in the same session, and its attempt is not done again for it"
  - id: A2
    text: "A note that comes at the very end is not lost: the session ends only when each was taken up, or the author goes on with it afterwards"
  - id: A3
    text: "The same for OpenCode and Pi, or the reason why not"
---

The owner on 24 December 2026: "Is it possible to send async messages to agents that support it?" Tried that day with Claude Code 2.1.354: with `--input-format stream-json` it reads messages while it works, says each again when it takes it up, and gives one that comes too late a turn of its own. An item with the real Claude, from the note in the middle of its work to its review, went as meant.
A3 is open: OpenCode has a server, and Pi a mode `rpc`; neither was tried.

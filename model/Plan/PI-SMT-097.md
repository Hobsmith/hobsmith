---
type: PlanningItem
id: PI-SMT-097
name: "Messages of any channel become work"
status: done
itemType: task
parent: PI-SMT-036
acceptance:
  - id: A1
    text: "One task takes the messages of two different channels and answers each where it came from"
  - id: A2
    text: "Two messages that come together make two items, and one message never makes two"
  - id: A3
    text: "What a stranger asks for is written only after a person allowed it, and a trusted sender counts only on a channel that proves who writes"
  - id: A4
    text: "A message can become a goal, which is planned"
  - id: A5
    text: "Who asked can be told when the work is done"
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # 3ad03de before the history was made public
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # 511e86b before the history was made public
  - path: repo:tests/drive.rs
    criterion: A1
  - path: repo:tests/drive.rs
    criterion: A2
  - path: repo:tests/drive.rs
    criterion: A3
  - path: repo:tests/drive.rs
    criterion: A4
  - path: repo:tests/drive.rs
    criterion: A5
questions:
  - id: Q1
    text: "Replies to senders that this machine trusts, on a channel that proves who writes, are sent without a person's approval, unless the project's `ask` names `reply`. Is that all right?"
    status: answered
    answerBy: human
    answer: "approved for the previous question"
    answeredAt: 2026-12-23T05:20:00Z
---

Asked for by the owner on 23 December 2026. See ADR-SMT-051.

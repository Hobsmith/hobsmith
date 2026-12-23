---
type: PlanningItem
id: PI-SMT-094
name: "Plugins: events that start tasks, and actions that a person allows"
status: done
itemType: task
parent: PI-SMT-036
acceptance:
  - id: A1
    text: "An event of a plugin starts its task once, also after Sysmith was killed"
  - id: A2
    text: "Nothing is done outside before a person has seen the whole input and allowed it, unless plugin and project let it pass"
  - id: A3
    text: "An action that was cut short asks again instead of being repeated"
  - id: A4
    text: "A program gets the secrets it asked for and nothing else of Sysmith's environment"
  - id: A5
    text: "The manual says how to write one, and an example works without an account"
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # 0ccfa02 before the history was made public
  - path: repo:tests/drive.rs
    criterion: [A1, A2, A3, A4]
  - path: repo:defaults/guide/plugins.md
    criterion: [A5]
  - path: repo:examples/plugins/folder-mail/mail.py
    criterion: [A5]
questions:
  - id: Q1
    text: "Shall this be written up as a decision, and a first version built: events, actions with approval, and a mailbox of folders as the example?"
    status: answered
    answerBy: human
    answer: "Yes!"
    answeredAt: 2026-12-22T17:20:00Z
---

Asked for by the owner on 22 December 2026: "an extension mechanism that will allow people to write plug that can extend sysmith". Built as
ADR-SMT-048.

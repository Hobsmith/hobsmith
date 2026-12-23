---
type: PlanningItem
id: PI-SMT-095
name: "Plugins are pinned, confined and may be signed"
status: done
itemType: task
parent: PI-SMT-036
acceptance:
  - id: A1
    text: "A plugin whose files changed does not run before a person agrees again"
  - id: A2
    text: "Its programs cannot read the owner's files or the product, change themselves, or reach a network they did not name"
  - id: A3
    text: "A signature that does not fit stops it, and a machine can be told to run signed plugins only"
  - id: A4
    text: "The manual says what is enforced and what is not"
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # 90441ed before the history was made public
  - path: repo:tests/drive.rs
    criterion: [A1, A2, A3]
  - path: repo:src/confine.rs
    criterion: A2
  - path: repo:src/trust.rs
    criterion: A3
  - path: repo:defaults/guide/plugins.md
    criterion: A4
questions:
  - id: Q1
    text: "Shall plugins get signatures and security mechanisms?"
    status: answered
    answerBy: human
    answer: "Accepted. Can we have sone signatures and security mechanisms for the plugin?"
    answeredAt: 2026-12-22T17:36:00Z
---

Asked for by the owner on 22 December 2026, with the acceptance of ADR-SMT-048. Built as ADR-SMT-049.

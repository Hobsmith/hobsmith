---
type: PlanningItem
id: PI-SMT-103
name: "A task that comes back"
status: done
itemType: task
parent: PI-SMT-036
priority: high
acceptance:
  - id: A1
    text: "An item with `recurs:` that is merged gets a completion with its commit as evidence, and stays open; it is not set to done"
  - id: A2
    text: "The next time that it is due it starts afresh, from the branch as it is then, with attempts of its own"
  - id: A3
    text: "A drive that stays awake notices that an item has become due"
evidence:
  - commit: dbef325438c4
    criterion: [A1, A2, A3]
  - path: repo:tests/drive.rs
    criterion: [A1, A2]
---

Syscribe 0.67.0 knows recurring items (`recurs: monthly`), and its `next` offers one when it is due. Hobsmith asks `next`, so it already starts them at the right time and lets the others wait. Tried on 23 December 2026 with Syscribe's main at 1045f1ea: after the merge Hobsmith sets the item to
`done`, and that ends the recurrence for good, without a word. Until this is mended, a schedule of `hobsmith/kinds.toml` is the way to do something again and again.

Mended the same day. A time with nothing to change is done too, with the author's words as its note and without a review. A3 is by construction: the drive looks again when the day changes. No test has waited for a midnight.

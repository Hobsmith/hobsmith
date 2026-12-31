---
type: PlanningItem
id: PI-SMT-132
name: "A work item that a result writes by hand names its kind and its order"
status: done
itemType: task
parent: PI-SMT-036
priority: medium
acceptance:
  - id: A1
    text: "A result that adds a planning item without a kind of the project's kinds is refused and goes back to its author, as a scope breach does; an item that stood at the base is left alone"
  - id: A2
    text: "The text for model work lists the kinds and asks for the item's kind, writes and blockedBy"
evidence:
  - path: repo:src/drive.rs
    criterion: A1
  - path: repo:defaults/templates/model-work.md
    criterion: A2
---

Items that `hobsmith plan` writes get their `Hobsmith::WorkItem` metadata from Hobsmith. Model work may write
planning items as files too, and nothing asked it for the metadata. In the first product two decision items
wrote eleven follow-up items that way: none named a kind, so each waited on the owner, and their order stood only
in their text, so the driver would have started a generator before the definitions it reads.

## Done

31 December 2026. `work_item_breaches` refuses a new planning item whose `Hobsmith::WorkItem` names no kind, or
one that `hobsmith/kinds.toml` does not define, and the author is told what to give it. The model-work text lists
the kinds (`{{kinds}}`, now filled for authors too) and asks for `writes` and `blockedBy`. A project keeps its own
copy of the texts; it gains the paragraph when it takes it over, after a driver with this change runs.

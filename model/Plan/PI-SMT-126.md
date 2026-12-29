---
type: PlanningItem
id: PI-SMT-126
name: "The proof of a script for a known mistake leaves out a result that was merged with the mistake"
status: done
itemType: task
parent: PI-SMT-036
priority: medium
acceptance:
  - id: A1
    text: "When the merged result of a case has the same files as the version with the mistake, the script is not asked to pass on it"
evidence:
  - path: repo:src/mistakes.rs
    criterion: A1
---

A finding that did not block may be merged as it stands. The proof then asked the script to fail on the version with the mistake and to pass
on the merged result, which held the same files, so no script could be proved. This stopped an item in the first product.

## Done

29 December 2026. The proof compares the files of both versions, and says that such a merged result proves nothing. The script still has
to fail on every case and to pass on the product as it is.

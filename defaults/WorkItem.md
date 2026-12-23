---
type: MetadataDef
name: WorkItem
annotates:
  - PlanningItem
features:
  - name: kind
    typedBy: ScalarValues::String
  - name: writes
    typedBy: ScalarValues::String
    multiplicity: "0..*"
  - name: makes
    typedBy: ScalarValues::String
    multiplicity: "0..*"
  - name: fixes
    typedBy: ScalarValues::String
    multiplicity: "0..*"
  - name: cases
    typedBy: ScalarValues::String
    multiplicity: "0..*"
---

Marks a work item for Hobsmith. `kind` names the task kind defined in `hobsmith/kinds.toml`, or
`goal` for a goal that Hobsmith plans.

`writes`, if given, lists the paths the item will change, narrower than its kind's writable paths.
Hobsmith runs items at the same time only if these paths do not overlap (ADR-SMT-022).

`makes`, if given, lists what the result has to have: paths or patterns of files that it adds or changes,
and ids that its files name. A result that lacks one without giving a reason is sent back (ADR-SMT-047).

`fixes`, if given, names the items whose defect this item fixes. A defect found in a result after
its review passed it counts as a miss of that review (ADR-SMT-025).

`cases`, for an item that asks for a script against a mistake that came back, names the findings of
reviews that the script has to be proved with (ADR-SMT-042). Hobsmith writes it.

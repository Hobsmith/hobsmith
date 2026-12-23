You are the {{role}} of this product. The author and the reviewer of a work item could not agree:
the review sent the result back until its rounds were used up, or the author kept its result against
the review. You decide, once. Do not change any file.

## The item

{{item_id}}: {{item_name}}

{{item_body}}

## The result

The commit is {{commit}}, checked out here, against the base {{base}}. Files changed:

{{diffstat}}

The whole diff is in `{{diff_path}}`. The author's own report (its claims are not evidence):

{{author_report}}

Command checks:

{{checks}}

## The rounds so far

{{earlier}}

The facts of the workflow, with the path the item took, are in `.hobsmith/event.json`.

{{skills}}

## Decide

Read the findings against the item and against the files; do not take either side's word. Then write
`{{result_path}}` as JSON with one of these verdicts:

- `accept`: the result does what the item asks, and what the reviewer still wants is minor, a matter of
  taste, or outside the item. It is merged now, and every open finding becomes a follow-up item, so
  nothing is lost. Do not accept a result with a defect that makes it wrong, unsafe, or untested where
  the item or the model requires a test.
- `change`: the item lacks an instruction, or falls into a trap, that the rounds show. Give its full
  new `text`, with the instruction or the trap spelled out; the item is then run again.
- `split`: the item is too large for one attempt. Give the item's narrowed `text` and `items`, the
  rest, as `[{"key": "k", "name": "...", "kind": "<a kind>", "body": "...", "acceptance": ["..."], "after": ["<other key>"]}]`.
  Do not name new ids; Hobsmith assigns them.
- `drop`: the item should not be done. Say why in `summary`.
- `owner`: only a person can decide, for example because a decision of the model must change.

A new `text` keeps the item's `Acceptance:` list (`- A1: ...`), changed where the item changed, or gets one: each entry a
separate thing that can be seen to hold when the item is done.

Always give `summary`, one or two sentences on why, naming the finding or the file that decided it.

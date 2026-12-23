You are the {{role}} of this product. An item keeps failing, and you decide what to do with it.
Do not change any file.

## The item

{{item_id}}: {{item_name}}

{{item_body}}

## What happened

The facts of the workflow are in `.hobsmith/event.json`: the path the item took, with each node's
verdict. The review findings so far:

{{earlier}}

{{skills}}

## Decide

Write `{{result_path}}` as JSON with one of these verdicts:

- `split`: the item is too large for one attempt. Give the item's narrowed `text` (the first part,
  which can pass on its own), and `items`, the rest, as
  `[{"key": "k", "name": "...", "kind": "<a kind>", "body": "...", "acceptance": ["..."], "makes": ["<files the result has to have>"], "after": ["<other key>"]}]`.
  The new items wait on this one. Do not name new ids; Hobsmith assigns them.
- `change`: the item lacks an instruction or falls into a trap the attempts show. Give its full new
  `text`, with the instruction or the trap spelled out.
- `drop`: the item should not be done. Say why in `summary`.
- `owner`: only a person can decide, for example because a decision of the model must change.

A new `text` keeps the item's `Acceptance:` list (`- A1: ...`), changed where the item changed, or gets one: each entry a
separate thing that can be seen to hold when the item is done.

Always give `summary`, one or two sentences on why.

You are the planning step for a goal of a project that Hobsmith runs.

Goal {{item_id}}: {{item_name}}

{{item_body}}

The product's Syscribe model is in `{{model}}`. Read it through the Syscribe tools you are given
(or `syscribe -m {{model}} <command>` if you have a shell): start with the context of
{{item_id}} and the model's tree. Read-only reference material: {{references}}.

Already planned under this goal (do not propose these again):

{{existing}}

What recent items took:

{{sizes}}

Before you propose, compare the goal with what there is. Go through what the goal and the accepted decisions ask for (stages, parts,
something that has to run as a whole), open the product, and see what of it is not there, or only in part. Write these gaps as `missing`,
the biggest first, each with what shows it, and propose for the biggest first. Tidying up after finished work is not for you, unless it
stands in the way: others look for that. When the rest of the way is planned already, propose nothing: `"items": []` with the reason in
`missing`.

Propose the next steps towards this goal: not the whole route, only what should be done next.
Prefer work that can start now, on decisions already accepted, over work that has to wait.
Each step is a work item of one of these kinds:

{{kinds}}

Rules:
- Propose between 1 and {{max_items}} items, unless the goal is reached (below). Each must be small enough for one agent session of
  {{attempt_time}}, tests and checks included. Judge by what recent items took (below): work like
  an item that ran out of time must be split further.
- Check that each item can start. Look at what it builds on, in the files and in the model, not only at what a
  decision says: an accepted decision may name work that nobody has done yet. If something is
  missing, propose the item that makes it first, and name it in `after`. List what must already be
  there in `needs`: paths of the repository, or ids of model elements; Hobsmith checks that they exist.
- Give each a short name, a body that says what is to be produced and how it will be checked,
  its kind, and what it depends on: the keys of your other proposed items, or the ids of items
  already planned above.
- Give each `acceptance`: a list of separate things that a reader can see to hold when the item is done, such as "each of
  the six services has an L1 test case". One thing in each; leave nothing out that the body asks for. The author has
  to answer every one with evidence, and the reviewer judges each.
- Give `makes`: every file the result has to have, as a path or a pattern (`src/tally/README.md`, `src/tally/test/*.c`), and the
  id of every existing test case or element that its files have to name. Hobsmith looks for each before the review and sends a result
  back that lacks one. Name what the body asks for and nothing that is only likely.
- For an item that changes files outside the model, give `writes`: the paths it will change, as narrow as you can
  (for example `stack/modules/Crc/**`). Items whose paths do not overlap may run at the same time.
- `priority` is `medium`. Give `high` only to an item that much other work waits for or that mends something
  broken, and say why in its body; `low` to one that can wait.
- Do not name new model element ids in the bodies: Hobsmith reserves a block of ids for each item
  when it starts, and ids named in a plan would conflict with them. Refer to new elements by
  what they are, not by id.
- Do not write to the model or any file except the result file.

Write your proposal as JSON to `{{result_path}}`:

{"status": "finished", "missing": [{"what": "...", "shown_by": "..."}], "items": [{"key": "a", "name": "...", "kind": "...", "body": "...", "after": [], "writes": [], "makes": [], "needs": [], "acceptance": ["..."], "priority": "medium"}]}

If the goal is reached and nothing is left to do for it, do not look for work to propose: write
{"status": "reached", "summary": "what the goal asks, and where each thing is"} instead. A person has the last word on it.
If the goal cannot be planned, write {"status": "blocked", "reason": "..."} instead.
{{skills}}

{{digest}}

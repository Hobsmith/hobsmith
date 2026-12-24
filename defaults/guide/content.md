# Content: what an agent is told

An agent knows only its **brief**. Hobsmith renders it from a Markdown **template**, a few
**skills**, and what the walk has produced so far. All of the rules below are matches and
substitutions: no expressions, no code.

## Placeholders

`{{name}}` in a template is replaced by Hobsmith. A placeholder Hobsmith has no value for is an error,
never left in the text. Placeholders (not every one exists in every step):

| Placeholder | Filled with |
|---|---|
| `facts.<name>` | what `[facts]` in `project.toml` says (see Parts and facts) |
| `item_id`, `item_name`, `item_body` | the work item's id, name and text, from the model |
| `role` | the node's role |
| `model` | the model folder, relative to the workspace |
| `references` | the named references, with their paths on this machine |
| `writable`, `protected` | the paths the kind lets the agent change, and those it may never change |
| `checks` | the checks that judge the step, and the command of each the agent may run |
| `ids` | the new model ids the agent may use (and no others) |
| `board` | the other items running now, whose files the agent must not edit |
| `roles` | the roles the agent may ask a question |
| `digest` | empty on a first attempt; on a retry, why the last attempt failed (always last but one) |
| `result_path` | where the agent writes its result file |
| `skills` | the skills Hobsmith chose for the step; empty if none |
| `attempt_time` | how long one session may take |
| `verdicts` | a judge's step: the verdicts it may give |
| `gaps` | a scout's step: what the named gap queries find |
| `sizes` | a planning step: what recent items took (sessions, how many ran out of time, minutes) |
| `kinds`, `max_items`, `existing` | a planning step: each kind and its description, the most items one round may propose, the items already in the plan |
| `question` | a role's brief: the question asked |
| `base`, `commit`, `diffstat`, `diff_path` | a judge's brief: the base and the result's commit, the changed files, and the path of the whole diff |
| `author_report` | a judge's brief: the author's own summary and notes (its claims are not evidence) |
| `review_checks` | a judge's brief: the output of the node's `evidence` commands |
| `earlier` | a judge's brief: the earlier reviews of this item, so it can check the blocking findings are fixed |
| `lessons` | a judge's brief: the lessons the author proposed for skills, numbered |
| `out.<name>` | the latest output `<name>` of an earlier node (empty if none yet) |

The same inputs give the same bytes, and the brief's hash is recorded with each attempt.

## Parts and facts

What several templates need is written once. `{{> ending}}` puts `hobsmith/parts/ending.md` there, in a template, a fragment or a skill. A part may
hold placeholders and conditional sections, and no other part. `hobsmith init` brings two: `beside` (what else runs, the ids, whom to ask)
and `ending` (the time, the result file, lessons).

What the project says of itself stands in `project.toml`, and `{{facts.test}}` puts it in, **in skills as well**:

```toml
[facts]
language = "Rust"
test = "cargo test"
```

So a skill can say "run `{{facts.test}}`" and go to the next project as it is. No other placeholder is filled in in a skill. A part that is not
there and an unknown name are errors of `hobsmith check`. These facts are words for a text; the *walk's facts*, which conditions match on, are something else (see
below).

## See a brief before it runs

`hobsmith brief <item>` prints the brief of the item's next agent; `hobsmith brief <item> <step>` that of another step, as if the walk
came to it now. Above it stand the reasons: the variant, each conditional section, each skill with why it is there, was only named, or
was left out, and the size. Nothing runs and nothing is changed. What is known only at run time (new ids, the output of review
checks, a result that is not there yet) stands in it as a remark. `--json` gives the same for a program. Use it after each change of
a template or a skill. The brief of a planning step cannot be shown.

## The result files an agent writes

An author finishes by writing `{{result_path}}` (`.hobsmith/result.json`):

```json
{"status": "finished", "summary": "...", "questions": [], "notes": "...", "lessons": []}
```

or `{"status": "blocked", "reason": "..."}`. An item that says what it `makes` is sent back when a part is
missing, unless `"left_out": [{"what": "...", "why": "..."}]` gives a reason. A question is `{"text": "...", "to": "<role>"}`; a question
without `to` is for the owner. A model-work result may also list `"delete": [paths]`. Lessons are
`{"skill": "<name>", "text": "one sentence"}`.

A judge writes `.hobsmith/review.json`:

```json
{"verdict": "pass", "summary": "...",
 "findings": [{"severity": "blocking", "where": "path:line", "what": "...", "because": "...", "check": "..."}],
 "lessons": [{"n": 1, "verdict": "keep", "reason": "..."}]}
```

Each item of a planner's proposal has `acceptance`, a list of things that can be seen to hold when it is done; a plan
with an item that has none is refused. They stand in the item's `acceptance` field, and you can give an item of
your own some with `syscribe set <item> acceptance.add text="..."`. Agents read them at the end of the item's text, under
`Acceptance:` as `- A1: ...`. An author answers each in its result file:

```json
{"status": "finished", "summary": "...", "acceptance": [{"id": "A1", "met": true, "evidence": ["TC-TL-004", "src/a.c"], "note": ""}]}
```

Evidence is a file or the id of a model element, and has to exist. A result that has no result file or leaves a
criterion out is sent back (verdict `incomplete`), in the same session where the adapter keeps sessions, at most twice in a
row and without counting as a visit. The reviewer judges each answer. When the item is done, the evidence is written on it with the criterion it proves, and a
criterion that is not met with the reason. When the workflow gives an item a new text, a criterion that is no longer in it
stays on the item as withdrawn: Syscribe lets no agent remove or reword one.

In a planner's proposal, each item's `needs` lists what must already exist (paths of the repository, ids of model
elements); Hobsmith refuses a plan that needs something that is not there.

A planner writes its proposal to `{{result_path}}` as JSON (its template says the shape). Whatever the
templates ask for, the file must parse as JSON and nothing else may be in it.

## The walk's facts and selectors

For each node Hobsmith writes `.hobsmith/event.json` with the **facts** of the walk (commands get its
path in `HOBSMITH_EVENT`). Every rule that chooses content matches on facts:

| Fact | Meaning |
|---|---|
| `item`, `kind` | the work item and its kind |
| `node`, `visit` | this node, and how many times it has run for this item (1 the first time) |
| `came_from`, `verdict` | the node the walk came from, and the verdict that led here |
| `path` | the nodes walked so far; matches when it contains the node named |
| `attempts` | attempts used |
| `profile`, `model` | this node's profile and its model |
| `paths`, `labels` | the item's write scope, and its labels in the model |

A **selector** is a table of facts, all of which must match:

```text
{ came_from = "review", verdict = "revise" }
```

A value may be a list (any of them), a glob for text (`"qwen*"`, `"stack/**"`), or a comparison for
numbers (`">=3"`).

## Variants of an agent node

A node may list `variants`; Hobsmith takes the first whose `when` matches. If none does, the node's own
settings apply.

```toml
[kind.code.workflow.node.author]
role = "developer"
profile = "author"
template = "templates/code.md"
variants = [
  { when = { came_from = "review", verdict = "revise" }, template = "templates/code-revise.md" },
  { when = { visit = ">=3" }, profile = "strong", skills = ["narrow-scope"] },
  { when = { model = "qwen*" }, add = ["fragments/small-steps.md"] },
]
```

A variant may set `template` (replaces it), `add` (fragments appended to the brief, in order),
`skills` (given in addition to those chosen by their `for`), and `profile` (another profile for this
visit, such as a stronger model on the third visit). `combine = true` lets the `add` of all matching
variants combine; otherwise only the first match counts. Variants with the same `when` and
`pick = "rotate"` take turns, by a hash of the item's id, so the same item always gets the same one.

## Conditional sections

A template, fragment or skill may hold sections kept only when a selector matches. They do not nest:

```markdown
{{#when verdict=revise}}
Your previous result was sent back. Fix the findings below before anything else.
{{/when}}
{{#when visit>=3}}
Earlier attempts failed. Keep to the smallest change that passes the checks.
{{/when}}
```

Write the selector as `fact=value` forms separated by spaces. Without facts every section is dropped.

## Node outputs

Any node may write named outputs to `.hobsmith/out/<name>.md` (a command node may name its standard
output: `output = "errors"`). A node lists them as `outputs = ["fix-plan"]`. Later templates include
the latest as `{{out.fix-plan}}`. Examples: a command that condenses compiler errors, a cheap agent
that orders the review's findings into a plan, a script that fetches the spec paragraphs an item
cites. Outputs belong to one item's walk and are not committed.

## What is recorded

For every visit the journal records the variant, the fragments added, the skills given, the outputs
included and the brief's hash. `hobsmith status --content` shows, per node and variant, how many visits
led to each verdict, for choosing between alternatives. Hobsmith never retires a variant itself.

---
type: ADR
id: ADR-SMT-029
name: "The content of each brief is chosen from the walk of the workflow graph: selectors, variants, edge content, conditional sections, graph-aware skills and node outputs"
status: accepted
---

## Context

Under ADR-SMT-028 each kind's workflow is a graph that the product writes, and Sysmith walks it. The
text an agent node gets is still fixed per node: one template, and the skills whose `for` matches
(ADR-SMT-024). Driving the first product showed that the right text depends on how the walk got to the
node:

- An author sent back by the review needs the findings first and the item second; an author on its
  first visit needs the reverse.
- After the third failed visit, PI-EX-048 needed a narrower brief with the traps spelled out; the
  owner had to write that by hand.
- Qwen needed "write large files in parts and end each file with a newline"; Claude did not.
- Thirteen review findings were handed to Qwen as they came. A short, ordered plan of fixes, made by
  a cheaper step, would have used less of its context.

The owner asked (20 December 2026) that the graph influence the prompts and skills, with alternative
content. Under ADR-SMT-028 Sysmith does not judge which content is good: it matches, includes,
stores and records. The product writes the rules and the content.

## Decision

### 1. The walk's facts

The facts of `.sysmith/event.json` (ADR-SMT-028) are the vocabulary of every rule below:

| Fact | Meaning |
|---|---|
| `node`, `visit` | this node, and how many times it has run for this item (1 on the first) |
| `came_from`, `verdict` | the node the walk came from, and the verdict that led here |
| `path` | the nodes walked so far, in order |
| `profile`, `model` | the profile of this node, and its model |
| `kind`, `paths`, `labels` | the item's kind, its write scope, and its labels in the model |
| `limits` | attempts, time and cost used, and the limits |

### 2. Selectors

A selector is a table of facts, all of which must match: `{ came_from = "review", verdict =
"revise" }`. A value may be a list (any of them), a glob for text (`"qwen*"`, `"stack/**"`), or a
comparison for numbers (`">=3"`). `path` matches when it contains the given node. There is nothing
else: no expressions, no code.

### 3. Variants of a node

An agent node may list `variants`. Sysmith takes the first whose `when` matches; when none does, the
node's own settings apply.

```toml
[kind.code.workflow.node.author]
role = "developer"
template = "templates/code.md"
variants = [
  { when = { came_from = "review", verdict = "revise" }, template = "templates/code-revise.md" },
  { when = { visit = ">=3" }, template = "templates/code-narrow.md", skills = ["narrow-scope"] },
  { when = { model = "qwen*" }, add = ["fragments/small-steps.md"] },
]
```

- A variant may set `template` (replaces it), `add` (fragments appended to the brief, in order),
  `skills` (skills given in addition to those chosen by their `for`), and `profile` (another profile
  for this visit, such as a stronger model on the third visit).
- `add` from all matching variants is combined when the variant sets `combine = true`; otherwise only
  the first match counts. This keeps the common case, one variant per situation, simple.
- **Alternatives side by side.** Variants with the same `when` and `pick = "rotate"` take turns:
  Sysmith picks by a hash of the item's id and the node, so the same item always gets the same one
  and different items spread over them.

### 4. Content on edges

An edge may carry fragments to the next node's brief, so the text depends on the way the walk took:

```toml
on = { revise = { to = "author", add = ["fragments/after-review.md"] },
       fail   = { to = "author", add = ["fragments/after-refusal.md"] } }
```

The short form `revise = "author"` stays valid.

### 5. Conditional sections in templates and fragments

Templates, fragments and skills may hold sections that are kept only when a selector on the facts
matches:

```markdown
{{#when verdict=revise}}
Your previous result was sent back. Fix the findings below before anything else.
{{/when}}
{{#when visit>=3}}
Earlier attempts failed. Keep to the smallest change that passes the checks.
{{/when}}
```

The selector in a section uses the same forms as §2, written `fact=value` and separated by spaces.
Sections do not nest. Unknown facts make `sysmith check` report the template.

### 6. Skills chosen by the graph

A skill's front matter (ADR-SMT-024) gains `when`, a selector of §2 that must match in addition to
`for`:

```yaml
for:
  kinds: [code]
when:
  verdict: revise
  model: "qwen*"
```

`for` keeps its meaning (any of its kinds, roles or paths); `when` narrows it with the walk's facts.

### 7. Nodes produce content for later nodes

Any node, command or agent, may write named outputs to `.sysmith/out/<name>.md` (a command may also
name its standard output as an output with `output = "<name>"` in its node). Sysmith keeps each output
with the walk, the latest version of each name, and later templates include it with `{{out.<name>}}`;
an output that does not exist yet is empty. Examples:

- A command node that condenses compiler errors into a short list.
- A cheap agent node that turns the review's findings into an ordered plan of fixes, between the
  review and the author.
- A script that fetches the specification paragraphs an item cites, before the author starts.

Outputs belong to one item's walk and are not committed. A node's `out` names are listed in its
settings (`outputs = ["fix-plan"]`) so that `sysmith check` can report a template that includes an
output no node produces.

### 8. What was used is recorded

For every visit, the journal records the variant chosen, the fragments added, the skills given, the
outputs included, and the hash of the whole brief (as ADR-SMT-013 records today). `sysmith status
--content` shows, per node and variant, how many visits passed and how many were sent back or
refused. Choosing between alternatives is left to a person, or to a node a product adds for it;
Sysmith does not retire a variant itself.

### 9. Checks

`sysmith check` reports a selector with an unknown fact, a variant or edge naming a file that does not
exist, a conditional section that does not close, a skill `when` with an unknown fact, and an
`{{out.<name>}}` that no node lists in `outputs`. It warns about variants that can never be chosen
because an earlier one has the same or a wider `when` (except under `pick = "rotate"`).

## Alternatives considered

- **A template language with expressions and loops** (Handlebars, Jinja). Rejected: it moves logic
  into templates, where it is hard to check; selectors and sections cover the cases seen so far.
- **Let an agent write each brief.** Possible as a node under §7, and a product may do it; not the
  default, since it costs a request on every step and makes briefs hard to compare.
- **Separate nodes for each situation** (an `author-after-review` node, an `author-narrow` node).
  Possible with ADR-SMT-028 alone, but it multiplies nodes and edges for what is a change of text.

## Consequences

- The product can tune what each model sees in each situation without changing Sysmith or the graph's
  shape, and compare alternatives with the journal's counts.
- Briefs vary more; the brief's hash and the recorded variant keep each attempt reproducible.
- Node outputs add a little state to the walk; it lives in the journal and ends with the item.
- ADR-SMT-024's `for` is unchanged; `when` is added to it. ADR-SMT-028's edges gain the long form
  `{ to, add }`.

## Built (20 December 2026)

Built in PI-SMT-064 step 7: the facts (§1; `labels` are the item's `labels` or `tags`), selectors
(§2), variants with `template`, `add`, `profile`, `combine` and `pick = "rotate"` (§3), edge
fragments (§4), `{{#when}}` sections in templates and fragments (§5), node outputs with `outputs`
and a command's `output` (§7), the journal's record of each agent visit and `sysmith status
--content` (§8), and the checks of §9. A workflow may start at any node; the run's budget follows
its lead agent, the first agent the walk can reach.

Skills chosen by the graph (§6, and a variant's `skills`) were built with skills (ADR-SMT-024), on
20 December 2026: a skill's `when` and its `{{#when}}` sections are matched against the walk's facts
for every agent step, and `sysmith check` refuses a variant that names a skill that does not exist.
The brief's hash is recorded for an author's visit, not yet for a judging node's.

## Accepted

Accepted by the owner on 20 December 2026, together with ADR-SMT-024, 026, 027, 028 and 029, to be built in PI-SMT-064.

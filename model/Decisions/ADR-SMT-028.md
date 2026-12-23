---
type: ADR
id: ADR-SMT-028
name: "Sysmith is a generic orchestrator: each kind's workflow is a graph of steps, scripts or agents, joined by their verdicts; a person is asked only where the graph or the configuration says"
status: accepted
---

## Context

Driving the first product on 19 and 20 December 2026, most of the owner's work was routine: granting a new
budget after failures that were not the agent's fault, adding a missing sentence to an item after a
refusal, splitting an item that kept failing, merging results that passed their gates and their
review, and turning the remaining findings of a disputed result into a fix item. Each waited for the
owner, sometimes for hours, while the only model slot was idle.

At the same time, Sysmith gained judgement of its own in code: when to keep a refused attempt's files,
when a result is disputed, after how many failures a person is asked. Every such rule is one more
place where the workflow is fixed in Sysmith instead of described by the product.

The owner's direction (20 December 2026): Sysmith should not be smart. It is a generic orchestrator
that works with any product; the product defines its workflow as a graph of configured steps, which are
either deterministic scripts or agents. It runs autonomously unless something really needs a person.

## Decision

### 1. Sysmith walks a graph; it does not judge, and it knows nothing of any product

The workflow of each kind is a graph that the product writes. Sysmith walks it: it runs a node,
reads the node's verdict, follows the edge for that verdict, and records each step. Every decision
that needs judgement or knowledge of the product is a node. Sysmith's own rules are limited to the
mechanical ones: a node answered or not, limits of time, attempts, visits and money are reached or
not, scopes are kept or not. Nothing in Sysmith's code names a product, a language, a build tool or
a test framework, and no order of steps is built in.

### 2. A node is a command, an agent, a group, a built-in action or a person

```toml
[kind.code.workflow]
start = "author"

[kind.code.workflow.node.author]
role = "developer"                         # an agent (ADR-SMT-021); does work in the workspace
template = "templates/code.md"
on = { done = "gate", ask = "triage-question", failed = "author" }
limit = { visits = 6, on = "failing" }

[kind.code.workflow.node.gate]
all = ["stack-tests", "configurator-tests"]   # a group: commands of components.toml, run in parallel
on = { pass = "review", fail = "author" }

[kind.code.workflow.node.review]
role = "reviewer"
template = "templates/review.md"
evidence = ["stack-evidence"]              # commands whose output goes into the brief
on = { pass = "land", revise = "author", owner = "person" }
limit = { visits = 3, on = "disputed" }

[kind.code.workflow.node.failing]
command = "failure-rules"                  # a script decides the clear cases ...
on = { go_on = "author", defer = "split" }

[kind.code.workflow.node.split]
role = "planner"                           # ... an agent the rest
template = "templates/split.md"
on = { split = "sysmith:replan", change = "author", drop = "sysmith:drop", owner = "person" }

[kind.code.workflow.node.disputed]
role = "triage"
template = "templates/triage-disputed.md"
on = { fix = "land", revise = "author", owner = "person" }

[kind.code.workflow.node.land]
action = "sysmith:hold"                    # or sysmith:merge
```

- **Agent nodes** (`role`, `template`, `profile`) run in a workspace as steps run today. An agent
  that may not change files names the verdicts it may give in `verdicts` (default: a review's
  `pass`, `revise` and `owner`); `owner` and `defer` are always allowed, and it writes its verdict
  to `.sysmith/review.json`.
  An agent node may change files (an author) or must not (a reviewer, a triage agent: `changes =
  false`, checked by Sysmith as the review step is checked today).
- **Command nodes** (`command`) run a command of `components.toml`. Its exit code is its verdict
  (`pass` or `fail`), unless it prints a verdict as JSON on its last line.
- **Groups** (`all`, or `any`) run several commands or nodes on the same commit; `all` gives `pass`
  only when every member passes, `any` when one does. The members' output is kept as evidence.
- **Built-in actions** (`action = "sysmith:..."`) do one mechanical thing and decide nothing:
  `sysmith:merge`, `sysmith:hold` (wait on the review branch for a person to merge), `sysmith:drop`
  (Syscribe has no dropped status: the item becomes blocked, with the reason added to its text),
  `sysmith:replan` (add the items of a `split` verdict and end this item), `sysmith:restart` (discard
  the changes of the last visit, back to the last kept result or the base, and follow its `on.done`),
  `sysmith:pause` (end this run; the item stays to do and the next run walks again from the start),
  `sysmith:rewrite` (the last verdict's `text` becomes the item's text; the walk goes on from
  `on.done`, from where the item started).
  An action with no `on` ends the walk.
- **`person`** is a node every graph has: Sysmith asks the owner a question with the path that led
  there and the last verdict's reason, and follows the edge named by the answer (`on` of the node that
  sent it there, read as the answer's choices).

### 3. Every node gets the same input and gives a verdict

- Sysmith writes `.sysmith/event.json` for each node: the item, the path walked so far with each
  node's verdict and reason, the attempts with their outcomes, refusals, findings and evidence, the
  budget used, and the commit concerned. A command gets the file's path in the environment variable
  `SYSMITH_EVENT` (an argument would break commands that take none); an agent finds it in its
  workspace at `.sysmith/event.json`, and its template may include it with `{{event}}`.
- A node answers with a verdict name and a reason in `.sysmith/verdict.json`, or a command on its
  last line. The verdict's fields carry what the next node or action needs: findings for `revise`,
  the new text for `change`, the new items for `split`, the budget for `go_on`.
- Verdict names are the product's own. The only reserved ones are `defer` and `failed`: `defer` means
  the node cannot decide; it follows `on.defer` if the node has one, and goes to `person` otherwise.
  `failed` is given by Sysmith when an agent ended without a readable result or a command could not
  run.
- A verdict with no edge in `on` goes to `person`, with the verdict and its reason.

### 4. The walk carries the work, and limits end loops

- The walk carries one workspace and one commit: an agent node that changes files makes a new commit
  on it, and every later node sees that commit. A node that goes back to an author (`revise`, `fail`)
  continues from the current commit; `sysmith:restart` discards only the last visit's changes.
- Each node may set `limit = { visits = N, on = "<node>" }`. On its N+1st visit the walk goes to that
  node instead. The kind's budget of attempts and time (ADR-SMT-023) is a limit on the whole walk,
  with its own `on_budget`, and `person` when not set.
- The journal records each visit: node, verdict, reason, commit, time and cost. `sysmith status`
  shows where each running item is in its graph.

### 5. `sysmith check` checks the graph

It reports a node that names a command, role, profile, template or node that does not exist; a node
that cannot be reached from `start`; a cycle with no node that sets `limit`; and a graph from which no
action or `person` can be reached. It warns about a verdict a template mentions that has no edge.

### 6. Every kind is a graph, and `sysmith init` writes today's as the default

Plan, author, gate, review and merge are no longer built in: `sysmith init` writes them as the default
graph of each kind (the planning kind's graph runs a planner node, a plan review node and a `person`
node for the plan's approval). Today's settings `checks`, `review`, `review.checks`, `steps` and
`planner` are read as that graph for a while, and `sysmith check` says how to write it.

### 7. A person is asked only in these cases

- The walk reaches the `person` node: by an edge the graph names, a `defer` with no `on.defer`, or a
  verdict with no edge.
- A decision the configuration reserves for a person: `[owner] reserved = ["adr.accept", "plan.approve",
  ...]`. Sysmith's own ADRs are accepted only by its owner; a product may delegate its ADRs and plans.
- Something no agent can obtain: a document, an account, a licence, hardware.
- Spending beyond `[budget]` limits of money or time for the product, or a new paid service.
- Anything public or hard to undo: pushing to a shared remote, publishing, deleting a branch that is
  not Sysmith's own.

Everything else is decided by the graph's nodes. A product makes its workflow more autonomous by
replacing edges to `person` with nodes, one at a time.

### 8. What moves out of Sysmith's code

The fixed order of steps, the review rounds, keeping or discarding a refused attempt's files, the
step after the last review round, the budget question, owner questions from agents, and merging all
become nodes and edges of the default graphs.

## Alternatives considered

- **Keep a person on every decision.** It is safe, but the factory then runs at the speed of the
  person's attention; the run on the first product spent hours waiting for routine answers.
- **Put the routine decisions in Sysmith's code.** Rejected by the owner: the workflow would be fixed
  in Sysmith, and every product would get the same rules.
- **Fixed stages with a chain of deciders at each event** (this ADR's first amendment). Rejected by
  the owner: a generic orchestrator for any product needs workflows that are not plan, author, gate,
  review and merge, such as a product whose work is research, documents or data, or one that needs
  two reviews, a security check before review, or a person in the middle.
- **One general supervising agent.** Rejected: one agent with all the context is hard to check and
  expensive; nodes have small briefs and named verdicts.
- **Agents only.** Rejected: many decisions are rules, and a script decides them at no cost, the same
  way every time.
- **An existing workflow engine** (a state-machine library or a CI system). Not chosen: Sysmith's
  nodes need its workspaces, its journal and its limits, and the graph is small enough to walk
  directly. It can be revisited if graphs need features such as timers or sub-graphs.

## Consequences

- The product describes its workflow in `kinds.toml`, its commands and its templates; Sysmith's code
  becomes a graph walker with workspaces, a journal and limits.
- Agent nodes cost model requests; command nodes cost nothing. Both replace hours of waiting.
- A wrong verdict is visible in the journal and the item's history, and a person can reverse
  it; `sysmith status` lists the decisions nodes made since the person last looked.
- A badly drawn graph can loop or stall; `sysmith check` and the limits on visits bound the damage.
- ADR-SMT-021 (roles), 022 (parallel runs), 023 (budgets) and 025 (review) keep their meaning; 025's
  review step becomes a node of the default graph.

## Built so far (20 December 2026)

Driven kinds: every driven kind writes its graph; `step`, `gate` and `review` are refused for
them, and `sysmith graph <kind>` prints the graph that does what they did. Planned kinds (goals)
walk a planning graph since 20 December 2026: `[kind.goal.workflow]` with a start agent that
proposes (`planner`), judging agents (`changes = false`), and the actions `sysmith:approve-plan`
(write the plan, approved unless the owner reserves `plan.approve`), `sysmith:propose-plan` (write it
for the owner to approve) and `sysmith:pause`. Verdicts: the planner gives `proposed`, `invalid` (its
proposal failed Sysmith's checks, which go back to it as reasons) or `blocked`; a review `pass`,
`revise` or `owner`; an arbiter, with verdicts of its own such as `accept` and `drop`. Limits bound
the loops as in a driven kind. A planned kind without a written graph gets the one its `planner`,
`template` and `review` settings mean (`sysmith graph <kind>` prints it), which writes the plan for
the owner after the review's rounds, as before; `sysmith init` writes an explicit graph with an
arbiter, so a new product's plans are approved by the workflow. Not for planning nodes yet:
variants, fragments and sections (ADR-SMT-029), command nodes. Skills (ADR-SMT-024) are still not
built.

Section 7, built on 20 December 2026 at the owner's direction "everything runs autonomously
unless there is a problem":

- `[owner] reserved` in `project.toml` names the decisions kept for a person: `plan.approve` and
  `adr.accept`. Without the section both are kept; `sysmith init` writes it empty.
- A plan whose plan review passes is approved by Sysmith when `plan.approve` is not reserved: the
  approval question is recorded as answered by Sysmith (`answerBy: any`), and its items start. A
  plan whose review asks the owner, or stays disputed, still waits for a person.
- `sysmith:merge` merges when git merges cleanly, even if the product's branch moved since the item
  started; on a conflict the merge is undone and the result is held. After a merge whose review
  passed, the ADRs the result added or changed with status `proposed` or `draft` are accepted when
  `adr.accept` is not reserved, and the review's open findings (all but nits) become one follow-up
  item of the same kind beside the item; a follow-up's own findings get no further follow-up.
- `sysmith check` refuses a delegated `adr.accept` when the model's `.syscribe.toml` keeps ADR
  `accepted` for a person. The default `.syscribe.toml` and the default graphs now merge, and keep
  only the approval of requirements for a person.

A tie-breaker for a disputed result (20 December 2026): a review whose rounds are used up, or an
author that leaves its result unchanged after a review, goes to an `arbiter` node, a judging agent
with its own verdicts `accept`, `split`, `change` and `drop` (and `owner`). `accept` merges the result
as reviewed (`Sysmith-Review: arbitrated`, the arbiter's reasoning in the commit) and the review's
open findings become the follow-up item; the others are the failing path's. Nothing loops back to the
author, so the arbiter is asked once. The default `model-work` graph and `templates/arbiter.md` have
it; a product gives the node a stronger profile than the reviewer's if it has one.

What still asks a person: a reviewer's `owner` verdict, an arbiter's or a split agent's
`owner`, a disputed plan, questions no configured role can answer, results that do not merge cleanly, and the budget
question when no failing path is written.

## Accepted

Accepted by the owner on 20 December 2026, together with ADR-SMT-024, 026, 027, 028 and 029, to be built in PI-SMT-064.

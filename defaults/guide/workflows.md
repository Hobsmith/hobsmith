# Workflows: the graph a kind walks

Hobsmith does not know how your work is done. You write it as a graph in `kinds.toml`; Hobsmith walks
it, runs each node, reads the verdict, follows the edge for that verdict, and records every step.
`hobsmith graph <kind>` prints a kind's graph; `hobsmith check` verifies it; `hobsmith status` shows
where each running item is in it.

## The shape

```toml
[kind.code.workflow]
start = "author"                    # the first node

[kind.code.workflow.node.author]
role = "developer"                  # an agent node: does work in the workspace
profile = "author"                  # which profile (agent) plays it
template = "templates/code.md"      # its brief
on = { done = "gate", failed = "author", ask = "person" }
limit = { visits = 4, on = "failing" }    # on the 5th visit go to `failing` instead
```

- A node is named by its table: `[kind.<kind>.workflow.node.<name>]`.
- `on` maps each **verdict** the node may give to the **node** to go to. A verdict with no edge goes to
  `person` (the owner is asked).
- `limit = { visits = N, on = "<node>" }` bounds loops: on the N+1st visit the walk goes to that node
  instead. **Every cycle must pass a node that sets a limit**; `hobsmith check` refuses one that does not.
- The walk carries one workspace and one commit. An agent node that changes files makes a new commit;
  every later node sees it. Going back to an author continues from the current commit.
- The kind's `budget_attempts` and `budget_time` bound the whole walk besides the node limits.

## The five kinds of node

Which fields a node sets says what it is.

### Agent node: `role`, `profile`, `template`

Runs an LLM agent in the workspace with a brief rendered from `template`.

- An **author** (default `changes = true`) may change files. Its verdicts, given by Hobsmith from what
  happened: `done` (it wrote a result and the files are within its paths), `failed` (no readable
  result, or a refused change), `breach` (it changed a protected path), `unchanged` (it changed nothing
  after being sent back), `nothing` (it finished and there was nothing to do), `blocked` (it says it
  cannot do the work), `ask` (it put a question for the owner in its result).
  Two more have a way on without an edge: `unfinished` (it ran out of time before its result file) returns
  to the same node, which goes on from its files, at most twice in a row before the checks judge what is
  there; `incomplete` (its result file is missing or leaves out an acceptance criterion) does the same;
  `conflict` (see `hobsmith:merge`) returns to the lead author. An edge of that name overrides either.
- A **judge** has `changes = false`: it must not change files (Hobsmith checks) and writes its verdict
  to `.hobsmith/review.json` as `{"verdict": "...", "summary": "...", "findings": [...]}`. Its verdicts
  are `pass`, `revise` and `owner` unless the node lists others in `verdicts = ["accept", "split", ...]`.
  `owner` and `defer` are always allowed.
- `evidence = ["check-name"]`: commands run on the result first, their output put in the brief (they
  decide nothing).
- Give a judge another profile than the author's; a model reviewing its own output approves too readily.

### Command node: `command`

Runs a check of `components.toml`. Exit status 0 gives `pass`, anything else `fail`; or it may print
`{"verdict": "go_on", "reason": "..."}` on its last line. The path of `.hobsmith/event.json` is in the
environment variable `HOBSMITH_EVENT`.

### Group node: `all` or `any`

`all = ["check-a", "check-b"]` runs the checks together on the same commit: `pass` when every one
passes, `fail` otherwise. `any` passes when one does. Their output is kept as evidence.

### Action node: `action = "hobsmith:..."`

Does one mechanical thing and decides nothing. An action without `on` ends the walk.

| Action | Does |
|---|---|
| `hobsmith:hold` | publish the commit on branch `hobsmith/<id>` and wait there for a person to merge |
| `hobsmith:merge` | publish the commit and merge it into the product's branch (see below) |
| `hobsmith:drop` | end the item as `blocked`, with the reason added to its text |
| `hobsmith:replan` | add the items of a `split` verdict to the plan and end this item |
| `hobsmith:restart` | discard the last visit's changes, then follow `on.done` |
| `hobsmith:pause` | end this run; the item stays `todo` and its next run goes on from its result, if it has one |
| `hobsmith:rewrite` | the last verdict's `text` becomes the item's text; then follow `on.done` |
| `hobsmith:approve-plan` | (planning graphs) write the proposed plan, approved unless `plan.approve` is reserved |
| `hobsmith:propose-plan` | (planning graphs) write the proposed plan and leave its approval to the owner |

Before `hobsmith:hold` or `hobsmith:merge` publishes a commit, the checks of the workflow's groups run once more on a clean copy of it: what git
ignores, such as the output of an old build, stays in the author's folder, and a check may pass for that alone. A result that fails there goes back to the
lead author, at most twice.

`hobsmith:merge` merges the branch if git merges it cleanly. When the product's branch moved on in more than
Hobsmith's own bookkeeping since the result was checked, the two are merged in a workspace first and the checks of the
graph's groups run on them together; the branch gets exactly what was checked. A result that conflicts, or that
fails together with the other work, goes back to its author on top of the moved branch, with the conflicts marked or the output of the checks, and is
checked and reviewed again; after two such rounds, or with uncommitted changes in the product's checkout,
it is held on its branch, and the merge is tried again on each pass. After a
merge whose review passed (or whose arbiter accepted), ADRs the result proposed are accepted unless
`adr.accept` is reserved, and the review's open findings become one follow-up item. That item is also done when its author changes nothing and
answers every finding with the reason why it stays; the answers are in its evidence and in the commit. Never commit to
the product's checkout while a drive is running: the merge needs it clean.

### `person`

Every graph has a node named `person`; you do not write it. Reaching it asks the owner a question
with the path that led there and the last reason. The owner's answer picks the edge.

## Verdicts

The names are yours, except those that Hobsmith gives (`unfinished` and `conflict`, above, and two more): `defer` (the node cannot decide; follows `on.defer`
if the node has one, else `person`) and `failed` (an agent ended without a readable result, or a command
could not run). A verdict a template tells the agent to give must have an edge; `hobsmith check`
warns when one has none.

## Changing a graph

A graph may be changed while a drive runs; each item goes on with the new one after its current step. See the `operating` topic.

## Edges with content

An edge may carry fragments to the next node's brief:

```toml
on = { revise = { to = "author", add = ["fragments/after-review.md"] }, fail = "author" }
```

The short form `revise = "author"` stays valid. See the `content` topic.

## The default graph of a driven kind

`hobsmith init` writes this for `model-work`; a `code` kind is the same with its own checks:

```
author --done--> gate --pass--> review --pass--> land (hobsmith:merge)
   ^               | fail          | revise        
   +---------------+---------------+               review --owner--> hold
author --unchanged--> arbiter          review limit (3 visits) --> arbiter
author limit (4 visits) --> failing --go_on--> end (pause) / --defer--> split --> replan | rewrite | drop
arbiter --accept--> land | split--> replan | change--> rewrite | drop--> drop | owner--> hold
```

The pieces and why:

- **gate**: command checks that must pass before anyone reads the result; a failure returns to the
  author with the check's output.
- **review**: an agent of another profile judges the result; `revise` returns it with findings.
- **arbiter**: when a review's rounds are used up, or the author leaves the result unchanged after a
  review, one more judge with all the rounds in front of it accepts the result (it is merged, and the
  open findings become a follow-up item), or narrows, splits or drops the item. Give it the strongest
  profile you have. Its `owner` verdict waits for a person.
- **failing**: a command that decides the clear case (such as every attempt breaking off without a
  result, which points at the agent or its service); it defers the rest to **split**, an agent that
  says `split` (new items), `change` (new text for this item), or `drop`.

## Planning graphs (kind `goal`)

A goal is planned again when it has no open item left. A planner that finds it reached writes `{"status": "reached", "summary": "..."}` in place of
a proposal, once every item of the goal is done. Hobsmith then asks a person on the goal, whatever `[owner] reserved` says, and plans nothing more
for it until they answer: `hobsmith answer <goal>#<question> yes` sets it to `done`, with those words as its evidence; any other answer goes
to the planner as what is still missing. A template of your own has to tell the planner of it.

A planned kind (a goal) walks a planning graph. Without one, Hobsmith builds it from `planner`,
`template` and `[kind.goal.review]`. Write it explicitly like this:

```toml
# check: kinds
[kind.goal]
planner = "author"
template = "templates/plan.md"

[kind.goal.workflow]
start = "plan"

[kind.goal.workflow.node.plan]
role = "planner"
profile = "author"
template = "templates/plan.md"
on = { proposed = "review", invalid = "plan", blocked = "stuck" }
limit = { visits = 7, on = "stuck" }    # a proposal that Hobsmith's checks refuse counts too

[kind.goal.workflow.node.review]
role = "reviewer"
profile = "reviewer"
template = "templates/review-plan.md"
changes = false
on = { pass = "approve", revise = "plan", owner = "ask" }
limit = { visits = 2, on = "arbiter" }

[kind.goal.workflow.node.arbiter]
role = "arbiter"
profile = "reviewer"
template = "templates/plan-arbiter.md"
changes = false
verdicts = ["accept", "drop"]
on = { accept = "approve", drop = "stuck", owner = "ask" }

[kind.goal.workflow.node.approve]
action = "hobsmith:approve-plan"

[kind.goal.workflow.node.ask]
action = "hobsmith:propose-plan"

[kind.goal.workflow.node.stuck]
action = "hobsmith:pause"
```

Rules for a planning graph: only agent nodes and the actions `hobsmith:approve-plan`,
`hobsmith:propose-plan` and `hobsmith:pause`; the start must be the proposing agent (the planner gives
`proposed`, `invalid` (its proposal broke Hobsmith's checks; the reasons go back to it) or `blocked`);
every other agent must be a judge (`changes = false`) on a profile other than the planner's.

## Checks `hobsmith check` makes of a graph

A node naming a command, role, profile, template or node that does not exist; a node unreachable from
`start`; a cycle with no limit; a graph from which no action or `person` is reachable; a planning
action in a driven kind; a judge sharing the planner's profile; a selector with an unknown fact; a
variant or edge naming a missing file; an `{{out.name}}` that no node lists in `outputs`.

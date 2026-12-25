# The configuration files

All files of the product are in `hobsmith/` and are TOML, except templates, skills and fragments,
which are Markdown. `hobsmith init --name <Name> --prefix <PFX>` writes a working layout and never
overwrites a file. `hobsmith check` validates everything; run it after every edit.

Paths in these files are relative to the product's top-level repository unless said otherwise.
Durations are written `90s`, `20m`, `2h`, `1d`.

## project.toml

```toml
# check: project
[layout]
version = 1

[product]
name = "Tally"              # also names the state folder: ~/.local/state/hobsmith/tally
model = "model"             # the Syscribe model's root, relative to the repository
id_prefix = "TL"            # new model ids look like PI-TL-141, ADR-TL-012

# A folder outside the repository that agents may read, such as specifications.
[references.file-format]
description = "The specification of the file format"
# The folder's path is machine-specific: set it in local.toml.

# Words for templates and skills, there as {{facts.test}} (topic `content`).
[facts]
language = "C"
test = "make test"

# How the one Hobsmith process drives items.
[drive]
parallel = 1                # items running at once, if the machine and the profiles allow it too
shared = ["model/**"]       # paths that items running together may both write (conflicts show at merge)
outage_wait = "12h"         # how long to wait for a dead model server or a rate limit before failing the run

# Decisions kept for a person. Empty, as here, the workflow makes both: approving plans and accepting
# ADRs. Without the section, both are kept.
[owner]
reserved = []               # "plan.approve" and/or "adr.accept"
```

- `[drive] workspace`: where the work is done. Hobsmith never works in your checkout.

  | | `"clone"`, the default | `"worktree"` | `"tree"` |
  |---|---|---|---|
  | Where | a clone for each item and each judge | a git worktree for each | one folder for all, one after the other |
  | Items at once | as many as `parallel` allows | the same | one, whatever `parallel` says |
  | What the last item built | gone | gone | stays, so the next build is short |
  | An agent without a sandbox can reach | its clone | your repository's `.git` too | the folder |
  | The checks once more on a clean copy | yes | yes | no |

  Take `tree` when building from the beginning takes long; a check may then pass for a file left from an earlier build. Take `worktree` when the repository is so large that a clone
  takes long. Else leave it. The workspace of a finished item is removed; one that is stuck keeps its own. Planted faults, trials and the scripts of tasks have a clone of their own in every way.
- `[review] other_model = true`: no step may judge with a model that an author of the same kind uses, in a variant neither. Hobsmith then runs
  nothing until that holds; without it, `hobsmith check` only warns. Models are compared by their names in `profiles.toml`: two names of one model look
  different to it, and so do two versions of one family.
- `[review] every_change_checked = true`: a result that changes files which none of its checks looks at goes back to its author, who takes them back
  or gives a reason in `left_out`, for the reviewer to judge. Without it these files are named to the reviewer, and in the commit as `Hobsmith-Unchecked`. A check looks at the paths of its
  component; one without a component looks at everything. Work without any command check, such as a text that agents or people judge, has nothing to report.
- `[owner] reserved`: with `plan.approve` reserved, a plan whose review passes still waits for the
  owner; with `adr.accept` reserved, ADRs a merged result proposed stay `proposed`. A delegated
  `adr.accept` requires the model's `.syscribe.toml` not to list `ADR = ["accepted"]` under
  `[agents] human_only_status`; `hobsmith check` verifies this.
- `[drive] parallel` above 1 also needs `[machine] parallel` in `local.toml` and `parallel` on each
  profile; all default to 1, and the smallest wins.

## components.toml

Components, environments and checks: what the product is made of and how a result is judged.

```toml
# check: components
[environment.host]
requires = { syscribe = ">=0.67.0", cmake = ">=3.20" }   # each one `hobsmith check` runs `<tool> --version` for, and fails when it is missing or older
# confined = true           optional: what its checks may touch; see "Checks that run confined"

[component.model]
paths = ["model/**"]        # the files that belong to it
# containment = ["local"]          optional: only agents under these containment levels may work on a kind that may change it. It is
#                                  about changing: any agent can read what is in its workspace

# A check judges a result: any command.
[check.model-valid]
component = "model"
run = "syscribe -m model validate"   # exit status 0 passes, anything else fails
environment = "host"
timeout = "10m"             # optional: how long it may take, an hour if not given; then it is stopped, and has failed
# reports = { "build/junit.xml" = "junit" }   optional: test reports the command writes, with their format: "junit", or
#                             "libtest" with the file "-" for what `cargo test` prints
```

Agents and people judge as steps of the workflow (topic `workflows`), and not as checks. Older files may have `rigour`, `setup`, `implements`, `agent_may_run`, and checks with `sort`, `profile` or `template`:
they are read and do nothing, and `hobsmith check` says so.

A check named by a node (`all = ["model-valid"]`, `command = "failure-rules"`, `evidence = [...]`)
must exist here. Command checks run in a scratch clone of the result, so a check cannot change the
result. Put a check's script under `hobsmith/checks/` and call it from `run`.

### Checks that run confined

A check runs what an agent wrote: its code, its tests, its build files. Without `confined` it does so as you, outside of the agent's sandbox: it can read your
files, use your keys and reach your network. With `confined = true` the kernel confines every check of an environment (Landlock and seccomp; Linux 6.7 or newer, no
privilege needed):

```toml
[environment.build]
confined = true
read = ["~/.cargo", "~/.rustup"]    # what the build needs beside the system: to read and to run
write = []                          # folders it may write to as well, such as the store of a package manager
ports = []                          # TCP ports it may connect to; without any it has no network
```

- It has its workspace, where it may build and run; `/usr`, `/etc` and the like; the folders on your `PATH`; and `read`, `write` and `ports`. It has none of
  your variables but `PATH`, `HOME`, `USER`, the language and the time zone, and a `TMPDIR` of its own. It cannot see the rest of your home, nor Hobsmith's state folder.
- A link leads nowhere if its target is not allowed: a program in `~/.local/bin` that points to somewhere else needs that place in `read`.
- `~/.cargo` may hold a key for publishing. Name what is needed below it (`~/.cargo/bin`, `~/.cargo/registry`) if yours does.
- It cannot listen on a port: tests that start a server do not run confined. It cannot talk to Docker or another program of the machine either.
- What is not enforced is the host behind a port.
- Where the machine cannot confine, the check is not run and the item stops with that word; `hobsmith check` says so before.

It holds for the checks of this environment wherever Hobsmith runs them: in a group, on the clean copy, at the merge, as evidence for a review and with planted faults.
A `run` of a task that names no check, entry scripts and the scripts of gap rules are your own, and run as you.

## kinds.toml

A kind is a type of work; its **workflow** is the graph that carries it out (see the `workflows`
topic). The kind says what an agent of that kind may write.

```toml
# check: kinds
[kind.model-work]
description = "Write proposed decisions, requirements and plan items into the model"
writable = ["model/**"]                 # paths an agent of this kind may change
protected = ["model/.syscribe.toml", "hobsmith/**"]   # paths it may never change (checked on every result)
id_block = 40                           # new ids of each prefix a run may use (default 10)
budget_attempts = 6                     # attempts an item may use in all, before the owner is asked (default 6)
budget_time = "2h"                      # time its attempts may take in all (default 2h)
plant_faults = 10                       # for `hobsmith:plant-faults`: faults planted in one result (default 10)
# complete = ["requirement-without-testcase"]   optional: what every new element needs before the review
plant_time = "15m"                      # and the time that may take (default 15m)
# containment = ["local"]               optional: only agents under these levels may work on this kind, judge it or be asked about it; else nothing runs

[kind.model-work.workflow]
start = "author"
# ... nodes: see the `workflows` topic

# A goal is planned, not driven.
[kind.goal]
planner = "author"                      # the profile of the planning step
template = "templates/plan.md"
# [kind.goal.workflow] optional planning graph, see the `workflows` topic

# Roles other agents may ask a question (an answer is advice, never a decision of record).
[role.architect]
description = "Explains the accepted architecture and decisions in the model"
profile = "author"
template = "templates/answer.md"
```

Other settings of a kind: `gate` (names of checks every result must pass), `entry` (queries or
scripts a work item must satisfy before it starts: the named queries `achieved-approved`,
`adrs-accepted`, or `{ script = "hobsmith/rules/x.sh" }`), `max_role_questions` (top level of the file:
the most questions an item may ask roles in one attempt, default 3). A kind that carries a
`workflow` does not also use the older `step`, `gate` and `review` settings; `hobsmith graph <kind>`
prints the graph those older settings mean, to copy under `[kind.<kind>.workflow]`.

### A complete kind for code

`hobsmith init` writes `model-work` (work on the model) and `goal`. To add a kind, copy the whole
`[kind.model-work...]` text of `examples` and rename it, then change what is product-specific: the
`description`, `writable` and `protected` paths, the `all = [...]` of the gate (checks defined in
`components.toml`), and the template. Everything else (the review, the arbiter, the failure handling,
the merge) can stay. `hobsmith graph <kind>` only prints the graph of a kind that is already defined.
This is the shipped graph, renamed and with a second check, a complete kind:

```toml
# check: kinds
[kind.code]
description = "Write and change the product's code and its tests"
writable = ["src/**", "tests/**"]
protected = ["model/**", "hobsmith/**"]

# The workflow of the kind (ADR-SMT-028): nodes joined by the verdicts they give. Hobsmith walks
# it and decides nothing itself. `hobsmith check` checks it; `hobsmith graph code` prints it.
[kind.code.workflow]
start = "author"

# The author does the work. After 4 visits without reaching the end, the item is failing.
[kind.code.workflow.node.author]
role = "author"
profile = "author"
template = "templates/code.md"
on = { done = "gate", failed = "author", breach = "restart", unchanged = "arbiter", nothing = "end", blocked = "person", ask = "person" }
limit = { visits = 4, on = "failing" }

[kind.code.workflow.node.restart]
action = "hobsmith:restart"
on = { done = "author" }

# Command checks; a failure goes back to the author, who continues from its files.
[kind.code.workflow.node.gate]
all = ["model-valid", "tests"]       # every check that must pass, defined in components.toml
on = { pass = "review", fail = "author" }

# Another profile judges the result (ADR-SMT-025); after 3 reviews an arbiter decides.
[kind.code.workflow.node.review]
role = "reviewer"
profile = "reviewer"
template = "templates/review.md"
changes = false
on = { pass = "land", revise = "author", owner = "hold" }
limit = { visits = 3, on = "arbiter" }

# An item that keeps failing (ADR-SMT-026): a script decides the clear case, an agent the rest.
[kind.code.workflow.node.failing]
command = "failure-rules"
on = { go_on = "end", defer = "split" }

[kind.code.workflow.node.split]
role = "planner"
profile = "reviewer"
template = "templates/split.md"
changes = false
verdicts = ["split", "change", "drop"]
on = { split = "replan", change = "rewrite", drop = "drop", owner = "person" }

[kind.code.workflow.node.replan]
action = "hobsmith:replan"

[kind.code.workflow.node.rewrite]
action = "hobsmith:rewrite"
on = { done = "end" }

[kind.code.workflow.node.drop]
action = "hobsmith:drop"

# A result that passed is merged into the product's branch (ADR-SMT-028 §7: a local merge needs no
# person). When the review passed, its open findings become a follow-up item, and the ADRs it
# proposed are accepted unless `[owner] reserved` keeps that for a person. A result that does not
# merge cleanly is held on its branch.
[kind.code.workflow.node.land]
action = "hobsmith:merge"

# What the reviewer hands to a person is held on its branch.
[kind.code.workflow.node.hold]
action = "hobsmith:hold"

# The author and the reviewer disagree: one more judge, with all the rounds in front of it, accepts
# the result (it is merged, and the open findings become a follow-up item), or narrows, splits or
# drops the item. Give it a stronger profile than the reviewer's if there is one. Nothing here loops
# back, so the arbiter is asked once; only its `owner` verdict waits for a person. An author that
# leaves its result unchanged after a review also comes here.
[kind.code.workflow.node.arbiter]
role = "arbiter"
profile = "reviewer"
template = "templates/arbiter.md"
changes = false
verdicts = ["accept", "split", "change", "drop"]
on = { accept = "land", split = "replan", change = "rewrite", drop = "drop", owner = "hold" }

[kind.code.workflow.node.end]
action = "hobsmith:pause"
```

Then give the kind a template (copy `templates/model-work.md` to `templates/code.md` and add what an
agent of this kind must know), make sure the checks it names exist, and run `hobsmith check`.

**Older form (still read).** Before workflows, a kind listed `[[kind.X.step]]` tables (`role`, `profile`,
`template`, `session = "fresh"`: each step starts a fresh agent session), a `gate`, and a
`[kind.X.review]` (`role`, `profile`, `template`, `checks`, `rounds`, `verdicts`). A driven kind that
has a `workflow` refuses these; one that has none gets the graph they mean. Write new configuration
as a workflow.

### A kind for texts

Nothing in Hobsmith is made for code alone: a kind says which files may change, who does it and what is looked at. A check is any command, so it can count the
sections of a report, compare the terms of a translation with a glossary, or look for claims without a source. What no program can decide is judged by an agent
or a person. `hobsmith init` brings a template for a writer, `templates/text.md`; the review template serves as it is:

```toml
# check: kinds
[kind.text]
description = "Write and change the texts of the project"
writable = ["texts/**"]
protected = ["model/**", "hobsmith/**"]

[kind.text.workflow]
start = "writer"

[kind.text.workflow.node.writer]
role = "writer"
profile = "author"
template = "templates/text.md"
on = { done = "gate", failed = "writer", breach = "restart", unchanged = "hold", nothing = "end", blocked = "person", ask = "person" }
limit = { visits = 4, on = "end" }

[kind.text.workflow.node.gate]
all = ["model-valid"]                   # put a check of your own here; or leave the step out, and let `done` lead to `editor`
on = { pass = "editor", fail = "writer" }

[kind.text.workflow.node.editor]
role = "editor"
profile = "reviewer"
template = "templates/review.md"
changes = false
on = { pass = "land", revise = "writer", owner = "hold" }
limit = { visits = 3, on = "hold" }

[kind.text.workflow.node.restart]
action = "hobsmith:restart"
on = { done = "writer" }

[kind.text.workflow.node.land]
action = "hobsmith:merge"

[kind.text.workflow.node.hold]
action = "hobsmith:hold"                # a person reads it before it counts

[kind.text.workflow.node.end]
action = "hobsmith:pause"
```

- A kind without any command check is fine: then its judges decide alone, and they always see the whole result.
- Planted faults (`hobsmith:plant-faults`) and the proof without the change (`hobsmith:prove`) are for code; leave them out here.
- A second judge with a narrow question finds what one with a broad one misses: does each number have its source; would a newcomer understand it?
- For what is not made of files, such as an answer to a mail, define a `[task]`.

## Finding work nobody asked for

A **gap rule** turns what a query finds missing into work items, with no agent and no judgement:

```toml
# check: kinds
[kind.code]
writable = ["src/**", "tests/**"]

[gap.untested]
query = "testcase-without-code"       # or a script of yours: { script = "sh hobsmith/rules/x.sh" }
where = { testLevel = "L1" }          # only elements whose front matter has these values (a list: any of them)
batch = 4                             # gaps closed by one item (default 4)
items = 2                             # open items of the rule at a time (default 2)
every = 4                             # apply it also after every 4 finished items of the goal
write = { kind = "code", writes = ["tests/**"], priority = "high" }   # also `name`, `body` and `acceptance` (a list), instead of Hobsmith's own words
```

| Query | Finds |
|---|---|
| `requirement-without-testcase` | a requirement that no test case `verifies` and no requirement is derived from |
| `testcase-without-code` | a test case whose id no committed file outside the model names |
| `decision-without-work` | an accepted ADR that no work item and no file outside the model names. Many are carried out without being named: better left to a scout |

A script prints a JSON list of `{"id": "...", "name": "..."}`. The rules are applied when a goal has no open item
left, before its planner, and one with `every` also after that many finished items, beside the open ones. Their
items start at once. A gap that an open item names is left alone, and one whose
item is done is reported, not written again. `hobsmith gaps` shows what the rules find; `hobsmith gaps <goal>`
writes the items now.

A **scout** is an agent that looks for what no query sees, such as a decision carried out by half:

```toml
[kind.goal.scout]
every = 10                            # after this many of the goal's items were done since the last time
max_items = 3                         # most items it may propose (default 3)
template = "templates/scout.md"
# profile = "strong"                  # default: the planner's profile
```

What it proposes walks the goal's planning graph like a plan: Hobsmith's checks, the review, and the approval
(yours, if `plan.approve` is reserved). It may propose nothing. `hobsmith scout <goal>` runs it now.

## Tasks and schedules

A **task** is a small workflow that belongs to no work item: scripts, judging agents, actions and other tasks. What a
node answers picks the next one. This one runs all tests; when they fail an agent finds out why, and a real defect
becomes an urgent work item:

```toml
# check: kinds
[kind.code]
writable = ["src/**", "tests/**"]

[task.all-tests]
description = "Run every test on the main branch, and have what is broken mended."
timeout = "2h"                          # for each command (default 1h)

[task.all-tests.workflow]
start = "tests"

[task.all-tests.workflow.node.tests]
run = "make test-all"                   # a command line; or `command = "<check of components.toml>"`
on = { fail = "triage" }                # `pass` has no edge: the task ends there

[task.all-tests.workflow.node.triage]
role = "triager"
profile = "reviewer"
template = "templates/task.md"
changes = false                         # an agent of a task never changes files
verdicts = ["defect", "flaky"]
on = { defect = "mend", flaky = "again" }
limit = { visits = 2, on = "person" }

[task.all-tests.workflow.node.again]
task = "retry"                          # another task; its last verdict is this node's
on = { fail = "triage" }

[task.all-tests.workflow.node.mend]
action = "hobsmith:write-item"
write = { kind = "code", priority = "urgent" }   # and `name`, `body`, `writes`, as in a gap rule

[task.retry.workflow]
start = "tests"

[task.retry.workflow.node.tests]
run = "make test-all"

[schedule.all-tests]
cron = "0 2 * * mon-fri"                # minute hour day-of-month month day-of-week, by the machine's clock
task = "all-tests"
```

- **A script** runs on a fresh clone of the product's branch. It answers `pass` or `fail` by its exit code, or with
  `{"verdict": "...", "reason": "..."}` on its last line. It finds the walk's facts at `$HOBSMITH_EVENT`, and earlier
  outputs in `.hobsmith/out/<name>.md`, where it may write its own.
- **An agent** gets what the task found so far (`{{author_report}}`), and writes its verdict, `summary` and `text` to
  its result file. It judges and changes nothing: work is done by a work item, with its checks and its review.
- **Actions**: `hobsmith:write-item` (with what was found; answers `done`, or `open` when its last item is still open and
  it wrote none), `hobsmith:gaps` and `hobsmith:scout` (`done` or `nothing`),
  `hobsmith:trial` (one trial of the reviewer, below), `hobsmith:notify` (the alarm command).
- **A verdict without an edge** ends the task, with that verdict as its answer to the task that called it; `owner`,
  `defer` and `failed` go to `person`, who is told by the alarm command. A cycle needs a `limit`.
- Scripts take no agent's place, so they run beside the items. At an agent's node the task waits for a free place.
  Where a task is, is saved, so it goes on after a stop.

**Test results and test plans.** Syscribe rolls the verdicts of test cases up into its test plans; Hobsmith gives it the verdicts. A check
that runs tests says where its report is (`reports` in components.toml), and a test names its test case in its name (`tc_tl_004_...`) or
in a label (CTest: `LABELS "TC-TL-004"`). Or an active test case names its tests itself, as they stand in the report, in Syscribe's
`testFunctions`; one of them that did not run leaves it without a verdict, and a draft that does so stays a draft. The action `hobsmith:record-results` runs those checks on the product's branch and records
the worst verdict for each test case; a test case that is a draft becomes `active` when its tests pass. It answers `failing`, `done`, or
`nothing` when no test names a test case. The gap rule query `testcase-without-result` makes work of what no test names. A schedule with
`after_merge = true` runs it whenever the product's branch has changed:

```toml
[gap.without-result]
query = "testcase-without-result"
batch = 8
items = 1
write = { kind = "code" }

[task.test-results.workflow]
start = "record"

[task.test-results.workflow.node.record]
action = "hobsmith:record-results"
on = { failing = "mend", done = "gaps", nothing = "gaps" }

[task.test-results.workflow.node.gaps]
action = "hobsmith:gaps"

[task.test-results.workflow.node.mend]
action = "hobsmith:write-item"
write = { kind = "code", name = "Mend the failing tests", priority = "urgent" }

[schedule.test-results]
after_merge = true
task = "test-results"
```

`hobsmith status` and the page of `hobsmith web` show where each test plan stands, how many requirements nobody approved, and Syscribe's
warnings with how many are new.

**Testing the tests.** A kind that writes code may have a node with the action `hobsmith:plant-faults` between its gate and its
review. Hobsmith changes one line of the code that the result adds, runs the checks of that file's component, puts the line back and
takes the next. When the checks still pass with some of the changes, the verdict is `weak`, once: the author adds a test, or says in its
notes why the change does no harm. After that it is `pass`, and the reviewer gets the changes that no test notices. It needs no agent:

```toml
[kind.code.workflow.node.tested]
action = "hobsmith:plant-faults"
on = { pass = "review", weak = "author" }   # and the gate's `pass` goes to "tested"
```

**Comparing with a source.** Where elements of the model cite a standard or another document, a kind may have a node with the action
`hobsmith:check-sources` between its gate and its review. Each element that the result adds or changes is laid beside the exact text of
the items it cites, a few at a time, in a fresh session that sees nothing else. The judge goes through the source, condition by
condition. A finding has to quote the source; Hobsmith leaves out one whose words are not there. The verdict is `gaps`, once: the author
mends the element or says in its notes why the finding is wrong. After that it is `covered`, and the reviewer gets what is left.
These sessions use nothing of the item's budget.

```toml
[kind.model-work.workflow.node.compare]
action = "hobsmith:check-sources"
profile = "reviewer"
template = "templates/sources.md"
on = { covered = "review", gaps = "author" }   # and the gate's `pass` goes to "compare"
```

components.toml says where the text comes from. The command reads an element on its input and prints a JSON list of what it cites,
`[{"id": "STD_12", "text": "..."}]`; without a `text`, the source has no such item, which is a finding by itself. A reference of project.toml is at
`$HOBSMITH_REF_<NAME>`, in capitals with `_` for other signs:

```toml
[source.standard]
run = "python3 hobsmith/cited.py"
types = ["Requirement"]      # the elements to compare
batch = 12                   # items of the source in one session (default 12)
```

`hobsmith sources <id>...` compares elements that are merged already, while no drive runs.

**A complete result.** A work item may say what its result `makes` (below), and a kind what each new element needs:
`complete = ["requirement-without-testcase", "requirement-without-element"]` asks for a test case that verifies every new requirement and an
element that satisfies it. Before anyone judges a result, Hobsmith looks for all of it. What is missing goes back to the author, who adds
it or names it in the result file with a reason (`left_out`); the reviewer reads the reason.

**Mistakes that come back.** The task `learn-from-reviews`, which `hobsmith init` writes, looks through what reviews found. When the
same mistake was made in the results of two or more items and a script can see it, it writes a work item of the kind `known-mistake`.
Its author adds one script to `hobsmith/checks/known-mistakes/`; the action `hobsmith:prove` runs it on every version that had the
mistake, where it has to fail and name the file, and on the mended results and the product, where it has to pass. The result is
held for you (`hobsmith accept`), since all work has to pass the script from then on; delete one that raises false alarms. The check
`known-mistakes` runs them all: put it into the `all` of a gate. Scripts of your own may lie there as well.

**Trials of the reviewer.** `hobsmith:trial` takes a merged result, plants a small fault in it that the product's checks do
not notice, and lets the kind's reviewer judge it as it judges any result; every third trial has no fault. Each is judged twice,
with the author's own words and without. The copy holds nothing of the right version. `hobsmith trial --report` says how often
the reviewer caught the fault, passed it, or refused a good result, and lists the faults that got through, which often show a
missing test. In code and in the model a fault is a small slip; in a text for readers, a number off by one or a statement turned round.
Where a workflow has several judges, `hobsmith trial --step facts --in 'site/**'` says which one is tried and where the fault may be.
A trial takes two reviews, so give it the hours when nobody waits:

```toml
[task.try-the-reviewer.workflow]
start = "trial"

[task.try-the-reviewer.workflow.node.trial]
action = "hobsmith:trial"

[schedule.try-the-reviewer]
cron = "0 1-6 * * *"
task = "try-the-reviewer"
```

A **schedule** starts a task at the times of its crontab line, while `hobsmith drive --stay` runs. The line has the usual
five fields with `*`, lists (`1,15`), ranges (`9-17`), steps (`*/10`) and names (`mon`, `jan`), or is `@hourly`, `@daily`,
`@weekly` or `@monthly`. As in cron, when both the day of the month and of the week are given, either will do. For a task of one
step there is a short form, with one of these in place of `task`:

```toml
[schedule.lint]
cron = "0 */12 * * *"
command = "make lint"
on_fail = { kind = "code" }             # the item to write when it fails; left out: the owner is told

[schedule.dependencies]
cron = "0 6 * * mon"
item = { kind = "code", name = "Update the dependencies", body = "Update each dependency and run the tests." }
goal = "PI-TL-000"                      # default: the only open goal

[schedule.look-around]
cron = "0 3 * * *"
scout = true                            # or `gaps = true`
```

A new schedule waits for its next time, and one missed while no drive ran is made up for once. A task that is still
under way is not started again. `hobsmith schedule` shows when each runs next; `hobsmith task` lists the tasks and those
under way; `hobsmith task <name>` starts one now.

The kind of a work item is named in the model: a `PlanningItem` has

```yaml
metadata:
- type: Hobsmith::WorkItem
  kind: code                 # a kind of kinds.toml, or `goal`
  writes: ["stack/modules/Os/**"]   # optional: narrower than the kind's writable paths; items whose writes overlap do not run together
  makes: ["src/tally/README.md", "tests/tally/*.c", "TC-X-012"]   # optional: files the result adds or changes, and ids its files name
  fixes: ["PI-TL-139"]       # optional: items whose defect this item fixes (a miss of their review)
```

Syscribe's own field `priority` says how pressing an item is: `low`, `medium` (the same as none), `high` or `urgent`. The most
pressing item that is ready starts next, and what it waits for is as pressing as it is. For an `urgent` item a
running one stops after its current step and goes on later. Set it with `hobsmith priority <item> <level>`, in a
gap rule's `write`, or let the planner or a scout propose `low` or `high`. If everything is high, nothing is.

`hobsmith init` adds the stereotype's definition to the model. An item whose kind is not defined in
`kinds.toml` is refused.

## profiles.toml

```toml
# check: profiles
[containment.local]
network = ["127.0.0.1:8080"]      # the only host:port an agent may reach (the local model server)
sandbox = "bwrap"                 # "bwrap" (Hobsmith confines the agent), "ecosystem" (the tool's own sandbox), "none"

[containment.vendor]
network = "vendor"                # the ecosystem's own service
sandbox = "ecosystem"

[ecosystem.opencode]
adapter = "opencode"              # "opencode", "claude-code", "pi", "antigravity", "muse" or "copilot"
signin = "none"                   # a name; local.toml and the tool's own login say what it is
# program = "~/.opencode/bin/opencode"   optional: the program to start (a path, with ~/, or a name on PATH)

[ecosystem.claude]
adapter = "claude-code"
signin = "claude-subscription"
program = "~/.local/bin/claude"

[profile.author]
ecosystem = "opencode"
model = "llamacpp/qwen4-35b"      # what the tool names the model: `opencode models`, or `opus`/`sonnet` for Claude Code; "" for the one it is set to itself
containment = "local"
context_budget = 120000           # tokens the brief and work may use
brief_share = 0.1                 # the share of that for the brief (skills may use half of it)
attempt_time = "20m"              # one attempt's time limit
silence = "5m"                    # an attempt that prints nothing for this long is stopped
# hand_over_at = 120000            # tokens of context at which a fresh session goes on with a handover note (default: never)
# hand_over_half = true            # only on items with an even number, to compare
# write_by = "12m"                # a session that has changed no file by then is told to begin writing; or "never"
attempts = 3                      # attempts an item may spend on this profile in a run
parallel = 1                      # runs of this profile at once
```

**`hand_over_at`**: a model that runs on your machine gets slower as its session grows. Above this many tokens of context a session is
asked, between two steps, for a handover note: what is done, what it found out, what it decided, what is next. A fresh session goes on
with the brief, the files and that note, in the same attempt and within its time, up to four times. An author that has written no file in
its session does not hand over: it is told to begin writing, and has half as many tokens again. What the note leaves out is
forgotten, so try it with `hand_over_half = true` first: only items with an even number hand over, and `hobsmith history` and the events
`handover` and `attempt_end` let you compare. A reviewer whose profile has it hands over as well. Every reviewer writes its findings down as it goes, in
`.hobsmith/findings.jsonl`: a fresh session, or the next try after a session that broke off, begins with them, and Hobsmith adds to the
verdict what is written there and was not withdrawn. It needs an adapter that keeps sessions (OpenCode, unconfined); not given, it is off.

**`write_by`**: an agent that looks things up for its whole session and writes nothing loses all of it. After this time
(three fifths of `attempt_time` if not given) an author that has changed no file is stopped between two steps and goes on
in the same session, told to write down what it has. If its time still ends with nothing written, its next attempt goes
on with that session once. This needs an adapter that keeps sessions: OpenCode with `sandbox = "none"`; for others
nothing changes. A planner or a scout is told the same when it has no result file by then, and goes on in its session when its proposal has a mistake that Hobsmith can see.

**Pi** works as an ecosystem too, with every model that it knows (`pi --list-models`; your own in `~/.pi/agent/models.json`):

```toml
# check: profiles
[ecosystem.pi]
adapter = "pi"
signin = "none"

[containment.open]
network = ["127.0.0.1:8080"]
sandbox = "none"                 # Pi has none of its own and does not run in Hobsmith's yet: it can do whatever you can do here

[profile.pi-author]
ecosystem = "pi"
model = "llamacpp/qwen4-35b"     # provider/model, and with `:high` its thinking level
containment = "open"
context_budget = 120000
brief_share = 0.1
attempt_time = "40m"
silence = "20m"
attempts = 3
```

It goes on with its sessions and hands over as OpenCode does. Your extensions of Pi and the settings of the workspace are left out, so that an agent has only what the project gives it; `AGENTS.md` is read. Its sessions stand
beside Hobsmith's logs and not among your own.

**Antigravity**, Google's `agy`, is one more (sign in once with `agy login`; its models: `agy models`):

```toml
# check: profiles
[ecosystem.google]
adapter = "antigravity"
signin = "google-account"

[containment.google]
network = "vendor"
sandbox = "none"                 # it does not run in Hobsmith's sandbox yet: it can do whatever you can do here

[profile.google-reviewer]
ecosystem = "google"
model = "gemini-4-hydrogen-medium"
containment = "google"
context_budget = 120000
brief_share = 0.1
attempt_time = "30m"
silence = "10m"
attempts = 2
```

What it is given goes to Google; on a plan that costs nothing the terms may let them use it. Its own settings and plugins apply. It goes on with its conversations and hands over as OpenCode does.

**Muse Code**, Meta's `muse`, is set up in the same way, with `adapter = "muse"` and a model such as `muse-spark-1.2` (sign in with `muse login`, or set `META_API_KEY`). It goes on with its sessions, but does not tell what they hold, so
`hand_over_at` does nothing for it: it condenses a long session by itself. Telemetry and its web search are switched off in its own `~/.config/muse/settings.json`.

GitHub Copilot CLI works as an ecosystem too (install it with `npm install -g @github/copilot`, then sign in with
`copilot login`, or set `COPILOT_GITHUB_TOKEN`):

```toml
[ecosystem.copilot]
adapter = "copilot"
signin = "copilot-subscription"

[profile.copilot-reviewer]
ecosystem = "copilot"
model = "claude-haiku-4.5"        # a name from Copilot's own `/model` list
containment = "vendor"            # sandbox "ecosystem": no shell, writes in the workspace only, Syscribe read-only
context_budget = 120000
brief_share = 0.1
attempt_time = "30m"
silence = "10m"
attempts = 3
```

With `sandbox = "none"` Claude Code gets a shell besides its file tools, for a role that has to run something, such as a designer who looks at pages;
it can then do whatever you can do here. With `sandbox = "none"` Copilot gets every tool; `"bwrap"` is refused for it. If its containment's `network` names
one `host:port`, it uses the OpenAI-compatible model server there, offline and without a GitHub account; `model` is
then that server's name for the model. When its rate or quota limit is reached, the drive waits and tries again.

Whatever the sandbox, an agent cannot signal (kill) a process it did not start, where the kernel is 6.12 or
newer: with `"none"` and `"ecosystem"` Hobsmith uses Landlock for that, and bubblewrap has its own process
namespace. With `"none"` an agent can still read and write whatever you can.

- A profile **is** an agent: ecosystem (the tool), model, and limits. Give each role the profile you
  want it to use; use **another** profile (better, another model) for review: `hobsmith check` warns
  when a judge shares the author's model.
- `sandbox = "none"` runs the agent unconfined; `hobsmith check` warns about it.
- A model name is not checked beyond being non-empty; a wrong name fails at the first attempt.

## local.toml (this machine only)

`~/.config/hobsmith/local.toml` (or `$XDG_CONFIG_HOME/hobsmith/local.toml`). Never in the repository.

```toml
[product.tally.references]             # the folders behind the product's named references
file-format = "/data/specs/file-format"

[machine]
parallel = 1                           # agents at once on this machine

[notify]                               # alarms: a command run with a title and a message
command = ["notify-send"]
events = ["person", "failed", "infra_error", "stalled", "ended"]   # optional; every alarm when not given
```

## templates, fragments and skills

- `hobsmith/templates/*.md` are the briefs (see the `content` topic for the placeholders).
- `hobsmith/parts/*.md` are pieces that several templates or skills share, put in with `{{> name}}`.
- `hobsmith/fragments/*.md` are extra sections that a variant or an edge adds to a brief.
- `hobsmith/skills/*.md` are skills (see the `skills` topic).

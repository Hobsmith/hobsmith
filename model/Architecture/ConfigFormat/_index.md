---
type: Package
name: ConfigFormat
---

The format of a product's factory configuration, decided under PI-SMT-002 (ADR-SMT-004,
ADR-SMT-010, ADR-SMT-019, ADR-SMT-020). Layout version 1.

## Files

All in the `hobsmith/` folder of the product's top-level repository, in TOML:

| File | Holds |
|---|---|
| `project.toml` | layout version, product name, model location, id prefix, named references |
| `components.toml` | components, environments, checks, rigour levels |
| `kinds.toml` | task kinds and their pipelines, gap rules |
| `profiles.toml` | ecosystems, containment levels, agent profiles |
| `templates/*.md` | brief templates, one per step |

Nothing machine-specific and no credential is in these files. A machine's own settings are in
`~/.config/hobsmith/local.toml`: the paths behind named references, and which sign-in each
ecosystem uses, by name.

## project.toml

```toml
[layout]
version = 1

[product]
name = "Demo"
model = "model"           # Syscribe model root, relative to the repository
id_prefix = "EX"

[references.standard]  # a folder outside the repository that agents may read
description = "The text of the standard"
# the path is set per machine in local.toml: [references] standard = "/path"

[drive]
outage_wait = "12h"      # ADR-SMT-031: how long to wait for a dead model server or a provider's limit

[owner]                   # ADR-SMT-028 §7: decisions kept for a person
reserved = []             # "plan.approve" and/or "adr.accept"; without this section both are kept.
# Not reserved: a plan whose plan review passes is approved by Hobsmith, and the ADRs that a
# reviewed result proposed are accepted when `hobsmith:merge` merges it. The model's
# .syscribe.toml must agree (no `ADR = ["accepted"]` in `[agents] human_only_status`), which
# `hobsmith check` verifies.
```

## components.toml

```toml
[environment.host]
requires = { syscribe = ">=0.66.0" }
setup = ""                # optional command run in the workspace before checks

[component.model]
paths = ["model/**"]
rigour = "standard"

[check.model-valid]
sort = "command"          # command | agent | person
component = "model"
run = "syscribe -m model validate"
environment = "host"
agent_may_run = true      # listed in the working agent's brief
reports = {}              # e.g. { tests = "junit", coverage = "lcov" }

[check.owner-review]
sort = "person"

[check.architecture-review]
sort = "agent"
profile = "claude-reviewer"
template = "templates/review.md"

[rigour.standard]
checks = ["model-valid"]
```

A command check passes on exit status 0 and fails otherwise. A component may add
`implements = "<qualified name>"` to link it to an architecture element in the model.

## kinds.toml

```toml
[kind.model-work]
description = "Write proposed decisions, requirements, architecture or plan items into the model"
writable = ["model/**"]
protected = ["hobsmith/**", "model/.syscribe.toml"]
gate = ["model-valid"]
entry = []                # named queries or { script = "path" }

[[kind.model-work.step]]
role = "author"
profile = "claude-architect"
template = "templates/model-work.md"
session = "fresh"

[kind.goal]               # a goal is planned, not driven directly
planner = "claude-architect"
template = "templates/plan.md"
# Optional: the planning graph (ADR-SMT-028 §6): nodes plan (the start, an agent that proposes),
# review and arbiter (judging agents), and the actions hobsmith:approve-plan, hobsmith:propose-plan
# and hobsmith:pause. Without it, the graph that `planner`, `template` and a `[kind.goal.review]`
# mean is walked; `hobsmith graph goal` prints it.

[gap.untested-requirement]
query = "requirement-without-testcase"
write = { kind = "test-spec" }    # ADR-SMT-035: also where, batch, items; write also name, body, writes
```

The kind of a work item is named in the model by the stereotype `Hobsmith::WorkItem`, tagged
value `kind` (for example `kind: model-work`, or `kind: goal`). `hobsmith init` adds the
stereotype's definition to the model. A work item whose kind is not defined here is refused.

Named queries available in layout version 1: `achieved-approved` (every requirement the item
achieves is approved) and `adrs-accepted` (every ADR the item names is accepted) for entry conditions;
`requirement-without-testcase`, `testcase-without-code` and `decision-without-work` for gap rules. Anything else is a script (ADR-SMT-020).

## profiles.toml

```toml
[containment.local]
network = ["127.0.0.1:8080"]   # the local model endpoint only
sandbox = "bwrap"

[containment.vendor]
network = "vendor"             # the ecosystem's own service
sandbox = "ecosystem"          # the agent's own sandbox, required (PI-SMT-001#Q1)

[ecosystem.opencode]
adapter = "opencode"
signin = "none"

[ecosystem.claude]
adapter = "claude-code"
signin = "claude-subscription" # a name; local.toml says what it is
program = "~/.local/bin/claude"  # optional: the program to start, a path or a name on PATH;
                               # without it `claude`, and for OpenCode ~/.opencode/bin/opencode
                               # or else `opencode`. `hobsmith check` reports one it cannot start.

[profile.opencode-qwen]
ecosystem = "opencode"
model = "llamacpp/qwen4-35b"
containment = "local"
context_budget = 120000        # tokens the brief and work may use
brief_share = 0.1
attempt_time = "20m"
silence = "5m"
attempts = 3

[profile.claude-architect]
ecosystem = "claude"
model = "opus"
containment = "vendor"
context_budget = 200000
brief_share = 0.1
attempt_time = "30m"
silence = "10m"
attempts = 2
```

A project can restrict a kind, a component or the whole product to `local` containment by
setting `containment = ["local"]` on it (PI-SMT-008#Q2).

## Brief templates

A template is Markdown with `{{name}}` placeholders, filled by Hobsmith in a fixed order so that
the same inputs give the same bytes (ADR-SMT-016). Placeholders in layout version 1:

| Placeholder | Filled with |
|---|---|
| `item_id`, `item_name`, `item_body` | the work item, from the model |
| `role` | the step's role |
| `model` | the model folder, relative to the workspace |
| `references` | the named references, with their paths on this machine |
| `kinds` | for a planning step: each task kind and its description |
| `max_items` | for a planning step: the most items one round may propose |
| `writable`, `protected` | the kind's paths |
| `checks` | the checks that judge the step, and the command of each the agent may run |
| `skills` | the skills Hobsmith chose for the step (`hobsmith/skills/*.md`, ADR-SMT-024); empty if none |
| `lessons` | a review brief only: the lessons the author proposed for skills, numbered |
| `digest` | empty on a first attempt; the failure digest on a retry (always last but one) |
| `result_path` | where the agent writes its result file |

## Example

The first product's `hobsmith/` folder is the first configuration in this
format: a `model-work` kind driven by Claude Code and a `code` kind driven by OpenCode on the
local model.

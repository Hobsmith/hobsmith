---
type: ADR
id: ADR-SMT-024
name: "Skills are Markdown files of the product, chosen by Sysmith for each step and given to every agent the same way"
status: accepted
---

## Context

An agent learns only from its brief (ADR-SMT-013). Driving the first product on 19 December 2026 showed
the same knowledge being found again on every item, or added by a person after the fact:

- Qwen broke off on large writes three times before a brief told it to write in small steps.
- Every file Qwen wrote lacked a final newline, which Clang refuses; the owner fixed 31 files by hand
  and then added a line to the code template.
- Agents spent many steps searching the text files of the standard for requirement ids.
- Each code item worked out the module layout again from ADR-EX-005 and ADR-EX-006.

Claude Code and OpenCode each have a skill system of their own. Using them would split one
product's know-how by tool, keep it out of the journal, and let the agent decide whether to read
it. The owner asked to define a skill file of Sysmith's instead.

## Decision

### 1. A skill is one Markdown file of the product

`sysmith/skills/<name>.md`, under the protected `sysmith/**`, so agents cannot change it. It has YAML
front matter and a body:

```markdown
---
name: bsw-module                  # equals the file name
description: How a module of the stack is laid out, built and tested   # one line
for:                              # when Sysmith gives it; any match is enough
  kinds: [code]                   # task kinds whose steps get it
  roles: []                       # roles (ADR-SMT-021) whose answers get it
  paths: ["stack/modules/**"]     # items whose write scope (ADR-SMT-022) meets these paths
when:                             # optional: facts of the walk that must also match (ADR-SMT-029)
  verdict: revise
load: full                        # full: its text is in the brief; listed: only its name, description and path
sources: [ADR-EX-005, ADR-EX-006] # model elements it condenses
---

## Use when
## Steps
## Check before finishing
## Lessons
```

- **The body says how, not what.** Decisions stay in the model; a skill condenses them into steps and
  points to them by id. When it and the model disagree, the model wins.
- **The four sections are a convention, not a rule.** `Lessons` holds one line for each thing learned
  the hard way, with the item it came from: `- (PI-EX-010) End every file with a newline; Clang
  refuses one without.`

### 2. Sysmith chooses the skills and puts them in the brief

- For each step, Sysmith takes the skills whose `for` matches the item's kind, the asking role or the
  item's write scope, and whose `when`, if any, matches the facts of the walk (ADR-SMT-029), in name
  order, together with the skills a variant of the node names.
- `load: full` skills are written into the brief through the placeholder `{{skills}}`. `listed`
  skills appear there by name, description and path, and are copied into the workspace under
  `.sysmith/skills/`, which is never committed, for the agent to read when it needs them.
- Skills count against the brief's share of the context (`brief_share` of the profile). When the
  full skills do not fit, Sysmith lists the rest instead of writing them out, and says so in its
  output.
- **The brief's version covers its skills.** The version recorded with each attempt (ADR-SMT-013)
  is computed over the template and the text of every skill given, so the journal shows which
  skills an attempt had.
- Claude and OpenCode get the same text. Neither tool's own skill system is used.

### 3. Lessons are proposed by agents and judged by the reviewer

- A result may hold `lessons`: `[{"skill": "bsw-module", "text": "..."}]`.
- The reviewer of the kind (ADR-SMT-025) judges each lesson with the result: the review file lists it
  under `lessons` as `keep` or `drop`, with a reason. Sysmith appends the kept ones to the skill's
  `Lessons` section, with the item's id, in the commit of record. They reach later briefs when the
  result is merged, by the `passed` handler or by a person (ADR-SMT-028). A lesson for a skill that
  does not exist is listed in the commit message instead.
- A person can add, change or remove a skill or a lesson at any time, as any file of the product.

### 4. Sysmith checks skills

`sysmith check` reports a skill whose front matter does not parse, whose `name` is not its file
name, or whose `for` names a kind or role that does not exist, and a template of a kind with skills
that lacks `{{skills}}`. It warns when a skill's `sources` were changed after the skill was last
changed, as found in git.

### 5. Sysmith ships three skills of its own

`sysmith init` adds, and never overwrites, `syscribe-model.md` (how to read the model and cite
elements), `result-file.md` (how to finish an attempt) and `small-steps.md` (write large files in
parts, end each file with a newline). From then on they belong to the product.

## Alternatives considered

- **Use Claude Code skills and OpenCode agents.** Rejected: two copies of the same know-how, not in
  the journal, and loaded at the agent's discretion.
- **Put the know-how in the templates.** Rejected: templates belong to a kind, while know-how is about
  a part of the product, such as the stack's modules, and is needed by several kinds and roles.
- **Store skills in the model.** Rejected for now: skills are instructions to agents, not part of the
  product's design, and the model is what agents are told to treat as the source of truth.
- **Let agents edit skills directly.** Rejected: an agent's lesson is a claim like any other result,
  and is judged by the reviewer before it reaches later briefs.

## Consequences

- A lesson learned on one item reaches every later item it applies to, once its result is merged.
- Briefs grow; the context budget limits how much, and `listed` keeps rarely needed skills out.
- A stale skill can mislead; `sources` and the warning of `sysmith check` make that visible.

## Accepted

Accepted by the owner on 20 December 2026, together with ADR-SMT-024, 026, 027, 028 and 029, to be built in PI-SMT-064.

Built on 20 December 2026. Where the text above left room: a skill's text is put into the brief as it is
(its `{{#when}}` sections are decided by the walk's facts, its placeholders are not filled in); `{{skills}}`
is available to every template, and `sysmith check` warns of a kind's template that lacks it when a skill
is meant for that kind. The reviewer's `lessons` are numbered in the review brief (`{{lessons}}`) and judged
by number. A lesson reaches its skill in the commit of record, made by the land action after the review, so
it reaches `main` with the merge; a result held for a person takes its lessons to the branch only.

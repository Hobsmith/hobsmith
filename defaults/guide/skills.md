# Skills

A skill is a Markdown file of know-how that Hobsmith puts in the briefs it applies to, so the same
lesson is not learned again by each item. It is a file of the product: `hobsmith/skills/<name>.md`.
The folder is protected, so agents cannot change it; an agent's lesson is a *proposal* judged by the
reviewer.

## The file

```markdown
---
name: bsw-module                  # equals the file name
description: How a module of the stack is laid out, built and tested   # one line (quote it if it holds a colon)
for:                              # when Hobsmith gives it; any one match is enough
  kinds: [code]                   # steps of these kinds; "*" means every kind
  roles: []                       # steps whose node has one of these roles, and answers of these roles
  authors: []                     # as `roles`, for those who write with it: they do not get `## Judge by`
  judges: []                      # as `roles`, for those who judge by it: they do not get `## Steps`
  paths: ["stack/modules/**"]     # items whose write scope meets these paths
when:                             # optional: facts of the walk that must also match
  verdict: revise
load: full                        # full: the text is in the brief; listed: only its name and description
sources: [ADR-TL-005, ADR-TL-006] # model elements it condenses
check: module-layout              # optional: a check of components.toml for what is made with it
---

## Use when
## Steps
## Check before finishing
## Lessons
- (PI-TL-010) End every file with a newline; Clang refuses one without.
```

- The body says **how**, not what. Decisions stay in the model; the skill condenses them into steps
  and points to them by id. Where a skill and the model disagree, the model wins.
- The sections are a convention, but for `## Judge by` (see below). `## Lessons` is where Hobsmith appends.
- A skill may hold `{{#when ...}}` sections, parts (`{{> name}}`) and what the project says of itself (`{{facts.test}}`); see the
  `content` topic. Other placeholders, such as `{{model}}`, are **not** filled in inside a skill: write the words.

## How Hobsmith uses skills

- For each agent step Hobsmith takes the skills whose `for` matches the item's kind, the asking role or
  the item's write scope, whose `when` matches the walk's facts, and those a variant names, in name order.
- A `full` skill is written into the brief where the template has `{{skills}}`. A `listed` skill, or
  one that does not fit in the brief's budget (half of the profile's `context_budget` × `brief_share`),
  is listed by name and description and copied to `.hobsmith/skills/` in the workspace for the agent to read.
  A template with no `{{skills}}` never shows its skills; `hobsmith check` warns.
- The brief's recorded version covers the skills given, and the journal records their names.

## One skill, two readers

What an author does and what a reviewer looks for are often one rule in two forms. Written into two skills, one of them is forgotten, and the
author is sent back for something nobody had told it. So a skill may have both:

```markdown
## What a page must have       <- any other heading: both get it
## Steps                      <- only who writes
## Judge by                   <- only who judges
```

Put the rule itself under a heading of its own, so that the author knows by what its work is judged. A step that changes files writes; one with
`changes = false`, and every review, judges; `authors` and `judges` in the head overrule that for a role. In a skill without `## Judge by`
everybody gets everything. `hobsmith brief <item> <step>` shows what a step gets.

## A skill brings its check

What a script can decide is better computed than asked for. With `check: <name>` in the head, a command check of `components.toml` belongs to the groups (`all`, `any`)
of every item whose author got the skill: it has to pass there, on the clean copy before publishing and at the merge, and the author's
brief names it. A workflow without a group runs no such check.

## What it is worth

`hobsmith skills` counts, from the journal: how often each skill was given to authors and to judges, how many results were made with it, and how many of
them had to be done again; for each lesson the same since it stands there; which skills were never given; and the variants of a step side by side.
It names no cause: a skill for hard work goes with more work done again, and fewer than 10 results say nothing. Take out what is never given, and look
at a lesson that changes nothing.

## Lessons

An author's result may carry `lessons`. The reviewer of the kind sees them numbered (`{{lessons}}`) and
marks each `keep` or `drop` in its review. When the result is merged, Hobsmith appends the kept ones to
their skill's `Lessons` section as `- (<item id>) <text>`, in the commit of record. A lesson for a
skill that does not exist is listed in the commit message instead.

## What `hobsmith check` says about skills

A skill that does not parse, whose `name` is not its file name, whose `for` names an unknown kind,
role or bad glob, whose `for` is empty, or whose `when` or sections name an unknown fact; a template of a
kind with skills that lacks `{{skills}}`; a variant naming a skill that does not exist; and a warning
when a skill's `sources` changed in git after the skill did.

## What makes a good skill

Short, concrete, checkable steps; the check an agent should run before it finishes; one line for each
lesson, with the item it came from. A skill the product only needs for one kind of step is `for` that kind;
a rarely needed one is `load: listed`. Start with two or three skills from mistakes you have already seen.
`hobsmith init` writes `syscribe-model.md`, `result-file.md` and `small-steps.md` to start from.

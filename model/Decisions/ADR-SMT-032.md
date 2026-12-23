---
type: ADR
id: ADR-SMT-032
name: "Sysmith teaches itself: `sysmith guide` prints a manual an LLM can learn, built from the code and the shipped defaults, and checked against them"
status: accepted
---

## Context

The owner asked (20 December 2026) that Sysmith generate full instructions an LLM can learn: the
whole tool, the syntax of every file, the CLI, enough to help a person set up a product's
configuration.

Today the knowledge is spread over 32 ADRs, one format document that still shows the older step
form, the `--help` of each command and the comments of the shipped defaults. A person setting up a
product, or an agent helping one, must read all of it, and nothing says which parts are current.
A hand-written manual would go out of date the first time a setting is added.

## Decision

### 1. One command: `sysmith guide`

| Command | Prints |
|---|---|
| `sysmith guide` | the list of topics, one line each, and how to load them |
| `sysmith guide <topic>` | one topic as Markdown |
| `sysmith guide all` | the whole manual, in reading order, for an LLM's context |
| `sysmith guide --out <dir>` | the manual as files: one for each topic, `sysmith-manual.md`, and `SKILL.md`, a skill for Claude Code (front matter, an index, and the instruction to run `sysmith guide <topic>`) |

It needs no product and no network. The text is in the binary, so it is the manual of this version.

### 2. The topics

`overview` (what Sysmith is, its concepts and lifecycle, where everything lives), `files` (every
configuration file with its keys), `workflows` (the graph: nodes, verdicts, edges, limits, actions,
planning graphs), `content` (what an agent sees: facts, selectors, variants, fragments, sections,
outputs, placeholders), `skills`, `operating` (running, watching, owner decisions, outages, what to do
when something stops), `setup` (a procedure for an LLM that helps a person configure a product, with
the questions to ask and the mistakes to avoid), `cli` (every command and option), `reference`
(actions, facts, verdicts, events, decisions) and `examples` (the shipped default files, in full).

### 3. Generated where the code knows, written where it does not

- `cli` is generated from the command definitions, so it is the real set of commands and options.
- `reference` is generated from the constants the code checks configurations against (the actions, the
  facts a selector may name, the reserved verdicts, the decisions an owner may reserve).
- `examples` is the default files `sysmith init` writes, embedded.
- The other topics are written by hand, as Markdown files of Sysmith's source, and use one voice: exact
  syntax in TOML blocks, then what it means, then what goes wrong.

### 4. The manual is tested against the code

A test fails when the manual and the code disagree:

- every action, fact, reserved verdict and owner decision the code knows appears in the manual;
- every placeholder a brief may use (found in the source) appears in it;
- every configuration key of the structs appears in it;
- every `toml` block of the manual parses, and a block marked `# check: kinds`, `profiles`,
  `components` or `project` is read by Sysmith's own parser as that file.

Adding a setting without documenting it therefore breaks the build.

### 5. The setup topic is a procedure, not a reference

It tells an LLM to ask the person what the product is, what models and tools they have and what they
want decided without them; to run `sysmith init`, then edit one file at a time and run `sysmith check`
after each edit until it passes; to start with the default graph and change it only for a reason; to
never accept an ADR, approve a plan or touch the person's credentials for them unless they have
delegated it; and to finish with a run on one small item.

## Alternatives considered

- **A hand-written manual only.** Rejected: it drifts, and nothing would notice.
- **A generated schema (JSON Schema) of the configuration.** Useful to an editor, but an LLM learns
  meaning, not only shape; the manual may carry a schema later.
- **Use each tool's own skill or help system only.** Rejected for the same reason as in ADR-SMT-024:
  one text, in the binary, for every LLM and every person; `SKILL.md` only points at it.
- **Put the manual in the model.** Rejected: a product's machine may not have Sysmith's model, and the
  manual must match the binary in use.

## Consequences

- A person can run one command and paste the result into any LLM, and the LLM knows the current tool.
- Every setting change carries its documentation or fails a test.
- The manual grows with the tool; `guide <topic>` and the topic files keep a single load small.

## Built (20 December 2026)

Built as decided: `src/guide.rs`, `sysmith guide`, seven written topics in `defaults/guide/`, three generated
topics, and the tests of section 4. The manual was tried on a separate agent that had only `sysmith guide`: it
configured a new product to a clean `sysmith check` in under two minutes of work, and its report led to two
changes of the tool and several of the manual:

- `sysmith check` now verifies every tool an environment lists in `requires` (it ran `--version` for `syscribe`
  and `git` only, so the manual's claim was false).
- A skill's `for.kinds` and `for.roles` accept `"*"` (every kind or role); the shipped `result-file` and
  `small-steps` use it, so a kind a product adds later gets them.
- The manual gained a complete `code` kind (the shipped graph renamed, parsed by Sysmith's own parser in a
  test), a work item example, and the points the agent found missing: a gate must pass on the starting state,
  how to add a second ecosystem and containment, what `[owner] reserved` does with and without
  `human_only_status`, the existing `local.toml`.

## Accepted

Accepted by the owner on 20 December 2026, after it was built.

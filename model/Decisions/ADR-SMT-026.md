---
type: ADR
id: ADR-SMT-026
name: "The default workflow sends an item that keeps failing to a script, then a planning agent, which may split it"
status: accepted
---

## Context

Driving the first product on 19 and 20 December 2026, the planner (Claude Opus) wrote items it could do
in one attempt itself, but the author (Qwen on one local slot, about 100 tokens a second, 40 minutes
an attempt) could not. PI-EX-048, the host port of Os, took fourteen attempts over about nine hours.
Three attempts spent their whole time on experiments outside the repository. It passed only after the
owner split it in three and wrote the traps into the text. Each failed attempt costs 40 minutes of the
only model slot.

Under ADR-SMT-028, Sysmith does not judge an item's size or decide to split it; nodes of the product's
workflow graph do. This ADR is the default path that `sysmith init` writes for it.

## Decision

1. **The default graph of a code kind has a `failing` path.** `sysmith init` writes the author node
   with `limit = { visits = 4, on = "failing" }` (ADR-SMT-028). The `failing` node is a command that
   decides the clear cases (`go_on` when the failures were the infrastructure's), and defers the rest
   to a `split` node: a planning agent whose brief holds the item, the refusals and review findings of
   the failed attempts, and the files of the last kept attempt.
2. **The split node's verdicts** are `split` (the item's narrowed text and new items that wait on it
   with `blockedBy`, applied by `sysmith:replan`), `change` (the item's new text, for a missing
   instruction or a trap the attempts fell into, then back to the author), `drop` and `owner`.
3. **A product may put a plan review node** after the split node, as for any plan (ADR-SMT-025).
4. **What the author can do is text, not a rule.** A profile may set `notes`, a free text that
   templates can include with `{{author_notes}}`, such as "about 300 lines of new code per attempt;
   a new module and a new build mechanism do not fit one item". The planning and split templates
   include it; Sysmith does not read it.

## Alternatives considered

- **Sysmith decides when and how to split.** Rejected under ADR-SMT-028.
- **A larger attempt time.** It does not help an item whose difficulty is not time.
- **Leave splitting to the owner.** It worked, but the factory waited for the owner each time.

## Consequences

- Items that keep failing get smaller without a person, and their history shows who split them.
- An agent decider costs a Claude request; it replaces further 40-minute attempts.
- The quality of a split depends on the template and the planner; the review is the check.

## Accepted

Accepted by the owner on 20 December 2026, together with ADR-SMT-024, 026, 027, 028 and 029, to be built in PI-SMT-064.

---
type: ADR
id: ADR-SMT-047
name: "A result has everything its item asks for before anyone judges it"
status: accepted
---

## Context

Of the 91 blocking findings that the reviews of the first product made until 22 December 2026, 34 say that something asked for is not there: a
file, a test, a link. Some of them count the same gap in two rounds. A review takes twenty minutes or more of the one local model, and a
script can see most of this. ADR-SMT-038 already asks the author for evidence of every criterion; it cannot see a file nobody mentions.

## Decision

- **A work item says what its result `makes`**: paths or patterns of files that the result adds or changes, and ids that its files name. The
  planner writes it, and so does a split.
- **A kind says what every new element needs** (`complete`): a test case that verifies a new requirement, an element that satisfies it.
- **Sysmith looks for all of it when the author has finished**, in the step that checks the answers to the criteria. What is missing goes back
  to the same session. The try does not count towards the limit.
- **The author may leave something out** by naming it in its result file with a reason (`left_out`). The reviewer reads the reason. After two
  such returns the result goes on, and the reviewer is told what is missing.

## Alternatives considered

- **Read it out of the item's text.** Prose names files it does not ask for; every false alarm costs a session.
- **Refuse a result for good.** A plan can be wrong, and nobody but a person could then go on.

## Consequences

- Items planned before this have no `makes`; for them only `complete` holds.
- It sees that a file is there and was changed, not that it is any good.
- The `WorkItem` definition of a product made before this needs the new feature `makes` (`sysmith init` writes it for new ones).

## Accepted

Accepted by the owner on 22 December 2026, after it was built.

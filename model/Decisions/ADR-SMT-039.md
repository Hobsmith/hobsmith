---
type: ADR
id: ADR-SMT-039
name: "A result is checked together with what was merged meanwhile before the product's branch gets it"
status: accepted
---

## Context

A result is checked and reviewed on the commit its item started from. When the product's branch moved meanwhile and git merged
the two cleanly, nothing was run again. Two results that are each right can break each other: one renames what the other
calls. The branch is then broken, and the next item is blamed or finds its checks failing already. The more items run at
once, the more often this happens. Gas Town, a tool compared on 22 December 2026, runs its gates on the merged stack.

## Decision

- If the branch moved since the result's checks in more than Sysmith's own bookkeeping (the plan's items and the factory's
  configuration), the merge is made in a workspace, and every check of the graph's groups runs on it. A check whose
  component neither side changed is skipped, and one that fails on the moved branch without the result does not count
  against it.
- When they pass, the product's branch is moved to that merge commit: it gets exactly what was checked. The checks run
  without holding the lock of the checkout. If the branch moved again meanwhile the merge is made anew, at most three times;
  then the result is held.
- When they fail, the result goes back to its author on top of the moved branch, as one that conflicts does
  (ADR-SMT-034 §5), with the output of the checks; it is then checked and reviewed again. The two causes share one limit of two
  rounds.
- **The review is not repeated when the checks pass.** The result is what was reviewed; what changed is beside it.
- The same holds for `sysmith accept` and for a held merge that is tried again. A held result that was refused is tried again
  only when the product's branch has changed, so its checks do not run on every pass.

## Alternatives considered

- **Check the branch after the merge and undo it.** The branch would be broken for the length of the checks, and items start from it.
- **A queue that tests several results at once and halves it on a failure**, as Gas Town has. Worth it when many results wait;
  here one or two do.
- **Always run them.** When nothing moved, the result's own checks said the same.

## Consequences

- A merge onto a moved branch takes as long as the checks: about half a minute on the first product.
- A daily check of the whole branch (ADR-SMT-036) stays useful: a check may depend on time or on the machine.

## Built

Built with tests of two results that are each right and fail together, where the branch never holds the broken state and the
author mends it, and of two that go together. Not yet seen on a product.

## Accepted

Accepted by the owner on 22 December 2026, after it was built and explained.

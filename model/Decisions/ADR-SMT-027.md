---
type: ADR
id: ADR-SMT-027
name: "A reviewer may propose a check; a check shows that it tested something"
status: accepted
---

## Context

In the first product, the reviewer (ADR-SMT-025) found defects that every gate check had passed:

- One module was not in the build, so its tests never ran and the stack tests passed.
- The undefined-behaviour sanitizer printed its errors and let the test exit 0.
- The import test on the standard's real file skipped itself and passed when the file's path was not set.

Each time the owner turned the finding into a check, and that kind of defect did not come back. A
finding left as a finding comes back: Qwen left the Os module out of the build twice after being told,
and only the check caught it.

Under ADR-SMT-028, Sysmith does not decide which findings deserve a check; the review node does.

## Decision

1. **A finding may carry a check proposal.** The review file's finding may have `"propose_check"`:
   what a command should find in any result, not only this one. Sysmith does not judge it. It adds a
   work item of the kind named in `[review] checks_kind` (for the first product, a kind that may write
   `sysmith/checks/**`), with the finding and the item it came from, unless an open item already holds
   a proposal from the same finding text. That item is planned, written, checked and reviewed as any
   other.
2. **A check shows that it tested something.** This applies to every command node (ADR-SMT-028). A check in `components.toml` may set `expect`, a
   pattern its output must match, such as `out of [1-9]` for a test count above zero. A check that
   exits 0 without matching it fails with "the check tested nothing". `sysmith check` warns about a
   gate check without `expect`. This is a mechanical rule, as ADR-SMT-028 allows.

## Alternatives considered

- **Count repeated findings in Sysmith and propose a check after two.** Rejected under ADR-SMT-028.
- **Let the reviewer write the check.** The reviewer makes no changes (ADR-SMT-025); a check is code
  and goes through the same path as other work.

## Consequences

- The gates grow from what reviewers find, and review rounds go to new kinds of defect.
- A product needs a kind that may write its checks.
- `expect` patterns are specific to the product's tools and need care when their output changes.

## Accepted

Accepted by the owner on 20 December 2026, together with ADR-SMT-024, 026, 027, 028 and 029, to be built in PI-SMT-064.

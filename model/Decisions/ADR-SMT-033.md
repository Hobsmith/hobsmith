---
type: ADR
id: ADR-SMT-033
name: "A held merge is tried again on each drive pass, so a result that passed is not left waiting for a merge that would now go through"
status: accepted
---

## Context

When the workflow's `sysmith:merge` action cannot merge a passed result into the product's branch,
the result stays on its branch and the item is held for the owner. The merge is tried once, when
the item's run reaches the action. Nothing tries it again: a held item is listed as waiting on a
person, and the drive does not run a finished item again. So a merge that failed because the
branch had moved (another item merged meanwhile) stays failed until someone merges by hand.

On 20 December 2026 PI-EX-143 passed its review and was held this way. Its merge conflicted with
PI-EX-144, which merged before it, and the drive did not try again. The conflict was gone a short
while later: the same branch merged cleanly into the moved main.

## Decision

### 1. A passed result whose merge failed is tried again

On each pass of the drive, before the actions are decided, Sysmith tries again each result branch
(`sysmith/<item>`) that:

- is not an ancestor of the product's branch yet,
- belongs to an item that is not `done`, and
- whose commit of record says `Sysmith-Review: pass` or `Sysmith-Review: arbitrated`. These are
  the results the workflow would have merged; a disputed, owner or unreviewed result is never
  merged by a retry.

The retry is the merge the land action makes (ADR-SMT-028): the product's checkout must be clean,
and the merge is undone on a conflict. Nothing is forced.

### 2. What a successful retry does

When the merge goes through, the item's evidence is set and it is marked done, as for a branch
merged by hand (the existing `record_merged`). The ADRs the result proposed are accepted when the
owner does not reserve `adr.accept`, as the land action does.

### 3. What a failed retry does

Nothing changes: the branch stays, the item stays held, and the drive tries again on the next
pass. The drive reports a failed retry once for each branch and commit (an event `merge_retry` with
the reason), not on every pass, so the stream does not fill with the same conflict.

## What is not decided here

- The follow-up item for the open findings of the review (`follow_up_findings`) is still made only
  by the land action that merged the result. A retry does not make it; it needs the findings the
  review held, which the commit of record does not keep in a form the retry can read. The owner
  can file it from the review text, as today.
- A conflict that persists is not resolved by Sysmith. It stays held, and the owner decides.

## Alternatives considered

- **Rebase the result onto the moved branch and merge it.** This changes the commit that passed its
  review and its checks. A merge keeps the reviewed commit intact, so the rebase is refused.
- **Re-run the item's land node.** The item is not run again once it has passed; that would spend
  an attempt and the author's work to repeat a merge.
- **Leave it to the owner.** This is the behaviour the owner asked to remove: everything runs on
  its own unless there is a problem, and a merge that now goes through is not a problem.

## Consequences

- A held merge clears itself once the conflict is gone, as the owner would have cleared it.
- The drive makes one merge attempt per held branch per pass. Each attempt is a git merge in the
  product's checkout, which is cheap; the checkout must be clean, so it waits while another item
  is merging.

## Built

Built with the tests of section 1 and 3: a passed review is recognised by its commit of record, a
held merge goes through in a repository whose main moved on another file, and a conflict is undone
and leaves the checkout clean. Proposed for the owner to accept.

## Accepted

Accepted by the owner on 20 December 2026, after it was built.

## Amended

26 December 2026 (PI-SMT-125): the condition of section 1 is checked as it was meant. The workflow writes `Hobsmith-Merge: asked` in the
commit of record when it reaches `hobsmith:merge`, and a retry takes only such a commit. A result that ended in `hobsmith:hold` waits for
the owner, whatever its review said.

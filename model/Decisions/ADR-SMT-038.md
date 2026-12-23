---
type: ADR
id: ADR-SMT-038
name: "An item lists its acceptance criteria, its author answers each with evidence, and nobody judges a result before that"
status: accepted
amendments:
  - date: 2026-12-22
    by: claude
    reason: The criteria are kept in Syscribe's field `acceptance`, and the evidence names the criterion it proves (its issue 624); a criterion that is not met or withdrawn is settled with a reason. Approved by the owner.
    ref: PI-SMT-083#Q1
    kind: scope-change
---

## Context

An item says in prose what it is to produce, and its author answers with a summary. The reviewer has to work out what was
asked and look for each part. On the first product a part that was left out was found by a review at best: six required test
cases of PI-EX-525 did not exist. An item was marked done with the merge commit as its only evidence, which shows that
something was merged and not that it is what was asked. Some agents also ended without a result file, and their work was
reviewed without a word on it (PI-SMT-062).

Syscribe checks the evidence of a planning item (an element, a file, a commit), and has no criteria (syscribe#624).

## Decision

- **Criteria.** An item may have a list of criteria in Syscribe's field `acceptance`. Agents read it at the end of the item's
  text, under `Acceptance:` as `- A1: ...`. (Amended on 22 December 2026: at first the list stood in the text.) A planner, a scout and a split must give
  one, and a plan with an item that has none is refused. Gap rules, tasks and follow-ups write one that fits the case, or the
  one the configuration gives. A person may write one in any item.
- **Answers.** The author's result file answers each criterion: met, with evidence, or not met, with the reason. Evidence is a
  file or a model element, and has to exist.
- **Sent back first.** A result without a readable result file, or with a criterion left out, met without evidence that
  exists, or not met without a reason, gets the verdict `incomplete` and goes back to its author before any check or review;
  in the same session where the adapter keeps them (ADR-SMT-037). At most twice in a row, then it is judged as it is. It
  does not count as a visit, since the work is not tried again.
- **Review.** The reviewer gets every criterion with its answer, is told to judge each for itself, and that one that does not
  hold is a blocking finding that names it.
- **Record.** The commit of record keeps the answers. When the item is done, the evidence is written on it beside the commit,
  as far as it still exists, each piece with the criteria it proves. Where nothing of it is there any more, the commit stands
  for it. A criterion that the author did not meet, and the review let pass, gets the author's reason as a waiver, since
  Syscribe asks that every criterion of a done item is met or waived.
- **A new text.** When the workflow rewrites or splits an item, a criterion with the same words keeps its id, a new one gets a new
  id, and one that is gone is withdrawn: it stays, with a waiver that says so. Syscribe lets no agent remove or reword one.
- An item without a list is treated as before.

## Alternatives considered

- **Sysmith runs a command given as evidence.** An author could give one that always succeeds. The kind's checks are the
  product's own.
- **`syscribe done` before an item is marked done.** What it checks beyond the evidence (open questions, blockers) would hold
  finished work back, and the rest is refused by Syscribe already when the status is set.
- **An unmet criterion stops the merge.** Whether it matters is the reviewer's judgement.

## Consequences

- An answer can be wrong: the evidence exists and does not show it. That is for the reviewer, who now knows where to look.
- A product's own templates need the new field in what a planner and a scout write; without it their plans are refused, with
  the reason, and tried again.

## Built

Built with a test in which an author gives no result file, then leaves a criterion out and names a file that does not exist,
and is asked both times in its own session; the reviewer sees the answers, and the item ends with its evidence. Not yet seen
with a real model.

## Accepted

Accepted by the owner on 22 December 2026, after it was built and explained.

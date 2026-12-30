---
type: ADR
id: ADR-SMT-054
name: "Work that comes closer goes on by itself, the planner has a turn beside small items, and reviews ask what happens on a wrong call"
status: proposed
---

## Context

The first product ran for 40 hours on 28 to 30 December 2026. Its journal shows where time went that brought nothing:

- Two items stopped for a person at the end of their budget, with one small correction left. Their reviews had found 3, 2 and 1, and 5 and 2 blocking
  findings; both passed at the next review. Of the 53 attempts counted against a limit of 6, 41 were short comparisons with a specification,
  which were never meant to count.
- The planner of the goal had not run since 21 December. It has a turn only when no item of the goal is open (rolling planning), and
  reviews, gap rules, tasks and the scout keep adding small items. So nobody planned the parts that were missing altogether, and when the
  last open items waited for a person everything stood still, once for two and a half hours.
- A person who read three sets of requirements after their reviews had passed found nine gaps. Most were of one sort: what happens on a wrong,
  missing, early or unsupported call.

The owner on 30 December 2026, after a list of five improvements of which these were recommended: "Yes let's make the improvements".

## Decision

1. **A budget that knows progress.** The attempts of an item's authors count, and the time of authors and judges; comparisons with sources
   count for nothing. When the budget is used up and the latest review had fewer blocking findings than the one before, the item goes on
   without a question, up to twice the budget. In all other cases a person is asked, as before (ADR-SMT-023).
2. **The planner has a turn beside open items that bring the goal no further**: those that tidy up (follow-ups of reviews, items of gap rules,
   of tasks and of the scout), and those that wait for a person, by themselves or through what they wait on. While small items are open it is
   asked again after three more items are done; when all that is open waits for a person, after one. It may propose nothing. Items of the
   scout say so in their text.
3. **The planner looks for the biggest gap first.** It compares the goal and the accepted decisions with the product, and lists what is missing
   with its proposal. The review of the plan judges that list too.
4. **Authors of requirements and designs, and every review, ask of each call, input and value** what happens when it is wrong or missing, too early or
   late, or not supported.
5. A list in a proposal that holds one text in place of a list is read as a list of one. A plan was refused for that alone.

## Alternatives considered

- **A larger budget.** Rejected: an item that goes round in circles would cost more before anybody hears of it.
- **The planner after every so many items, whatever is open.** Rejected: it would plan on beside a full plan.
- **Follow-ups with a low priority and no change to planning.** Not enough: the goal would still have open items, and the planner no turn.

## Consequences

- An item can cost twice its budget before a person is asked.
- A project with its own texts gets decisions 3 and 4 when it takes over the new wording of `plan.md`, `review-plan.md`, `review.md` and
  `model-work.md`. Decisions 1, 2 and 5 need nothing.
- REQ-SMT-032#drive says that a goal is planned again "when the goal has no open item left". With decision 2 it has to read: "and plan again when
  the goal has no open item left that brings it further". The owner has not been asked yet; the requirement keeps its words until then.

---
type: ADR
id: ADR-SMT-035
name: "Work nobody asked for: gap rules are applied before a goal is planned, a scout proposes what no query sees, and the most pressing work goes first"
status: accepted
amendments:
  - date: 2026-12-22
    by: claude
    reason: Priorities are kept and worked out by Syscribe (its issue 622), in its field `priority`, and no longer by Sysmith in the work-item mark; `normal` is now `medium`. Approved by the owner.
    ref: PI-SMT-083#Q1
    kind: scope-change
---

## Context

New work comes from the planner, from the open findings of reviews, and from splitting an item. The planner is
asked only when a goal has no open item, and it plans towards the goal. Nothing looks for what was missed.
ADR-SMT-012 decided on gap rules, and the owner that their work starts at once (PI-SMT-021), but Sysmith only read
them. On 22 December 2026 the owner asked for the rules and for a scouting agent.

Measured on the first product that day: no requirement lacked a test case; nine test cases were named by no file outside
the model, of which four are unit tests that can be written now and five need the whole device; two accepted
decisions were named by no work item, and both turned out to be carried out in the model. So a query needs a
filter, and "is this decision carried out" needs judgement.

## Decision

### 1. Gap rules

A rule in `kinds.toml` has a query (one of three that Sysmith knows, or a script of the product's), a filter on
front matter (`where`), and the item to write (`write`). They are applied when a goal is due for planning, before
its planner. If they write something, the planner's turn comes after that is done.

- With `every`, a rule is also applied after that many finished items of the goal, beside its open ones. Finished
  items are counted, and not hours: a gap appears when something changes.
- One item closes up to `batch` gaps, and a rule has at most `items` open items at a time.
- A gap that an open item names is left alone. A gap whose item is done is reported and not written again, so a
  rule cannot repeat itself.
- Each item says which rule wrote it, for which goal, and at which revision of the model.
- They start at once, as the owner decided. This replaces `per` of ADR-SMT-004's sketch, which no code used.

### 2. The scout

A planned kind may have a scout: an agent that looks, after every so many finished items of the goal, for work the
plan misses. A scouting is a planning round with the scout in the planner's place. So its proposals get the same
checks, review, arbiter and approval, and the owner's `plan.approve` reservation holds for them.

- It may propose at most `max_items` items (3 unless set), and may propose nothing.
- Its brief asks for evidence, with the place, for every item, and gives it the existing items and what the three
  queries find.
- The review is told that a scout proposed the items, and to refuse one whose problem is not real.
- It runs beside open items, unlike the planner. How many items were done at the last scouting is kept in the state
  folder; it is noted also when a scouting fails, so a scout that cannot work does not hold up the rest.

### 3. Priority

Items were taken in the order of their ids, so a new item went last however much it mattered. A work item may have a
`priority`: `low`, `medium`, `high` or `urgent`. It is Syscribe's field of that name. (Amended on 22 December 2026: at first Sysmith
kept it in the work-item mark, with `normal` for `medium`, since Syscribe had none.)

- The most pressing item that is ready starts next; within one priority the model's order holds. A priority never
  starts an item before what it waits for.
- What a pressing item waits for is as pressing as it is, through every step of the chain. Syscribe computes
  this when it offers the items; it is not written into the model. An open step of a pressing goal is as pressing as the goal.
- For an `urgent` item that has no free place, a running item makes way after its current step (ADR-SMT-034 makes
  that safe) and goes on later. A planning round does not make way, and an urgent item does not displace another.
- The owner sets it with `sysmith priority`, also while a drive runs, or a gap rule of theirs does. A planner or
  a scout may propose `low` and `high`, with a reason that the review checks, and not `urgent`.
- Scouting waits while a high item can start. A follow-up of a review does not inherit the priority.

## Alternatives considered

- **A number.** It invites endless ranking, and nobody can say what 37 means.
- **Stopping the running agent at once for urgent work.** It saves at most one session's rest and costs its
  unwritten thought.

- **Apply gap rules all the time.** They would write tests for modules the plan has not come to.
- **The scout only hints to the planner.** The planner is asked too rarely, and would have to weigh two jobs.
- **The scout writes items without a review.** An agent asked to find something finds something.

## Consequences

- A scouting costs one or two agent sessions. On one local model nothing else runs meanwhile.
- A wrong gap (a test that exists and does not name its test case) costs an item that only adds the name.

## Built

Built with unit tests of the queries, and in `tests/drive.rs` a drive in which a scout's item is approved and
done, a gap rule's item is written once and closes its gap, only then the planner is asked, a rule with
`every` writes beside open items, and an urgent item displaces a running one, which then goes on without repeating its
work. Not yet tried
with a real model.

## Accepted

Accepted by the owner on 22 December 2026, after it was built.

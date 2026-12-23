---
type: ADR
id: ADR-SMT-041
name: "The reviewer is tried on merged results with a planted fault, to know how far its pass can be trusted"
status: accepted
---

## Context

A result whose review passes is merged without a person. How many faults the reviewer lets through is not known: the only sign
is an item that later mends one. In a study of judges of agents' work, one of the author's own family accepted 47% of wrong
results and one of another family 43% (arXiv 2612.10099); others found judges led by what they are told (arXiv 2611.05662,
2608.16003). The first product's reviewer is the author's own model.

## Decision

- **A trial** takes a result that was merged and plants one fault in what it added: a comparison turned, a number off by one, a
  statement or a table row left out, a "shall not" made "shall". Tests and comments are left alone. A fault that the kind's checks notice is
  put aside, since it would never reach the reviewer; one that gets past them is judged. Every third trial has no fault.
- **The kind's own reviewer** judges it, with its brief, its profile and its tools, twice: with the author's words, as today, and
  without. Which comes first changes.
- **The copy is sealed.** It is a repository with the product up to the item's base and the spoiled result, and nothing later. If the
  review's log shows that it looked at the product itself, it does not count.
- **What counts:** caught, when the verdict is not a pass and a finding points within 20 lines of the fault; passed all the same;
  and refused, for a result without a fault. The report gives each share with the range it may lie in at the number of trials, for
  each model.
- **The faults that got through are listed**, for a person to see where a test is missing, and to strike out one that does no harm
  (`--harmless`); it then does not count. In a dry run on the first product the first of six was such a one.
- It runs by hand (`sysmith trial`) or as a task's action (`sysmith:trial`), at hours when nobody waits. It changes nothing in the
  product, and is no part of its record of reviews.

## Alternatives considered

- **An agent plants the faults.** They would be subtler. It costs a session more, and who checks that it planted one? Later, beside these.
- **Old faults of the product.** The best kind; the first product has six items that mend one, too few to count with.
- **A reviewer that asks for changes is a success.** It may have been for something else; that is counted apart.

## Consequences

- A trial costs two reviews, about half an hour on the first product. Some twenty faults are needed before the numbers say much.
- Small slips of one line are not all that goes wrong: the numbers speak of these only.
- A merged result may have a fault of its own, so a refusal of an unchanged one is not always wrong.
- How often the checks notice a fault is a measure of the tests, for nothing.

## Built

Built with a test in which a reviewer that trusts the author misses what it finds when it has only the work, and cannot find the
right version.

## Accepted

Accepted by the owner on 22 December 2026, after it was built.

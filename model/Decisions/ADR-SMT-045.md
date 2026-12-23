---
type: ADR
id: ADR-SMT-045
name: "Test results reach Syscribe's test plans after every merge, and what no item shows is shown to the owner"
status: accepted
---

## Context

On 22 December 2026 the owner asked whether the first product runs its test plans. It had 63 test cases in two plans. All were drafts, none was
linked to a test, and no result was recorded, though 363 tests ran on every change. Syscribe had said so all the time: the plans
were `incomplete` with 0% coverage, and 63 warnings named the drafts. Nothing acted on it, because Sysmith looks at errors only, the
gap rule for tests is content when any file names a test case, an author of code may not write the model, and every review looks at
one item. The same held for 80 requirements that nobody had approved.

## Decision

- **A test names its test case** in its name or in a label, so that the link is in the code, where its author may write, and in the report.
  What a test prints does not count.
- **A check says where its report is** (`reports`): JUnit, or what `cargo test` prints.
- **`sysmith:record-results`** runs those checks on a fresh clone of the product's branch and gives Syscribe one record for each test case
  that a test names, with the worst verdict and the tests, for the commit. One whose tests are gone becomes `not-run`. The record
  is committed when a verdict changed, or once a day.
- **A draft test case whose tests pass becomes `active`.** That its test does what it describes was judged by the review of the item that
  linked it. Requirements stay with the owner.
- **`after_merge`** in a schedule starts a task whenever the product's branch holds something else than when it ran last, bookkeeping aside.
- **What is missing becomes work**: a test case without a result by a gap rule (`testcase-without-result`), a failing one by an urgent item.
- **The owner sees the whole**: `sysmith status` and the page show each plan with its numbers, requirements that are drafts, and
  Syscribe's warnings with how many are new.

## Alternatives considered

- **`testFunctions` in the test cases.** Syscribe's own link, checked against the source file. It would need a second item by another role
  for every test, and finds no CTest name in a C file. It can be added later.
- **Results from the gate of each item.** They are of the item's branch and not of what the product holds after the merge.
- **Warnings fail the gate.** Many are right to stay for a while; a limit for new ones can follow when the number is small.

## Consequences

- One more run of the tests after each merge, beside the agents: half a minute on the first product.
- The results are a file in the model that Sysmith commits; it counts as bookkeeping and starts no other check.
- A label is a claim. A wrong one is found by the review, or by nobody.

## Built

Built with a test in which a test without a label becomes work, the plan passes once it is there, a broken branch leads to an urgent item,
and the plan passes again. A dry run on a copy of the first product read 363 tests and wrote the first item for eight test cases.

## Accepted

Accepted by the owner on 22 December 2026, after it was built. Asked who runs the tests: Sysmith does, since it is mechanical and the author of
the code should not report on it; agents link, judge and mend.

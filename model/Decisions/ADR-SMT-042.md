---
type: ADR
id: ADR-SMT-042
name: "A mistake that reviews find in several results becomes a script, proved on the results that had it"
status: accepted
---

## Context

A review finds what is wrong in one result. The next author, a new session of the same model, makes the same mistake, and it costs
another round: a fix and a review, often 20 to 40 minutes on the first product. On 22 December 2026 a wrong number of a configuration item
stopped a result for the third time, and test cases left out of the test plan for the second. A script finds both in under a second.
Lessons in the skills had not prevented them. The journal holds every finding with its result: 253 findings in 62 reviews by then.

## Decision

- **A task looks for it** (`learn-from-reviews`). `sysmith:findings` lists what reviews found, newest first, and asks nobody when
  nothing is new. An agent names one mistake that broke the same rule in the results of at least two work items and that a script can
  decide from the files, with the findings that show it, or says that there is none. `sysmith:write-check` checks what it says
  against the journal and writes a work item; a finding is used once.
- **An author writes one script** into `sysmith/checks/known-mistakes/`, and may change nothing else. The kind is `known-mistake`.
- **Sysmith proves it** (`sysmith:prove`), not the author. The script has to fail on every version that had the mistake and name a file
  the finding names, and pass on the same results as they were merged later, and on the product as it is. A failed proof goes back
  to the author with what the script said.
- **Then a review, and the owner.** Every later result has to pass the script, so it is held for the owner's decision. A product may let
  the workflow merge it.
- **One check runs them all**: `known-mistakes`, before the review. A new script needs no change of the configuration.
- The versions are kept by git as long as it keeps commits that nothing names, two weeks unless configured. A finding whose version is
  gone is not listed.

## Alternatives considered

- **More lessons.** They cost context in every brief, and an agent can overlook one.
- **Count findings by words, without an agent.** The same mistake is worded in as many ways as there are reviews.
- **The author shows that its script works.** It would test what it thought of. The versions that had the mistake are there.
- **The reviewer writes the script when it finds the mistake.** It sees one result, and most findings never come back.

## Consequences

- One agent session a day at most, and three or so for a script. It pays when the mistake comes back once or twice.
- A false alarm stops good work. The proof on the product as it is, the review and the owner stand against that; a script that turns
  out wrong is deleted.
- Scripts add up. Each has to be quick; the limit in the proof is a minute.
- It finds what is wrong in form. Whether a design is right stays with the review.

## Built

Built with a test in which two authors forget the same thing; an agent that names a finding which does not exist is asked again; a
script that finds nothing is refused by the proof and a right one is held for the owner; and the next result with the mistake is sent
back without a review.

## Accepted

Accepted by the owner on 22 December 2026, after it was built.

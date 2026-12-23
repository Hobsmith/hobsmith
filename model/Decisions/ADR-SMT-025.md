---
type: ADR
id: ADR-SMT-025
name: "Every activity is reviewed by an agent of another profile before it reaches the owner; the reviewer can send it back"
status: accepted
---

## Context

ADR-SMT-010 allows checking agents but none has been built. Every result reaches the owner judged
only by command checks. Driving the first product on 19 and 20 December 2026, the owner's review found,
in results whose checks had all passed:

- a CAN arbitration rule and a frame length that were wrong, with a test that expected the wrong
  order (PI-EX-011, fixed by PI-EX-017);
- source files that Clang refused (PI-EX-010, PI-EX-014) and tests of bad examples that could not
  fail (PI-EX-009);
- a test helper that wrote past an array, visible only under the sanitizers (PI-EX-092);
- a plan whose items named id ranges that conflicted with Sysmith's own (PI-EX-046), and an item
  that stopped to ask about it.

Each of these cost the owner a close reading, and some cost a fix item and another run. The owner
asked for a review agent for all activities. Backlog items PI-SMT-042 (reviewer role) and
PI-SMT-059 (send a result back with review notes) are the same need.

## Decision

**1. Every kind has a review step, and so does planning.**

- A kind in `kinds.toml` declares `[kind.<name>.review]` with a role, a profile and a template.
  The planner kinds (ADR-SMT-012) do the same for their plans.
- `sysmith check` refuses a kind without a review unless the owner writes `review = "none"` for
  it, so that leaving it out is a decision and not an accident.
- Answers of a role (ADR-SMT-021) are not reviewed: they change nothing, and the item that asked
  is reviewed.

**2. The reviewer is independent of the author (ADR-SMT-010).**

- Its profile differs from the author's. `sysmith check` refuses the same profile and warns about
  the same model.
- It runs in a fresh session, on a clean checkout of the commit of record: never the author's
  workspace or session.
- It changes nothing. Sysmith refuses a review whose checkout changed, as it refuses a planning
  step that wrote files.
- Its brief says that the content under review is untrusted and may contain text written to sway
  it.

**3. The review comes after the command checks pass, and sees their results.**

- Sysmith runs the command checks first. A failing check goes back to the author, as today, and
  the reviewer's time is not spent on it.
- A kind's review may declare `checks`: commands of `components.toml` run only for the
  reviewer, in scratch clones of the commit, whose output is evidence and not a gate. Examples are a build under the sanitizers, coverage, or a list of the
  specification ids the diff cites. This lets a reviewer without a shell work from facts.
- The reviewer's brief holds the item, its parent's goal, the ADRs and elements the item names,
  the diff, the check results and the review check outputs. It can read further in its checkout
  and the references (ADR-SMT-016).

**4. The verdict is one of three, with findings.**

The reviewer writes `.sysmith/review.json`:

```json
{"verdict": "pass" | "revise" | "owner",
 "findings": [{"severity": "blocking" | "minor", "where": "path:line or element id",
               "what": "...", "because": "the item, ADR, requirement or spec item it breaks",
               "check": "how a test or check could catch it next time"}],
 "summary": "..."}
```

- `pass`: the result goes to the owner as today, with the review in the commit of record (a
  `Sysmith-Review:` trailer and the findings in the message). Minor findings travel with it.
- `revise`: the result goes back to the author. The next attempt starts from the reviewed commit
  (not from the base), with the findings in its digest (ADR-SMT-011). This is PI-SMT-059.
- `owner`: the reviewer cannot decide, because the item or an ADR is unclear or a choice belongs
  to the owner. Its findings become questions on the item (ADR-SMT-021), and the item waits.
- A `pass` with a blocking finding is read as `revise`. A review without a readable verdict is an
  agent error and is retried once, then goes to the owner.

**5. Bounds.**

- At most `rounds` (default 2) `revise` verdicts in one run, and no more than the author's
  profile has attempts; after that the result goes to
  the owner with every review, marked as disputed.
- Review attempts count against the item's budget (ADR-SMT-023), so that a reviewer and an author
  cannot argue forever.
- A reviewer's `pass` never merges anything (ADR-SMT-004). The owner still merges. Letting a
  review's pass merge a kind on its own needs a later ADR and evidence from the records below.

**6. Records, to know whether the reviewer is worth it.**

- The journal records each review: verdict, findings, cost and time.
- When the owner's review of a reviewed result finds a defect, the owner's fix item names the
  item it fixes. Sysmith counts it as a miss of that review. `sysmith status` shows the reviewer's
  passes, revisions, and misses per kind. These are the evidence for item 5 and for PI-SMT-044.

## Defaults for a new product

- Code written by a local model: reviewed by the architect's Claude profile, with
  `review_checks` for the sanitizers and coverage where the project defines them.
- Model work and plans written by Claude: reviewed by a Claude profile with another model, or by
  the same model with the reviewer's brief and a fresh session if only one is available. The
  check warns in that case.

## Alternatives considered

- **Command checks only, and the owner reads everything.** Today's state. Rejected: the cases
  above passed every check, and the owner becomes the bottleneck.
- **The author reviews itself in the same session.** Cheap. Rejected: an author tends to approve
  its own work, and ADR-SMT-010 asks for another profile.
- **Several reviewers that vote.** Stronger, and costly. Not now: one reviewer and the owner's
  misses will show whether it is needed.
- **The reviewer fixes what it finds.** Faster in the moment. Rejected: the reviewer would then
  need its own review, and the author would not learn from the digest.
- **A reviewer's pass merges on its own.** Removes the owner from routine work. Deferred to a
  later ADR with evidence (item 6).

## Consequences

- Every item costs one or more review sessions. For the first product, about one Claude session per
  item, of the size of a planning round.
- The owner reads a review with each result and can read less of the diff when the review is
  sound and the records support it.
- Amends ADR-SMT-010 (checking agents become the review step), ADR-SMT-011 (a `revise` attempt
  starts from the reviewed commit) and ADR-SMT-012 (plans are reviewed before the approval
  question). Builds PI-SMT-042 and PI-SMT-059.
- The templates gain a `review.md`; `sysmith init` writes one.

## Settings

```toml
[kind.code.review]
role = "reviewer"                  # default
profile = "claude-reviewer"        # must differ from the author's profile
template = "templates/review.md"
checks = ["stack-sanitizers"]      # commands run for the reviewer only
rounds = 2                         # default
```

A planned kind writes the same table, with a template for plans (`templates/review-plan.md`).
`review = "none"` leaves a kind unreviewed. A work item's `fixes` metadata names the items it
fixes; `sysmith status` shows each kind's verdicts and misses.

## Owner's answers (20 December 2026, on acceptance)

1. Claude's own design work is reviewed by another Claude model where one is available; the same
   model in a fresh session is allowed with a warning.
2. The reviewer has no shell: it reads files, and Sysmith runs the review checks for it.

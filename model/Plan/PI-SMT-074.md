---
type: PlanningItem
id: PI-SMT-074
name: "Evidence for each acceptance criterion of an item"
status: done
itemType: task
parent: PI-SMT-036
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # 0635506 before the history was made public
---

Added by the owner on 22 December 2026, from a comparison with other tools (swfactory records evidence for every
acceptance criterion).

An item says in prose what is to be produced and how it is checked, and its author answers with a summary. The reviewer
has to work out the criteria and look for each one. A part that was left out is found late, or not: the review of
PI-EX-525 found six required test cases that did not exist.

Syscribe has much of what this needs (checked on 22 December 2026 with 0.66.0): an item's `evidence` lists model
elements (`ref`), files (`path`) and commits, each checked to exist; a done item without any is an error (E719); and
`syscribe done <item>` says what is missing. Sysmith records only the merge commit, which shows that something was merged
and not that it is what was asked. Syscribe has no link from a piece of evidence to a criterion (asked for upstream, see
`notes/syscribe-issues.md`).

Wanted:

1. The planner, the scout, gap rules and tasks give an item its acceptance criteria as a numbered list in its text, each one
   a thing that can be seen to hold. Sysmith's checks of a proposal refuse an item without any.
2. The author's result file answers each criterion: met or not met, with evidence in Syscribe's form (`ref` or `path`), or a
   reason. Sysmith sends a result back that leaves one out or names what does not exist, before any review.
3. The reviewer gets the list with the answers, judges each one, and names the criterion in a finding.
4. When the item is marked done, Sysmith writes that evidence on it beside the commit, and runs `syscribe done` first; what it
   finds missing keeps the item open and goes to the owner.
5. The commit of record keeps which evidence stands for which criterion, until Syscribe can.

To decide, in an ADR: what holds for items that have no list today, and whether Sysmith runs a command given as evidence.

Built as ADR-SMT-038. `syscribe done` is not run: see the alternatives there.

---
type: ADR
id: ADR-SMT-043
name: "Faults planted in a result test its tests, before the review"
status: accepted
---

## Context

An author writes the code and its tests, and both pass. Whether the tests would notice a mistake, nobody measures: the reviewer reads
them. In the dry run of the reviewer's trials (ADR-SMT-041) on the first product the tests noticed 14 of 20 planted faults. For software in
cars the standards ask for this kind of evidence on the more critical levels.

## Decision

- **An action, `sysmith:plant-faults`**, stands between the gate and the review. In a copy of the result it changes one line of the code
  that the result adds, runs the checks of that file's component, puts the line back and takes the next: ten faults in at most
  15 minutes, unless the kind says otherwise, in turn from every file. The faults are those of the trials. No agent is needed.
- **A check that runs on much longer than on the right version is stopped** and counts as having noticed: a fault can make a loop
  endless. The trials do so too from now on.
- **The author hears once** of the faults its tests miss (`weak`): it adds a test, or says in its notes why the change does no harm. Then
  the same faults are planted again.
- **What is left goes to the reviewer** with the author's notes. It judges each: one that does harm shows a missing test.
- It never blocks by itself, since some faults do no harm.

## Alternatives considered

- **A limit such as 80%.** It says nothing of ten faults of which two do no harm, and invites tests that only repeat the code.
- **A tool for each language.** Better faults, and one more dependency for each. A product can still run one as a check.
- **At night, over the whole product.** Useful as well; but the author knows the code best while it writes it.

## Consequences

- On a module merged that day, ten faults took 45 seconds and its tests noticed all ten. A component that builds slowly takes longer.
- A result with weak tests costs its author another session, at most once.
- Only small faults of one line are planted, and only in lines that the result adds.
- The visit counts towards the author's limit.

## Built

Built with a test in which one author sharpens its test when it hears of the faults and another leaves it, and the reviewer sees what is
left of each.

## Accepted

Accepted by the owner on 22 December 2026, after it was built.

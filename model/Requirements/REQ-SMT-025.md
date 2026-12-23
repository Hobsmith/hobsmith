---
type: Requirement
id: REQ-SMT-025
name: "Checks shall be declared by the project as commands, checking agents or people, and selected by what a task affects"
status: review
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-006
breakdownAdr: ADR-SMT-010
verificationMethod: test
---

Hobsmith shall take every check from the project's declarations, and shall not depend on the
programming language or build system behind a check, nor on what a checking agent looks for.

1. {#sorts} A check shall be a command run in its declared environment, a checking agent, or a person, and each shall report in the common verdict format.
2. {#selected} For a work item, Hobsmith shall run the checks of the components and artefact kinds the item affects, and then the product-level checks.
3. {#agent-input} Hobsmith shall run a checking agent under an agent profile different from the author's, in a session of its own, and shall give it the commit of record and not the author's workspace or session.
4. {#agent-fails} A checking agent's failing verdict shall fail the gate. A checking agent's passing verdict shall not pass a gate unless a command or a person also passes it.
5. {#findings} Hobsmith shall pass a checking agent's findings to the author's next attempt and include them in what the reviewer is shown.
6. {#agent-runnable} Hobsmith shall list in the working agent's brief the checks whose declaration allows that agent to run them itself.
7. {#rerun} Hobsmith shall run a failed command check once more before failing the attempt, and shall report a check that gives different results on the same commit as unreliable without counting its failure against the attempt.
8. {#new-checks} A check definition that a work item adds or changes shall not judge that work item, and shall not be used until the approval the project requires for it is given.

## Rationale

Never assume a particular programming language or build system; a product is made of components,
each checked in its own way. The owner wants agents to do checking: as reviewers beside commands,
and by writing the checks that Hobsmith then runs (ADR-SMT-010).

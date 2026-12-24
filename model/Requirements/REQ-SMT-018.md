---
type: Requirement
id: REQ-SMT-018
name: "A result shall be judged by someone other than its author"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-003
breakdownAdr: ADR-SMT-006
amendments:
  - date: 2026-12-24
    by: claude
    reason: "A warning in place of a refusal; a project can require different models; the author's tests are tried; approved by the owner on 24 December 2026"
    kind: scope-change
    ref: ADR-SMT-025
verificationMethod: test
---
1. {#fresh-session} Every judging step shall run in a session of its own, on a clean copy, and shall not be able to change the result.
2. {#warning} Hobsmith shall warn when the author and a judge use the same model.
3. {#strict} A project shall be able to require that they use different models. Hobsmith shall then refuse to run a workflow that breaks this rule.
4. {#authors-tests} A workflow shall be able to test the author's own tests: with planted faults, and by running them without the change.
5. {#record} Hobsmith shall record the profile and the model of the author and of each judge.

## Rationale

The model that writes the code never writes its acceptance tests. Generalised to every artefact
(ADR-SMT-006).

Many have one model only; to refuse them would shut them out, and a fresh session with another brief finds faults too, if less independently. Where independence is asked for, the project says so (the owner, 24 December 2026).

---
type: Requirement
id: REQ-SMT-041
name: "Hobsmith shall be drivable by a program, and shall run a project's scripts at declared points"
status: review
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-006
breakdownAdr: ADR-SMT-020
verificationMethod: test
---

Hobsmith shall be usable from a program, and shall let a project supply scripts at a fixed set of
declared points without changing Hobsmith.

1. {#unattended} Every Hobsmith command shall run to completion without a person present, and shall not wait for input unless asked to.
2. {#json} Every command that reports something shall offer its report as JSON in a versioned shape.
3. {#exit} Hobsmith's exit statuses shall distinguish success, a failed result, waiting on a person, and an error of Hobsmith's own.
4. {#points} Hobsmith shall run a script that the project's configuration attaches to a declared script point, giving it its input as JSON and reading its output as JSON, and shall use the declarative form or its default where none is attached.
5. {#recorded} Hobsmith shall record a deciding script's answer with the model revision, configuration and script version it was given, shall decide from the recorded answer, and shall name the script in its explanation of the decision.
6. {#rerun} Hobsmith shall run a deciding script again only when what it is given has changed.
7. {#confined} Hobsmith shall run a deciding script with read access to the model only: no network, no credentials, no access to workspaces or the journal, and within a time limit.
8. {#failure} A script that fails, exceeds its time limit or returns malformed output shall stop the item it concerns with a reported error, and shall not be read as agreement.
9. {#no-power} No script's output shall pass a gate, supply or change a verdict of a check, stand in for a person's decision, relax a containment level, or write to the model other than as a proposal that Hobsmith checks and writes.
10. {#governed} A script that a work item adds or changes shall not be run for that work item, and shall not be used until the approval the project requires for it is given.

## Rationale

The owner wants Hobsmith scriptable wherever it makes sense. Declarations cover the common cases;
scripts cover the rest, at fixed points and with recorded answers, so that the loop stays
deterministic and explainable (ADR-SMT-020).

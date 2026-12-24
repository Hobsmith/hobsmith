---
type: Requirement
id: REQ-SMT-035
name: "Hobsmith shall check and record the programs it relies on"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-038
breakdownAdr: ADR-SMT-015
amendments:
  - date: 2026-12-24
    by: claude
    reason: "Least versions of Syscribe and git, checked before work and recorded; agents in any version; coverage is the project's own check; approved by the owner on 24 December 2026"
    kind: scope-change
    ref: ADR-SMT-015
verificationMethod: test
---
1. {#at-the-start} Before it runs any work, Hobsmith shall check that Syscribe and git are there in a version it can work with. Otherwise it shall refuse, naming the program, the version found and the version needed.
2. {#agents} Hobsmith shall say before a run if a configured agent is missing. It shall not require a particular version.
3. {#record} For each attempt Hobsmith shall record the version of its agent, and for each start of work its own version and those of Syscribe and git.
4. {#test-results} Hobsmith shall read test results from standard formats, and shall require no tool of its own inside the product's build.

## Rationale

Hobsmith reuses what ecosystems and existing tools provide (ADR-SMT-015). Many of those tools change
quickly, so what was used must be known and repeatable.

Coding agents change almost weekly, so no version of them is asked for, and the one that ran is recorded. Coverage is a check of the project's own (the owner, 24 December 2026).

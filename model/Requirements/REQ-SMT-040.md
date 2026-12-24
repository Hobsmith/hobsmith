---
type: Requirement
id: REQ-SMT-040
name: "A project shall be one folder in git that Hobsmith sets up and finds"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-001
  - REQ-SMT-005
breakdownAdr: ADR-SMT-019
amendments:
  - date: 2026-12-24
    by: claude
    reason: "One repository without a manifest; no migration is promised; every command finds the project from below; approved by the owner on 24 December 2026"
    kind: scope-change
    ref: ADR-SMT-053
verificationMethod: test
---
1. {#ready-at-once} `hobsmith init` shall create a layout that is valid without any further editing.
2. {#never-overwrite} `hobsmith init` shall change no file that exists. It shall add what is missing and say what it left alone.
3. {#found} Every command shall find the project from any folder below it, and say so when there is none.
4. {#all-in-git} Model, workflow, skills and settings shall be in the repository, so that one commit names the state of the whole project.
5. {#nothing-private} Hobsmith shall write no logs, workspaces or keys into the project's folder.
6. {#version} The settings shall carry a version. Hobsmith shall refuse one it cannot read, naming both versions.
7. {#check} One command shall check settings, tools and agents, and say for each problem what to do.

## Rationale

A complete product needs one place for its model, plan, factory configuration and assets, and one
commit that identifies it (ADR-SMT-019). The owner wants it initialised by tools Hobsmith provides.

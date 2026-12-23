---
type: Requirement
id: REQ-SMT-040
name: "Hobsmith shall initialise and work from one top-level repository for a product or product line"
status: review
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-001
  - REQ-SMT-005
breakdownAdr: ADR-SMT-019
verificationMethod: test
---

Hobsmith shall provide commands that create and maintain the top-level repository of a product or
product line, and shall take the model, the factory configuration, the agent assets and the
component manifest from that repository.

1. {#init} `hobsmith init` shall create the layout so that, without further editing, the model validates and the configuration loads.
2. {#no-overwrite} `hobsmith init` shall not overwrite or remove an existing file. In a repository that has part of the layout it shall add what is missing and report what it left unchanged.
3. {#located} Every Hobsmith command shall find the top-level repository from the directory it is run in, and shall say so when there is none.
4. {#manifest} Hobsmith shall take the repositories that make up the product, and the commit of each, from the manifest in the top-level repository, and shall provide commands to add a repository and to change a pinned commit.
5. {#one-commit} A commit of the top-level repository shall identify the state of the whole product: the model, the configuration, the assets and the pinned commit of every component.
6. {#local-only} Hobsmith shall not write the journal, logs, workspaces or any credential into the top-level repository.
7. {#version} The layout shall carry a version. Hobsmith shall refuse a layout newer than it supports, naming both versions, and shall offer to migrate an older one.
8. {#check} Hobsmith shall provide a command that checks the layout, the configuration and the external tools, and reports each problem with what to do about it.

## Rationale

A complete product needs one place for its model, plan, factory configuration and assets, and one
commit that identifies it (ADR-SMT-019). The owner wants it initialised by tools Hobsmith provides.

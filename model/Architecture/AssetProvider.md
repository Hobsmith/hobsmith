---
type: PartDef
name: AssetProvider
domain: software
satisfies:
  - REQ-SMT-036
---

Supplies agent assets to a run (ADR-SMT-017): skills, agent definitions, instruction files, tool
configurations and hooks.

- Reads assets from their neutral source and knows each one's hash and whether it is accepted.
- Generates the form an ecosystem needs, using an existing converter where one serves, and reports
  what an ecosystem cannot express.
- Places the assets a step declares, and only those, where that step's agent will find them.
- Tells the Journal which assets and versions an attempt was given.

It names no asset type. Creating or changing an asset is ordinary work: a work item of a task kind
the project defines, judged by checks that can include an evaluation against a baseline.

---
type: PlanningItem
id: PI-SMT-022
name: "Agent assets: neutral source, generation, supply and checks"
status: blocked
itemType: task
parent: PI-SMT-027
blockedBy:
  - PI-SMT-009
  - PI-SMT-010
questions:
  - id: Q1
    text: 'Where are agent assets kept: in each product''s repository, in a shared repository for several products, or both?'
    status: answered
    answer: 'Both: a product''s own assets live in its top-level repository; shared assets live in a separate repository that the product''s manifest names and pins to a commit; the product''s own wins where both define the same asset. The shared source is delivered after milestone 1.'
    answeredAt: 2026-12-19T10:43:01Z
  - id: Q2
    text: May an agent asset that passes its checks and evaluation be adopted without a person's approval?
    status: answered
    answer: 'A person always approves for now. Intended relaxation later: a revision to an already-accepted, project-made asset that passes its checks and evaluation and widens nothing (no new tools, permissions, network destinations or scripts) may be adopted without a person.'
    answeredAt: 2026-12-19T10:43:44Z
---

The AssetProvider (ADR-SMT-017): a neutral source layout for skills, agent definitions,
instruction files, tool configurations and hooks; generation of each ecosystem's form, with an
existing converter if one fits; placing the assets a step declares; hashes and acceptance; and
the asset checks, including an evaluation against a baseline on the seeded tasks (REQ-SMT-036).

Includes an example task kind definition for creating or changing an asset, as configuration.

## Decided by the owner on 19 December 2026

- A product's own assets live in its top-level repository. Shared assets live in a separate
  repository that the manifest names and pins; the product's own wins where both define one. The
  shared source comes after the first milestone.
- A person always approves an asset for now. The intended relaxation: a revision to an accepted,
  project-made asset that passes its checks and evaluation and widens nothing.

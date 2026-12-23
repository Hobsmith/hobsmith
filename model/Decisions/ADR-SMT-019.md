---
type: ADR
id: ADR-SMT-019
name: A product or product line has one top-level repository, initialised by Sysmith's own tools
status: accepted
---

## Context

Sysmith builds complete products. A product has goals, requirements, a plan, a configuration for
the factory, assets for agents, and code that may sit in one repository or many. Several earlier
decisions speak of "the project's configuration" and "the product's repository" without saying
where these live. A number of open questions are the same question in different places: where
task kinds and checks are declared, where Sysmith's model writes are committed, where agent
assets are kept, and where the owner states a goal.

## Decision

**One top-level repository**

- Every product, or product line, that Sysmith works on has one **top-level repository**. It is
  the place the owner and Sysmith meet, and the root from which everything else is found.
- It holds:
  - the **Syscribe model**: goals, requirements, decisions, design, test cases, the plan and
    evidence (ADR-SMT-002);
  - the **factory configuration**: task kinds, pipelines, roles, agent profiles, AI ecosystems,
    containment levels, gap rules, checks and the external tools in use (ADR-SMT-004 and others);
  - the **agent assets** in their neutral source form (ADR-SMT-017);
  - the **component manifest**: which repositories make up the product, and at which commits;
  - a short instruction file for agents, as a map to the above (ADR-SMT-016).
- It does not hold the journal, logs, workspaces or any credential. Those are local to a machine
  (ADR-SMT-002, ADR-SMT-014).

**Components**

- A product's code may live in the top-level repository itself, or in separate component
  repositories named in the manifest. Both are supported; a small product needs only the one
  repository.
- The manifest pins each component repository to an exact commit. It is the source of the set of
  commits a workspace is made from (ADR-SMT-009), and it changes only through a commit to the
  top-level repository, so the state of the whole product is one commit there.
- The top-level repository is part of every workspace: writable for steps whose task kind edits
  the model, configuration or assets, read-only for the rest.

**Initialisation and upkeep by Sysmith's tools**

- `sysmith init` creates the top-level repository's layout: an empty valid model with the agent
  policy, a configuration with example definitions, the asset layout, an empty manifest and the
  instruction file. The result validates and loads as it stands.
- `sysmith init` never overwrites. In a repository that already has part of the layout it adds
  what is missing and reports what it left alone.
- Further commands maintain it: adding a component repository to the manifest, updating a pinned
  commit, and checking the whole layout and its external tools (a "doctor" command).
- The layout carries a version. Sysmith refuses a layout newer than it understands, and offers to
  migrate an older one.
- Every Sysmith command finds the top-level repository from the directory it is run in.
- Sysmith's own repository is laid out the same way, so Sysmith is developed with Sysmith.

**Product lines**

- A product line uses one top-level repository for the line. Its products are expressed in the
  model as configurations of shared features, which Syscribe already supports, and a goal or a
  work item may be tied to one product or to the line. This is stated as the direction; it is
  not designed in detail here.

## Alternatives considered

- **No top-level repository: configuration beside each component's code.** Rejected: a product
  of several repositories would have no single place for its model, plan or state, and no single
  commit that identifies the whole product.
- **Keep the factory configuration outside version control**, on the machine running Sysmith.
  Rejected: the configuration decides what agents may do and how results are judged, so it must
  be reviewed and versioned like the model.
- **Git submodules or Google's repo tool as the only way to name components.** Not required:
  the manifest is Sysmith's own small file, which can be generated from either where a product
  already uses them (PI-SMT-016).
- **Let the owner assemble the layout by hand** from documentation. Rejected by the owner: it is
  initialised by tools Sysmith provides.

## Consequences

- The open questions about where things live have one answer to be confirmed: the top-level
  repository. The form of the files remains open (PI-SMT-002).
- Sysmith writes to the top-level repository itself: claims, written plans, evidence, manifest
  updates. How those commits reach the shared branch is still the open question on PI-SMT-007.
- An agent whose step edits the model or configuration is editing what governs later runs. The
  rule that an agent does not change what governs its own run (ADR-SMT-017) applies to the
  configuration as well as to assets.
- Assets shared between several products need a second source beside the top-level repository
  (open question on PI-SMT-022).
- The layout becomes an interface between Sysmith versions and every product. Changing it needs
  a migration.

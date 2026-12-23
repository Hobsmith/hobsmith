---
type: PartDef
name: WorkspaceProvider
domain: software
satisfies:
  - REQ-SMT-021
  - REQ-SMT-014
---

Interface for creating and disposing of workspaces (ADR-SMT-009).

- Keeps Hobsmith's clean mirror of each repository.
- Creates a workspace for an attempt as a set of repositories at recorded commits, writable or
  read-only.
- Imports the final content of a workspace into the mirror and creates the commit of record,
  without executing anything taken from the workspace.

The first implementation handles one repository, using a local clone for the agent.

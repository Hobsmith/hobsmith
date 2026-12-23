---
type: PartDef
name: Sandbox
domain: software
satisfies:
  - REQ-SMT-019
  - REQ-SMT-015
---

Interface for running a process with a set of mounted directories and a network rule
(ADR-SMT-007). Used in two ways:

- for an agent: writable workspace, with the network, credentials and tools that the containment
  level of its profile grants;
- for checks: the commit of record, no credentials, no access to Hobsmith's state.

The first implementation is a rootless container on the same machine.

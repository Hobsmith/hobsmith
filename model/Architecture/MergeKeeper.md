---
type: PartDef
name: MergeKeeper
domain: software
satisfies:
  - REQ-SMT-051
implementedBy:
  - repo:src/merge.rs
---

Brings a passed result into the product (ADR-SMT-039). When other work was merged since its checks, it puts both together in a workspace, runs the checks on that, and gives the branch exactly what was checked. A conflict or a break goes back to the author with both sides.

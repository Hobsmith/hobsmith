---
type: PartDef
name: WalkStore
domain: software
satisfies:
  - REQ-SMT-044
implementedBy:
  - repo:src/walk.rs
---

Where each item is in its workflow, with its result, its findings and its counts, saved before every step (ADR-SMT-034). The result is a commit at a hidden ref of the product's repository. A drive that begins goes on from there; it keeps the files of an author that was cut short, and starts an item over from its result when its text or its workflow changed.

---
type: PartDef
name: ResultGuard
domain: software
satisfies:
  - REQ-SMT-050
implementedBy:
  - repo:src/acceptance.rs
  - repo:src/complete.rs
---

Whether a result has what its item asks for, before anyone judges it (ADR-SMT-038, ADR-SMT-047): an answer with evidence to each criterion, and each file and element that the item says it makes. What is missing goes back to the author in the same session where its agent allows it.

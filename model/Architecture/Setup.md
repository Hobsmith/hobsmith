---
type: PartDef
name: Setup
domain: software
satisfies:
  - REQ-SMT-054
implementedBy:
  - repo:src/init.rs
  - repo:src/own.rs
  - repo:src/tools.rs
  - repo:src/guide.rs
---

The way in (ADR-SMT-032): writes the files of a new project without overwriting any, says in one command what would make a run fail on this machine, keeps two products of the same name apart, and prints the manual.

---
type: PartDef
name: DiffInspector
domain: software
satisfies:
  - REQ-SMT-013
---

Compares an attempt's net diff against the base with what its task kind allows (ADR-SMT-004),
before any check runs. Rejects changes outside the allowed paths and changes to protected paths,
including renames that would disguise them.

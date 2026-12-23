---
type: PartDef
name: ProductRepository
domain: software
satisfies:
  - REQ-SMT-040
---

Hobsmith's knowledge of the top-level repository of a product or product line (ADR-SMT-019): its
layout and layout version, where the model, the factory configuration, the agent assets and the
component manifest are, and how to find it from the current directory.

- Creates the layout (`hobsmith init`), without overwriting, and migrates an older one.
- Reads and updates the component manifest: which repositories, at which commits.
- Checks the layout, the configuration and the external tools.

The other parts ask it where things are; none of them hard-codes a path.

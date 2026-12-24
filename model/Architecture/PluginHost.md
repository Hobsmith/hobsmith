---
type: PartDef
name: PluginHost
domain: software
satisfies:
  - REQ-SMT-048
implementedBy:
  - repo:src/plugin.rs
  - repo:src/trust.rs
  - repo:src/confine.rs
---

Programs of others that bring events and act outside (ADR-SMT-048, ADR-SMT-049). It runs one only as the owner agreed to it, by a digest over every file, and lets the kernel confine it to the folders, addresses and secrets it named. What it is about to do is written down first, waits for a person where that is asked, and is not done again when it was cut short, unless that is safe.

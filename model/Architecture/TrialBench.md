---
type: PartDef
name: TrialBench
domain: software
satisfies:
  - REQ-SMT-052
implementedBy:
  - repo:src/plant.rs
  - repo:src/trial.rs
  - repo:src/mistakes.rs
---

How far checks and reviews can be trusted (ADR-SMT-041 to ADR-SMT-043). It plants small faults in a result and sees whether its tests notice; it has the reviewer judge merged results with a fault in them and counts; it collects what reviews find again and again, for a check that is proved on the results that had it.

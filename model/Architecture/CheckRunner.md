---
type: PartDef
name: CheckRunner
domain: software
satisfies:
  - REQ-SMT-016
  - REQ-SMT-017
  - REQ-SMT-025
---

Runs the project's declared checks (ADR-SMT-010) and reports each result in the common verdict
format. A check is a command run in a check sandbox, a checking agent, or a person.

- Selects the checks of what a diff affects, then the product-level checks.
- Establishes the baseline on the base commit, reusing a recorded verdict where there is one.
- Runs a checking agent through the Orchestrator as an agent step under another profile, on the
  commit of record, and collects its findings.
- Runs a failed command check once more and reports unreliable checks.
- Reads coverage reports, and the model's validation for model artefacts, to judge whether
  changed content is covered.

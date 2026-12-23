---
type: PartDef
name: ScriptRunner
domain: software
satisfies:
  - REQ-SMT-041
---

Runs the scripts a project attaches to Hobsmith's declared script points (ADR-SMT-020).

- Knows the fixed set of script points and the JSON shape of the input and output at each.
- Runs a deciding script in a sandbox with a read-only view of the model, no network and a time
  limit, and records its answer as a verdict tied to what it was given.
- Runs an action script at its event and reports its failure without changing any verdict.
- Refuses a script that is awaiting approval.

The Decider never runs a script. It reads recorded answers, and asks for a script to be run when
an answer it needs is missing.

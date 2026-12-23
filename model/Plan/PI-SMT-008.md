---
type: PlanningItem
id: PI-SMT-008
name: "Model endpoints, agent profiles and containment levels for the first runs"
status: blocked
itemType: task
parent: PI-SMT-027
blockedBy:
  - PI-SMT-004
questions:
  - id: Q1
    text: Which GPUs does the first deployment have, and how much memory does each have?
    status: answered
    answer: Two RTX 5070 Ti cards, 16 GB each, 32 GB in total. A Qwen model is already running on them through llama-swap.
    answeredAt: 2026-12-19T10:48:01Z
  - id: Q2
    text: May any work go to a cloud model?
    status: answered
    answer: 'Yes, and a project can mark what must stay local: a task kind, a component or a whole product can be restricted to local profiles, and Sysmith refuses to dispatch that work to a cloud profile.'
    answeredAt: 2026-12-19T10:37:17Z
  - id: Q3
    text: Which containment levels does the first milestone need, and is the model gateway an existing product or part of Sysmith?
    status: answered
    answer: 'Two containment levels for milestone 1: local and vendor. No model gateway in milestone 1; an existing one later. OpenCode is checked for a sandbox of its own in the adapter trial, and if it has none it is wrapped minimally with an existing sandbox runtime: no network beyond the local model endpoint, writes confined to the workspace.'
    answeredAt: 2026-12-19T10:37:49Z
---

Configuration of roles, model endpoints, capability profiles and agent profiles (ADR-SMT-006), and
a first sandbox implementation that can run an agent at the containment levels this milestone
needs (ADR-SMT-007). Full enforcement and its tests are in PI-SMT-020.

Reuse first (ADR-SMT-015): research found existing gateways with budgets and both common model
interfaces, existing sandbox runtimes with a host allow-list, and that each ecosystem ships a
sandbox of its own. This item selects and configures; it builds a sandbox or gateway only if
none fits.

For the first milestone, following the owner's answer to PI-SMT-001#Q1: every agent profile must
have its ecosystem's own sandbox as a capability and run with it switched on, work is limited to
trusted repositories, and each run reports that its results were judged without the protections
of PI-SMT-020.

Told by the owner on 19 December 2026: the deployment has two RTX 5070 Ti cards, 16 GB each, 32 GB
in total, and a Qwen model is already running on it through llama-swap. A model of the size
ADR-SMT-006 mentions fits only when split across both cards, which leaves one model loaded at a
time and roles taking turns. Which Qwen model, its precision and its context length are still to
be recorded; the capability profile's context budget depends on them.

## Decided by the owner on 19 December 2026

- Work may go to a cloud model. A project can mark a task kind, a component or a whole product as
  local only, and Sysmith refuses to dispatch that work to a cloud profile.
- The first milestone has two containment levels: local, and vendor.
- No model gateway in the first milestone; an existing one later.
- If OpenCode has no sandbox of its own, it is wrapped minimally with an existing sandbox runtime:
  no network beyond the local model endpoint, writes confined to the workspace. The same wrap
  confines deciding scripts (PI-SMT-025).

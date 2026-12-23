---
type: PlanningItem
id: PI-SMT-030
name: "Slice 1: drive OpenCode on the local model"
status: blocked
itemType: task
parent: PI-SMT-026
blockedBy:
  - PI-SMT-003
  - PI-SMT-028
---

The agent adapter interface and one adapter, for OpenCode, by whichever route the trial in
PI-SMT-003 favours. Build the brief from a hand-written template and the item's briefing, within
the profile's context budget. Read the event stream, enforce the time and silence limits, read
the result file and classify the exit (ADR-SMT-013, ADR-SMT-016). Confine the agent: its own
sandbox if it has one, otherwise the minimal wrap with an existing runtime, with no network
beyond the local model endpoint and writes confined to the workspace (PI-SMT-008).

## Decided by the owner, 19 December 2026

"Can we avoid the constraining now? We just focus on the orchestration." Agents may run
unconfined for now. This departs from the owner's answer to PI-SMT-001#Q1 and from ADR-SMT-007
for the time being; neither is changed. A containment says so explicitly with `sandbox = "none"`,
and Sysmith warns on every run that uses it. The bubblewrap confinement and the bridge to the
model endpoint stay in the code (commit 182ece5), used whenever a containment names `bwrap`.

Found on the first unconfined run: OpenCode takes its project folder from `$PWD`, not from the
process's working folder, so it worked in the folder Sysmith was started from instead of the
workspace. Sysmith now sets `PWD` for every agent. Inside a sandbox this could not happen, since
only the workspace is mounted.

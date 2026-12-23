---
type: PlanningItem
id: PI-SMT-039
name: "Watchdog on the agent's event stream"
status: done
itemType: task
parent: PI-SMT-036
evidence:
  - commit: b5ec8f9686c222567145dd9558c7f13d47bfda11
---

Detectors that act during an attempt: a very long generation without a tool call, the same command repeated many times, many reads and no write after N steps. Each stops the attempt early and retries it with the matching hint, rather than waiting for the silence limit.

**Evidence.** Every Qwen break-off on 19 December was one runaway generation of about 28,000 tokens, ended only by the 5-minute silence limit.

Needs an ADR (amends ADR-SMT-005).

Built on 22 December 2026 as ADR-SMT-037, after 57 sessions were measured: they are not stopped early but told to begin writing, in
the same session. Detectors for repeated commands and long answers were not built; the logs give no case for them.

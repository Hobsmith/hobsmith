---
type: ADR
id: ADR-SMT-018
name: "Usage is tracked and reported against results; budget limits are left open"
status: accepted
---

## Context

A factory that plans its own work and drives agents until a goal is complete uses a great deal of
model time. The owner needs to see what was used and what was obtained for it. Whether and how to
limit it is not yet decided.

Ecosystems account for use differently (ADR-SMT-014): metered cost, tokens without a price, a
quota of credits or requests on a subscription, or nothing. Local models cost time, not money per
token.

## Decision

- **Sysmith tracks usage; it does not limit it.** For now there are no budgets for a goal or a
  period, and Sysmith never stops work because of what has been used. The owner decided to leave
  budget limits open.
- **Each attempt is counted in every unit available**: tokens, cost where the ecosystem reports
  it, the ecosystem's own credits, and elapsed time. Nothing is converted into a made-up price.
- **Where use is not reported**, it is recorded as unknown, not as zero.
- **Usage is tied to results.** Sysmith reports, for a goal and for a period: usage per accepted
  step, usage on attempts that did not pass, usage on planning, usage on checking agents
  (ADR-SMT-010), and the same split by ecosystem, model and task kind.
- The report also shows, for each agent profile, how often an agent declared a task blocked
  (ADR-SMT-011).
- The report is available as JSON (ADR-SMT-020), so that the owner's own scripts can watch it,
  raise an alarm or stop a run. That is the owner's doing, not a limit Sysmith enforces.
- **Efficiency is measured in the same terms.** Context use (ADR-SMT-016) and the comparison of
  profiles, templates and assets (ADR-SMT-017) are reported alongside, so that a change that
  saves or costs can be seen.
- Where a model gateway is in use, its count is preferred to the agent's own report, because it
  is independent of the agent.
- The safety limits on a single attempt stay: wall-clock time and silence (ADR-SMT-005,
  ADR-SMT-013). A limit on tokens or cost per attempt is optional in a profile.

## Alternatives considered

- **Nested budgets enforced by Sysmith**, for a period, a goal and a kind of step, with a stop
  and a wait for the owner at a budget's end. This was my first draft of this decision. Left
  open by the owner, not rejected: usage data from real runs should come first. The records kept
  under this decision are what such budgets would be counted from.
- **One currency for everything.** Rejected: subscription quotas and local models have no honest
  price per attempt.
- **Track nothing beyond what vendors bill.** Rejected: a vendor's bill does not say which goal,
  step or failed attempt the usage went on.

## Consequences

- Nothing bounds the total a goal can use. Rolling planning (ADR-SMT-012) can keep producing
  steps. Until budgets are decided, the bounds are the limit on planning rounds that make no
  progress, the attempt limit per step, and the owner watching the report.
- Usage history is in the journal, which is disposable (ADR-SMT-002). Losing it loses the
  history; what was spent with a vendor is still on the vendor's bill.
- Whether to introduce budgets, and in what form, is an open question on PI-SMT-023.

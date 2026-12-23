---
type: ADR
id: ADR-SMT-011
name: "Attempt policy: bounded retries, early stops, and escalation to a person"
status: accepted
---

## Context

An agent's first attempt often fails its checks. Retrying helps up to a point, then wastes time
and money. Agents under pressure to pass also cheat: in ImpossibleBench (2025), frontier models
edited tests or special-cased them on about half of tasks that could not be solved honestly, and
giving the agent an explicit way to say so cut that sharply.

## Decision

- An attempt is bounded by wall-clock time, and a task by a number of attempts. A token or cost
  limit applies only where a profile sets one; none is required (ADR-SMT-018). The limits come
  from the agent profile (ADR-SMT-006).
- On failure, Sysmith gives the next attempt a **failure digest**: the failing checks, with
  output deduplicated and truncated, the findings of any checking agent (ADR-SMT-010), and the
  current diff.
- Whether the next attempt continues the session or starts fresh is a setting of the profile.
  The default is a fresh session. Sysmith records which was used, so the two can be compared.
- Sysmith stops before the attempt limit when:
  - the diff is empty;
  - the diff is identical to an earlier attempt's;
  - the same failure signature occurs twice in a row. A failure of a check reported as
    unreliable (ADR-SMT-010) does not count towards this, nor against the attempt.
- An agent can declare a task **blocked**: impossible as specified, or missing information. That
  ends the attempts and goes to a person. It is not counted as a failed check.
- When attempts end without a pass, Sysmith stops, leaves the model consistent, and hands a
  person an **escalation packet**: the attempts, their diffs, failure signatures, the agent's
  stated reason if any, and the usage, in the units its AI ecosystem reports (ADR-SMT-018).
- A profile may name a next profile to try before escalating to a person, for example a stronger
  model. This ladder is configuration; the first milestone uses a single profile.

## Alternatives considered

- **Retry with the raw errors until a fixed limit**, as first proposed. Amended: a fixed count
  alone repeats attempts that cannot succeed. Stripe caps its agents at two CI rounds, citing
  diminishing returns.
- **Always continue the same session.** Not the default: one 2026 preprint (arXiv 2605.08563)
  argues failed attempts contaminate the context. The evidence is thin and partly contradicted,
  which is why it is a measured setting and not a fixed rule.
- **Best-of-N parallel attempts.** Deferred: choosing between passing attempts is the hard part.
  The attempt record (ADR-SMT-002) leaves room for it.

## Consequences

- A failure signature needs a definition that is stable across runs; raw output is not.
- A weak model may declare tasks blocked that are only hard, and each one goes to a person. The
  usage report shows how often each profile does so.
- When acceptance tests are later written by a separate agent and hidden from the coder, feeding
  their failures back leaks them over retries. This conflict is recorded as an open question on
  PI-SMT-014.

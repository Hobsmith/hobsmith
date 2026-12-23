---
type: ADR
id: ADR-SMT-031
name: "A drive waits out an outage of an agent's service, a dead model server or a provider's rate limit, instead of spending attempts on it"
status: accepted
---

## Context

An attempt that fails because the machine or the provider was unavailable says nothing about the
item. Today Sysmith cannot tell the two apart: `classify` knows `finished`, `blocked`,
`limit_reached` and `agent_error`, and `infra_error` is given only to attempts that a stopped
process left open. If the llama-swap server of the first product is down, or its model fails to load,
every attempt ends as `agent_error`. Each counts against the item's limit, the walk goes to the
failing path (ADR-SMT-026), and the split agent, which needs the same server, fails too. The
item is then paused or split for a reason that has nothing to do with it. A weekly rate limit of
Claude does the same, for the architecture work and the reviews.

The owner's direction of 20 December 2026 is that everything runs on its own unless there is a
problem. An outage is a problem for the owner only when it lasts, and no earlier than that.

## Decision

### 1. A run that failed is checked for an outage

After a run ends as `agent_error`, or as `limit_reached` through the silence limit, Sysmith asks
whether the service behind the profile is down. There are two signs:

- **The model server.** A profile whose containment names an endpoint (`host:port`) is probed:
  a TCP connection and a `GET /v1/models` within a few seconds. A refused connection or an answer
  other than 200 is an outage of the endpoint.
- **The provider's limit.** For Claude Code, the run's log is read for a `rate_limit_event` whose
  status is `rejected`, or a result that is an error saying that the usage limit is reached. Its
  `resetsAt`, when present, says when the limit ends.

Nothing else counts as an outage: a model server that answers but fails (a model that does not
load, an out-of-memory error) is an `agent_error`, as it is today.

### 2. The attempt is not spent; the drive waits and runs the same node again

The failed run is recorded as `infra_error` (which the budgets already do not count). The drive
emits an `outage` event (profile, what was seen, since when, until when if it knows) and waits,
probing every 30 seconds (the limit's end, plus a minute, when the provider gave it). When the
service answers, it emits `outage_end` and runs the same node again with the same brief. The
walk's visit and attempt counts did not move.

### 3. A long outage becomes a problem

`[drive] outage_wait` (default 12 hours) is how long the drive waits for one service. After it,
the run fails with an alarm to the owner (ADR-SMT-014) naming the service, and the item is left as
it was, not paused. The drive goes on with the items whose profiles are not affected.

### 4. Viewers

`sysmith watch` shows an outage as what the driver is waiting for, with the time it began, and the
events reach `/events` like any other (ADR-SMT-030).

## Alternatives considered

- **Leave it to the owner:** the owner would restart a drive after every outage and find items
  paused or split for nothing. The loop would not be autonomous.
- **Retry with a fixed count:** an outage of a night would use up any count, and a brief one would
  not need it; the probe asks the question directly.
- **A supervisor outside Sysmith (systemd with restarts):** restarts a crashed drive, which is also
  wanted, but cannot tell an item's failure from an outage and would repeat the same attempts.

## Consequences

- A night without the model server costs time, not attempts, and the items are as they were.
- A new `[drive] outage_wait` setting, and an `outage` and `outage_end` event type.
- A profile without an endpoint (Claude Code) is recognised only by the provider's own signal; a
  network outage in front of it still counts as an `agent_error`.

## Built (20 December 2026)

`src/health.rs` (the probe, the reading of a rejected limit with its end, the wait) and one
`run_agent` in the drive for all four places an agent is run (planning, a node, a review, a
question to a role). `[drive] outage_wait` is checked by `sysmith check`. One difference from §2: the
run is repeated inside the same attempt, so the attempt is recorded once with the outcome of the run
that counts, and the wait is in the `outage` and `outage_end` events; nothing is added to the
attempt's budget either way. `sysmith watch` shows the wait, the example page too. Tested on a copy
of the demo with a fake agent and a closed port: the run waited, went on when a server answered on the
port, and gave up after the limit with an alarm, an `infra_error` attempt and the item as it was.
Not done: a provider limit is read only from a Claude Code log, and a Claude profile has no endpoint
to probe.

## Accepted

Accepted by the owner on 20 December 2026, to be built in PI-SMT-067.

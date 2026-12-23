---
type: ADR
id: ADR-SMT-023
name: "Budgets for an item across its runs, alarms through a command of the owner's choice, and a heartbeat of the driving process"
status: accepted
---

## Context

Sysmith limits a single attempt: its wall-clock time and its silence (ADR-SMT-005), and the number
of attempts in one run (ADR-SMT-011). Driving the first product on 19 December 2026 showed what that
leaves out:

- **Nothing limits an item across runs.** PI-EX-009 took six attempts in three runs, over about an
  hour, before it passed. Each run started with a fresh count, so no limit was ever reached.
- **Nobody is told.** When an item waits on a person, fails or breaks off again and again, Sysmith
  prints it and ends. The owner learns of it when they look. While Claude Code drove the work, it
  was the alarm; a factory left to run needs its own.
- **Nothing reports a driver that stopped.** The run killed for lack of memory, and a drive that
  hangs, look the same as a drive that is working.

The owner asked whether a timeout and alarm mechanism is needed, and accepted this proposal.

Whatever is added keeps Sysmith deterministic (ADR-SMT-012): it decides when an alarm is due from
the model, the journal and the clock; where the alarm goes is the owner's business.

## Decision

### 1. Budgets for an item across all its runs

- A kind may set `budget_attempts` (default 6) and `budget_time` (default `"2h"`, the sum of the
  durations of its attempts) in `kinds.toml`.
- They count the item's attempts in the journal since the owner last answered a budget question on
  it, across runs and processes.
- When a budget is used up, Sysmith does not start the item again. It adds a question for the owner
  to the item: what was spent, the last outcome, and the choices (go on with a new budget, change
  the item, or drop it). The open question holds the item back, as any question for a person does.
  Answering it starts a new budget.

### 2. Alarms run a command of the owner's choice

- `[notify] command` in the machine's `local.toml`, such as `["notify-send", "Sysmith"]`, or a
  command that sends a message to a phone or a mail. Without it there are no alarms.
- Sysmith runs it with two more arguments, a title and a message, and with `SYSMITH_PRODUCT`,
  `SYSMITH_EVENT` and `SYSMITH_ITEM` in its environment. It waits at most 10 seconds and never fails
  a run because an alarm failed; a failed alarm is printed.
- The events:

  | Event | When |
  |---|---|
  | `person` | An item waits on a person: a question for the owner, or a passed result to review |
  | `failed` | A run ended without passing: exhausted, stopped early, failed |
  | `budget` | A budget is used up and the item is held back (decision 1) |
  | `ended` | The driving process ended, with how many items passed and wait |
  | `stalled` | Reported by the watchdog (decision 3) |

- `[notify] events` may list the events wanted; the default is all.

### 3. The driving process keeps a heartbeat, and a watchdog reads it

- While it holds the lock (ADR-SMT-022), the process writes `heartbeat.json` in the product's state
  directory every 30 seconds: its process id, the time, and each run in flight with the time it
  started.
- `sysmith status` reports, without taking the lock: whether a driver is running, the age of the
  heartbeat, the runs in flight, and what waits on a person. It exits 0 when all is well, 2 when
  something waits on a person, and 1 when the driver is stalled.
- **Stalled** means: the lock is held and the heartbeat is older than 2 minutes, or a run has been
  in flight longer than its profile's attempt time multiplied by its attempts, plus ten minutes.
- `sysmith status --alarm` also sends the `stalled` alarm. Run from a timer of the owner's (cron or
  a systemd timer), it watches the driver from outside.

## Alternatives considered

- **Alarms built into Sysmith, such as mail or a chat service.** Rejected: each needs credentials and
  a service, and owners differ. A command covers them all.
- **A budget only of money.** Rejected: ADR-SMT-018 leaves money budgets open, and the local model
  costs nothing; attempts and time are known for every agent.
- **The watchdog inside the driver.** Rejected: a hung or killed process cannot report itself. The
  heartbeat is read by a second process.
- **Raising the attempt limits instead.** Rejected: it hides the cost of an item that does not
  converge instead of asking a person.

## Consequences

- An item that does not converge reaches the owner as a question after a bounded spend, even across
  restarts.
- With a `[notify] command`, the owner hears of what needs them without watching a terminal.
- A watchdog needs a timer set up by the owner; Sysmith does not install one.
- The defaults (6 attempts, 2 hours) apply to every kind that sets nothing, so existing products
  get budgets on their next run.

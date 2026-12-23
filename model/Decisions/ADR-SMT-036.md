---
type: ADR
id: ADR-SMT-036
name: "Tasks and schedules: small workflows of scripts, agents and other tasks that belong to no work item, started by the clock or by hand"
status: accepted
---

## Context

Everything Sysmith does is about a work item or a goal. Some work is not: running all the tests of the main branch at
night, looking at a dependency's new release every week, or sending the scout at a quiet hour. Now that a drive stays
(ADR-SMT-034), it can keep the time. The owner asked for scheduled tasks on 22 December 2026, and that they be scripts or
agents whose answers call other tasks and agents.

## Decision

### 1. A task is a workflow graph

A task in `kinds.toml` is a graph of the form of ADR-SMT-028: nodes that answer with a verdict, edges by verdict, limits,
and variants of no kind. Its nodes are a script (`run`, or a named check), an agent that judges, another task, and four
actions: write a work item, apply the gap rules, send the scout, tell the owner.

- A node's answer without an edge ends the task and is its answer to the task that called it. `owner`, `defer` and
  `failed` go to the person, as in every workflow. Tasks call each other at most five deep and never in a circle.
- What a script printed and what an agent wrote is given to the next node, and goes into a work item that is written.

### 2. A task changes nothing in the product

Its scripts run on a fresh clone that is thrown away, and its agents only judge. What it finds to be done becomes a work
item, with the checks and the review of its kind. A node writes no second item while its last one is open.

### 3. Scripts take no agent's place

A script may run for an hour, and an agent's place is scarce: the first product has one. So a task runs in stretches. One of
scripts and actions runs beside the items; at an agent's node the task waits for a free place, and gives it back after.
Where a task is, is saved at every node, so it goes on after a stop or a pause.

### 4. Schedules

A schedule starts a task at the times of a crontab line (`cron = "0 2 * * mon-fri"`), read by the machine's clock with
cron's own rules. The owner chose this over settings of Sysmith's own: people and models know it, and it says both a time
of day and an interval. For a task of one step it has a short form: `command` with `on_fail`, `item`, `gaps` or `scout`.

- Only a driving process keeps the time. A time missed while none ran is made up for once. A new schedule waits for its
  next time.
- A task that is still under way is not started again.
- `sysmith task <name>` starts a task by hand, through the inbox when a drive runs.

## Alternatives considered

- **cron or systemd timers calling Sysmith.** They cannot act on a product that a drive holds, know nothing of its places
  and pauses, and are set up outside the product's repository.
- **Fixed kinds of scheduled job** (a command, an item). This was the first draft; the owner's wish that answers call
  other tasks and agents needs a graph, and Sysmith has one.
- **Agents of a task that change files.** Their work would reach the product past the checks and the review.
- **A task holds an agent's place from start to end.** Simpler, and it would stop all work while a script runs.

## Consequences

- A task's agents cost sessions beside the items. A wait for a place can be as long as a step of an item.
- Scripts beside an agent share the machine: a heavy one at night slows it.

## Built

Built with unit tests of the clock, and in `tests/drive.rs` a schedule whose command fails while an author works and
becomes one item, and a task in which a script's answer calls an agent, whose first answer calls another task and whose
second writes a work item. Not yet used on a product.

## Accepted

Accepted by the owner on 22 December 2026, after it was built.

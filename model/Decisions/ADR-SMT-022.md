---
type: ADR
id: ADR-SMT-022
name: "One Sysmith process drives a product, and runs independent items in parallel when the project enables it"
status: accepted
---

## Context

ADR-SMT-012 lets a person start `sysmith run` on one item and `sysmith drive` on the whole plan, and
nothing stops several of them running at once. Driving the first product on 19 December 2026 used that:
items were run in parallel by starting one `sysmith run` process for each, by hand, because
`sysmith drive` handles one item at a time. It worked, and it showed what separate processes cost:

- **No one sees the whole machine.** Nothing limits how many agents run. A Claude run and a local
  OpenCode run, beside a browser, used the machine's memory up, and Claude Code killed a run.
- **Claims outlive their run.** The killed run left its claim in the model, and the item could not
  start again. Telling a dead run from a live one needed a process-id file for each run.
- **Processes race for the product's checkout.** Claims, releases and commits of two runs met on
  git's index lock; commits now retry. One run's uncommitted claim was swept into another commit.
- **Parallelism depends on a person.** Which items are independent, and whether the machine can take
  another agent, was judged by whoever started the processes.

The owner's direction: "we should only run one instance and that instance should be able to
parallelise if possible and if enabled".

## Decision

### 1. One Sysmith process works on a product at a time

- `drive`, `run`, `plan` and `reconcile` take an exclusive lock on the product's state directory
  (`~/.local/state/sysmith/<product>/driver.lock`, an advisory file lock held for the life of the
  process). A second one exits with code 3 and names the process that holds the lock.
- `check` and `next` only read and take no lock.
- `sysmith run <item>` is a drive limited to that item (and, for a goal, its steps). It is the same
  code as `drive`, not a second path.
- **Every claim by Sysmith belongs to the process holding the lock.** A process that takes the lock
  therefore releases every claim by `sysmith` it finds, closes the unfinished attempts in the journal,
  and commits the releases. This replaces the process-id file of each run.

### 2. The one process runs items in parallel, when enabled

- **Off by default.** The number of runs at once is the smallest of:
  - `parallel` in `[drive]` of the project's `project.toml` (default 1). The project decides whether
    its items may run in parallel at all.
  - `parallel` in `[machine]` of the machine's `local.toml` (default 1). The machine decides what it
    can carry.
  - For each agent profile, `parallel` in the profile (default 1). A profile on a local model server
    with one slot keeps 1; a hosted model can take more.
- A planning round counts as a run, of the planner's profile.

### 3. Which items may run together

- The driver computes the actions as today (ADR-SMT-012), in the same order as `sysmith next`, and
  fills free places in that order. It is deterministic: the same model, configuration and journal
  give the same choice.
- **An item is started only if its write scope does not overlap the scope of a running item.** The
  scope is its kind's `writable` paths, narrowed by an optional `writes` list in the item's
  `Sysmith::WorkItem` metadata. The planner is asked to give `writes` for code items.
- **The project may declare paths as `shared`**, in `[drive]` of `project.toml` (the first product:
  `model/**`). Overlap there does not hold an item back. The model allows it because new ids are reserved for each item and the board lists what
  is in flight (ADR-SMT-021); a remaining conflict appears when the branch is merged, as now.
- An item that cannot start yet waits; nothing about it is written to the model or the journal.

### 4. Inside the process

- Each run is a worker thread with its own workspace, its own Syscribe client for that workspace,
  and its own journal connection (SQLite in WAL mode, as now).
- **Writes to the product's checkout are made one at a time**, under one lock inside the process:
  claims, releases, questions for the owner, marking merged items done, and their commits. Runs no
  longer meet on git's index lock. (The retry on that lock stays, for a person's own git commands.)
- When a run ends, the driver reloads the model, recomputes the actions and fills the free places.
  A run that waits on a person holds no place.
- The driver ends when nothing runs and nothing can start, as `drive` does today.
- **Agents end with Sysmith.** On an interrupt or a termination signal, Sysmith stops the agents it
  started before it exits, and each agent is also told by the kernel when Sysmith dies. Their claims
  and attempts are cleared by the next Sysmith process that takes the lock (decision 1).

## Alternatives considered

- **Separate processes that coordinate through the journal** (what exists). Rejected: no limit
  covers the machine, a dead process leaves claims that need process-id bookkeeping, and runs race
  for the checkout. The owner also asked for one instance.
- **A Sysmith service with a client protocol**, to which `sysmith run` sends a request while a drive
  is running. Deferred: the lock gives one instance without a server. While a drive holds the lock,
  `sysmith run` is refused with a message saying so. A service can come later if a person wants to
  add work to a running drive.
- **Overlap judged by the planner or an agent.** Rejected: Sysmith decides without a language model
  (ADR-SMT-012). The planner only declares `writes`; Sysmith compares paths.
- **Parallel on by default.** Rejected: what a machine can carry is not known in advance, and the
  incident that led to this ADR came from too many agents at once.
- **An async runtime.** Rejected for now: workers mostly wait on child processes, and threads are
  enough.

## Consequences

- To run items in parallel, a person enables it in two places, the project and the machine, and
  raises a profile's limit where the model server allows it. With the defaults nothing changes
  except the lock.
- A person can no longer start `sysmith run` beside a running `drive`. They stop the drive, or wait
  for it.
- Recovery after a crash gets simpler: taking the lock is the moment to clean up, and every claim by
  Sysmith without a lock holder is stale. Holding items back when memory runs short, and keeping an
  interrupted attempt's work, are left to a later decision.
- The process-id file of each run becomes unnecessary and is removed.
- Code items without `writes` share the scope of their kind (`stack/**`, `configurator/**` in
  the first product), so they run one after another until the planner gives narrower scopes.

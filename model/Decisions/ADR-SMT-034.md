---
type: ADR
id: ADR-SMT-034
name: "A run that is cut short goes on where it was, and the owner decides through an inbox while the drive runs"
status: accepted
amendments:
  - date: 2026-12-22
    by: claude
    reason: A session that ran out of time and goes on does not count as a visit; a rewritten or split item keeps its result and a rewritten one runs again; a result that a new run starts from is brought onto the branch as it is now. Approved by the owner after PI-EX-523 lost a try and its work.
    ref: PI-SMT-077#Q1
    kind: scope-change
---

## Context

From 19 to 22 December 2026 Sysmith drove the first product with a local model. The journal and the event
stream show where time and work were lost:

- **Interrupted work was thrown away.** A run kept its state in memory. On 22 December two restarts
  dropped a reviewed draft of PI-EX-525 (583 lines and seven findings).
- **The owner had to stop the drive to decide.** An answer is a write to the product's checkout, which
  the drive also writes. And the drive ended when nothing could start, so an answer waited for a
  restart: it stood still for 5.7 of about 42 hours.
- **Unfinished work was judged.** All 22 attempts that reached the time limit had no result file. Sysmith
  took what was there as the result and ran the checks, and often a review, on it.
- **Every held merge was Sysmith's own doing.** The four results that "did not merge cleanly" all edited
  their own item's file, where Sysmith's claim stood on the product's branch.
- **An agent killed a process that was not its own**, a Syscribe server, and the steps after a merge
  were lost.
- **An item was planned on something that did not exist** (PI-EX-524 on an importer that could not
  yet write the accepted forms).

## Decision

### 1. The walk is saved at every step

The state a walk carries (its node, visits, result, findings, reviews, outputs) is saved in the state
folder before each node; its result stays at a hidden ref. The next run of the item:

- goes on at the same node when the run was cut short, with the files its agent had written, unless they
  break the item's scope;
- goes on from its result, at the graph's start, when the run ended on its own (attempts used up, a
  question to the owner), when the item's text or the graph changed, or when it was cut short more than
  five times at one node;
- starts afresh when there is no result, or its commits are gone.

A run that goes on after being cut short is the same run: its budget is not asked for again. A planning round
is not saved. An item that the workflow gives a new text or splits keeps its result, and one with a new text runs again. A
result that a new run starts from is first brought onto the product's branch as it is now, unless the two conflict.

### 2. An inbox for the owner's decisions

`sysmith answer`, `accept` and `send-back` put a small file in the state folder's `inbox/`; the driving
process applies it within about a second, under the lock it writes the checkout with, and leaves a reply
that the command prints. Without a driving process the command applies the decision itself. `pause`, `resume`
and `stop` set one control file, read between steps.

These commands refuse to run inside an agent's session. That prevents mistakes; it is not a barrier to an
unconfined agent.

### 3. A drive can stay

`sysmith drive --stay` does not end when nothing can start. It waits for a decision or a change of the
product (a commit, a result branch, an edit), reads the configuration again and goes on. An item that stopped
is run again only when something about it changed: its element, its held result, its saved walk, the factory's
configuration, or, for a goal, the state of its items.

### 4. An author that runs out of time goes on

An attempt that reaches its time limit without a result file gives the verdict `unfinished` and returns to its
node with its files, at most twice in a row; then the checks judge what is there. It is the same try at the work, so it does not count as a visit. (Amended on
22 December 2026.)

### 5. The claim is released before the merge, and a real conflict goes back to its author

If the result still conflicts, it is brought onto the moved branch with the conflicts marked, and goes back to
the lead author with the verdict `conflict`; the checks and the review judge it again. After two such rounds it
is held, as before (ADR-SMT-033).

### 6. Agents signal only their own processes

Where Sysmith does not use bubblewrap it starts an agent under a Landlock rule that scopes signals to the
agent's own process tree. This needs no privilege. On a kernel older than 6.12 nothing changes.

### 7. Plans say what they need

A proposed item lists in `needs` the paths and element ids that must exist, and Sysmith checks them. The planner
sees how long a session is and what recent items took, and both the planner and the reviewer of a plan are told
to open what an item builds on.

## Alternatives considered

- **A Unix socket** answers at once, but a decision sent while no drive runs would be lost.
- **HTTP or MCP** suit a phone or another agent. They can come later as front ends that write to the same inbox,
  so the rules stay in one place.
- **Watching the model for edits only.** It cannot carry a pause, and an edit can collide with the drive's own
  commits.
- **Rebasing a result** instead of sending it back: ADR-SMT-033 refused it because it changes what was reviewed.
  Here the changed result is reviewed again.
- **A longer time limit.** It moves the cut and does not remove it.

## Not decided here

- What an unconfined agent may read and write. `sandbox = "none"` stays the owner's choice.
- Running the checks again after a clean merge onto a branch that moved.

## Consequences

- Stopping a drive costs at most the current step, and its files are kept.
- Items, not runs, own their results: the state folder now holds something worth keeping between runs. If it
  is lost, an unfinished item starts again, as before.

## Built

Built in commit 7843c0d4fc7d. `tests/drive.rs` runs the real binary with a scripted agent: a drive killed with SIGTERM and with
SIGKILL goes on with the files and findings; a result that edits its own item merges; a conflict is resolved by
the author and reviewed again; an author out of time goes on before the review; answers, `accept` and
`send-back` work while a drive stays; pause, resume and stop. Unit tests cover the signal rule, the replaced
Syscribe server and `needs`.

## Accepted

Accepted by the owner on 22 December 2026, after it was built.

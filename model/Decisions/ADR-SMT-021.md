---
type: ADR
id: ADR-SMT-021
name: "Agents message each other through the model: questions addressed to a role, answered by a fresh step of that role, and a board of what is in flight"
status: accepted
---

## Context

So far agents never talk to each other. An agent gets a brief, hands back a result file and its
changes, and anything it is unsure of becomes a question for a person (ADR-SMT-013). Driving
the first product on 19 December 2026 showed where that is too narrow:

- **A cheap agent asks a person what a stronger agent could answer.** The coder is Qwen on the
  owner's own machine; the architecture was written by Claude. A coder unsure what an ADR or an
  interface means should be able to ask the architect, not wait for the owner.
- **Items running at the same time cannot coordinate.** PI-EX-003 and PI-EX-004 ran in parallel.
  The planner had to forbid one of them to write ADRs, and in the second round it reserved ADR ids
  for two items, because each workspace is its own clone of the model and Syscribe's next-id
  gives both the same id. Neither agent could see what the other was doing.
- **The owner asked** whether one agent can message another, then asked to consider it.

Whatever is added must keep what the current design protects: every hand-over is written down and
can be reviewed, Sysmith has no language model of its own and decides deterministically
(ADR-SMT-012), a run can be resumed from the model alone, an agent never judges its own work, and
one agent cannot talk another past a check.

## Decision

Two channels, both through the model and mediated by Sysmith. No agent ever addresses another
agent's running session.

### 1. Questions to a role

- An agent may address a question to a **role** of the product (for example `architect`) instead
  of a person. It returns it in its result file as
  `{"text": "...", "to": "architect", "recommended": "..."}`. A question with no `to` goes to a
  person, as now.
- Which roles can be asked, and which agent profile answers for each, is configuration:
  `[role.<name>]` in `kinds.toml`, naming a profile and a template. A role that is not configured
  is refused when the result is read, and the question goes to a person instead.
- Sysmith records the question on the asking item with `answerBy: any`, and the asker's item waits.
  An answering step is then a work item like any other step: Sysmith briefs a **fresh** session of
  the role's profile with the question, the asking item and its context. It may read the model and
  references, may not change any file, and writes its answer to its result file.
- Sysmith writes the answer into the question with the answering role as actor, and the asking item
  is released. Its next attempt's brief contains the answer.
- The answering agent may decline: "this needs the owner". The question is then re-addressed to a
  person, with the agent's reason.
- **Limits.** A question reserved to a person stays with a person (`answerBy: human`): approvals,
  acceptance of ADRs, and anything the policy names. An answer is advice, never a decision of
  record: if it amounts to a new decision, the answering role must say so, and the decision is
  written as a proposed ADR by a model-work item. An item may ask at most a configured number of
  questions per attempt (default 3), and an answer cannot itself be a question to another role, so
  that agents cannot chain each other.

### 2. A board of what is in flight

- Before an attempt, Sysmith adds to its brief what the other running attempts of the product are
  doing: their items, the paths their kinds may write, and the ids Sysmith has reserved for them.
- **Ids are reserved by Sysmith, not discovered by agents.** Before an attempt that may create
  elements, Sysmith reserves a block of ids per element prefix in its journal, above the highest
  id in use and above every block still reserved, and puts the block in the brief. The agent uses
  only those ids. The scope check (ADR-SMT-010) refuses a result that creates an element with an id
  outside its block.
- The board is computed by Sysmith from its journal and the model. Agents do not write to it.

### What is not decided here

- **Live messages between running sessions.** Not adopted. See the alternatives.
- **A synchronous consult**, where an agent calls a tool during its session and waits while
  Sysmith runs the answering step. It saves restarting the asker, but holds its session open,
  needs the silence limit to pause, and only some ecosystems would support it. It can be added
  later behind the same configuration; the first version restarts the asker with the answer.

## Alternatives considered

- **Live messaging between running agents**, such as a mailbox tool each session can send to and
  read from. Rejected: the order of messages would depend on timing, so a run could not be
  repeated or resumed from the model; messages would bypass the checks, letting one agent tell
  another that a check does not matter; a prompt injection in one workspace could reach every
  other agent; and the agents are of different ecosystems with no common channel.
- **Keep sending every question to a person.** Simplest, and the current behaviour. Rejected as the
  only route: it makes the owner answer what the architecture already says, and it wastes the
  difference in cost between a local model and a frontier model.
- **Let the asking agent call the stronger model itself**, as a tool. Rejected: the answer would not
  be recorded in the model, the asker would be judging which answers to trust, and the cost would
  not be attributed to a role.
- **Solve id clashes at merge time** by renumbering a result's new elements. Not chosen: renumbering
  must rewrite every reference, including those in prose, and a review branch would change after
  it was judged. Reserving ids up front avoids the clash.
- **Run items that may create elements one at a time.** Rejected: it gives up the parallel runs that
  made the first product's early rounds fast.

## Consequences

- A new kind of step, the answering step, with its own template, attempt record and usage. It is
  cheap compared with a person's time, but it is not free: the usage report shows it per role.
- Briefs grow by the board. It must stay short: items and paths, not their content.
- The asker's attempt count is not charged for waiting on an answer.
- Syscribe's policy must allow answers by agents on questions marked `answerBy: any`, while
  `human_only_answers = true` keeps every other question for a person. Both models already have
  that setting.
- PI-SMT-032 (rolling planning) and the scope check gain the id blocks; the planner reserves ids
  through Sysmith instead of in prose, as it had to in the second round of the first product.

---
type: ADR
id: ADR-SMT-012
name: The orchestrator works out what to do next, writes it into the model, and computes each action from the model
status: accepted
---

## Context

The orchestrator has to answer one question again and again: given the project as it stands, what
should happen now? ADR-SMT-003 says code answers it, not an LLM. This decision says how.

The answer has two halves. The first is **planning**: working out what work is needed to reach
the project's goals and writing it down. The second is **dispatch**: among the work written down,
which item, which step of its pipeline and which attempt. A third output is easy to forget: what
is *not* moving, and whose turn it is.

## Decision

**One decision function**

- Sysmith computes the next actions with a function of three inputs and nothing else: the model
  at a given commit, the project's configuration, and the recorded verdicts. It keeps no plan of
  its own between decisions.
- The function is run again after every event: an agent finishes, a check reports, a person
  changes the model. Running it twice on the same inputs gives the same actions. This is a
  reconciling loop: the model says what is wanted, the verdicts say what has been reached.
- `sysmith next` prints what it would do and why, and changes nothing. `sysmith run` evaluates it
  for one goal or one step. The later `sysmith serve` evaluates it for every goal at once.

**Which work item**

- Readiness comes from the model, through Syscribe's own query for the next item
  (ADR-SMT-001): a leaf item that is not done, not
  claimed by someone else, has every blocker met and has no open question for a person.
- Sysmith adds what the model cannot know:
  - the item's task kind is defined (ADR-SMT-004);
  - the kind's **entry conditions** hold. An entry condition is a query over the model declared by
    the kind, for example "every requirement this item achieves is approved";
  - an agent profile for the first step is available, within the capacity configured for its
    model endpoint.
- Among ready items, the order is the model's own. Sysmith adds no priority scheme.

**Which step**

- A work item's position in its pipeline is *derived*: it is the first step whose gate has no
  passing verdict for the item's current inputs. Nothing stores "current step".
- A verdict is tied to the commits and the model revision it judged. When those change, the
  verdict no longer counts and the step is due again.
- A step is one of three sorts: an agent produces something, a check judges something, or a
  person decides something. All three end in a verdict in the common format.

**Which attempt**

- Within an agent step, the attempt policy (ADR-SMT-011) decides between another attempt, the
  next profile on the ladder, and escalation.

**Waiting on a person**

- A step that needs a person is a state, not a pause. Sysmith records in the model what is needed
  (a question on the work item, or an artefact left at a status only a person can advance),
  releases its claim, and moves on to other work.
- When the person acts, the model changes, and the next evaluation finds the item ready again.
- Every item that is not ready is reported with its reason and whose turn it is: a person, an
  agent, or another item.

**Planning: from the owner's goal to written next steps**

- The owner gives the orchestrator **high-level goals**. A goal is recorded in the model, so it
  is visible and reviewable like everything else. The owner does not have to break it down.
- A goal may be as large as a complete product. **Goals nest**: a planning step may propose
  sub-goals as well as steps, and each sub-goal is planned in its turn. Nothing is planned in
  detail before it is near.
- For a goal that is not complete, the orchestrator **launches an agent to work out the next
  steps**. This is a planning step: its brief is the goal and the current state of the model, and
  its output is proposed work items, each of a task kind the project defines.
- The orchestrator checks the proposal before anything is written: valid in the model, linked to
  the goal, of a defined kind, no dependency cycle, no duplicate of existing work. It then writes
  the work items into the model as one change, all of them or none (ADR-SMT-001), with their
  origin: the goal, the planning step and the model
  revision it was derived from.
- Planning is **rolling**, not done once. The planning agent is asked for the next steps, not for
  the whole route. The orchestrator plans again when the written steps are finished, when one of
  them is escalated, or when a person changes the goal.
- The orchestrator then **drives the written steps to completion** through dispatch, below, and
  returns to planning until the goal is complete.
- A goal is **finished** when the model says its work is done and a planning step, asked again,
  proposes nothing further. A top-level goal is then **complete** only when a person confirms
  it, unless the project's configuration says that no confirmation is needed. A sub-goal needs
  no confirmation unless the project asks for one.
- **Gap rules** complement the planning agent for gaps that need no judgement. A gap rule is
  declared by the project: a query over the state of the model, such as "a requirement with no
  test case", and the kind of work item to write when it matches. Like task kinds, they are data.
- Writing work is repeatable: the same goal state does not produce the same work item twice.
- Whether work the orchestrator writes may start at once or needs the owner's approval first is a
  policy of the project. A person can always edit, reorder or delete what was written, and can
  add work items directly.
- `sysmith run <PI-id>` on a goal plans and drives it, one step at a time, until it is complete,
  waits for a person or is escalated. On a single step it runs that step. `sysmith plan` only
  plans; `sysmith next` only reports.

## Alternatives considered

- **Store each work item's current state in the journal and advance it.** Rejected: stored state
  drifts from the model when a person edits it, and recovery after a crash needs special code.
  Deriving the state makes a restart and a normal step the same thing.
- **A workflow engine with a persisted program counter.** Rejected for the same reason, and
  because the model is edited by people outside any workflow.
- **Sysmith's own priority and scheduling rules.** Rejected for now: the model already orders
  work, and a second ordering would have to be explained to every user.
- **An LLM decides what to do next.** Rejected in ADR-SMT-003 for the loop itself. An LLM
  proposes work only inside a planning step that the loop launches and whose output it checks.
- **Only select among existing work items; leave creating them to people or to a later
  release.** My first version of this decision. Rejected by the owner: an orchestrator that cannot
  work out what is missing is only a dispatcher.
- **Keep the orchestrator's plan in the journal.** Rejected: the plan is project state, and
  belongs in the model (ADR-SMT-002).

## Consequences

- The decision function is pure, so it is tested with tables of inputs and expected actions, and
  `sysmith next` can explain any decision.
- Sysmith must be able to tell which verdicts still apply. That requires every verdict to record
  what it judged.
- Losing the journal loses verdicts, so steps are repeated. That costs time, not correctness.
- Planning agents put an LLM's judgement into the plan, though not into the loop. The checks on a
  proposal catch malformed plans, not unwise ones; the owner's view of the written plan does.
- A planning agent that stops too soon would end a goal early. A person's confirmation of a
  top-level goal is the guard, and it is one more thing waiting on a person.
- Nothing here bounds the total usage of a goal; budget limits are left open (ADR-SMT-018). The
  stops are the attempt limits, the limit on planning rounds without progress, and a person.
- A plan written by the orchestrator can be wrong or excessive. Spec-driven tools in 2026 were
  criticised for turning small changes into many tickets. Gap rules should be few, and the gate
  policy lets a person see proposed work before it runs.
- Gap rules and entry conditions need a small query form over the model. Its shape is part of the open question
  on PI-SMT-002.
- Where Sysmith's own model writes are committed, so that other workers and people see them, is
  an open question on PI-SMT-007.

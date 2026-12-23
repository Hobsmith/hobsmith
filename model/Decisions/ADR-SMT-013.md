---
type: ADR
id: ADR-SMT-013
name: "Driving an agent: a built brief in, an event stream and a result file out"
status: accepted
---

## Context

Sysmith drives agents it did not write (ADR-SMT-005), from weak local models to frontier agents
with their own tools (ADR-SMT-007). It needs one way to tell any of them what to do, to know what
they are doing, and to learn how it ended, without depending on the wording of an agent's replies.

## Decision

**In: a brief that Sysmith builds**

- The brief for a step is assembled by Sysmith, not written by another agent. Its parts are:
  - the step's instructions, from the task kind's definition;
  - the briefing for the work item from the model, through Syscribe's own briefing query
    (ADR-SMT-001);
  - what the agent may and may not edit;
  - the checks that will judge the result, and the subset it can run itself;
  - on a retry, the failure digest (ADR-SMT-011);
  - how to report the outcome.
- The instructions are a template owned by the project. The **prompt version** recorded with an
  attempt identifies the template and its content.
- The same brief is given to any agent. An adapter may place it differently, as a prompt, a file
  or both, but does not rewrite it.

**During: supervision from outside**

- An adapter starts the agent and passes on its events as they happen. Sysmith stores the raw
  stream and reads from it only what it needs: activity, usage and the end of the run.
- Sysmith stops an agent that exceeds its limits (ADR-SMT-005) or that produces no event for a
  configured time.
- Sysmith does not steer an agent mid-run in the first version. Feedback goes into the next
  attempt.

**Out: a result file, then the workspace**

- The agent ends by writing a small **result file** at a path named in the brief, in a format
  Sysmith defines. It states one of: finished, or blocked with a reason. It may add questions for
  a person and notes for the next attempt.
- The result file is a claim. Sysmith judges the workspace: a "finished" with failing checks is a
  failed attempt.
- A missing or malformed result file is read according to how the agent ended. After a normal
  exit it is treated as finished without notes, and the workspace is judged. After an abnormal
  exit, or a stop by Sysmith, the attempt is recorded as an agent error or a limit reached, and
  the workspace is not judged.
- Where an ecosystem's agent can return its final output in a declared structure, the adapter
  may use that in place of the file (ADR-SMT-015). What it carries is the same.
- Questions in the result file become questions on the work item in the model.
- Notes are handed to the next attempt of the same step, and to no one else.

**One mechanism for every sort of agent step**

- Working agents, checking agents (ADR-SMT-010) and planning agents (ADR-SMT-012) are all driven
  this way. Only the content of the result differs: a checking agent's carries its findings and
  verdict, a planning agent's its proposed work items. For those two, a missing or malformed
  result is a failed step, since there is nothing else to judge.

**Sessions**

- A step's context policy says whether a new attempt starts a fresh session or continues the last
  one (ADR-SMT-011). Steps with different roles never share a session (ADR-SMT-006).

## Alternatives considered

- **Parse the agent's final message for its outcome.** Rejected: wording differs between agents
  and models, and weak models do not follow output formats reliably. A file is something every
  coding agent can write.
- **A tool or MCP call through which the agent reports to Sysmith.** Deferred: it needs each agent
  to support the same tool mechanism. The result file can be replaced by it behind the adapter.
- **Let an agent write the brief for the next agent.** Rejected as the default: it puts an LLM in
  the control path. A project can still define a step whose output is a document that a later
  step is briefed with.
- **Steer the agent during the run** with injected messages. Deferred: few headless modes support
  it, and ACP would be the place to add it.

## Consequences

- Any agent that can read a prompt, edit files and write one more file can be driven.
- The quality of a run depends heavily on the brief template, so templates are versioned and the
  benchmark (PI-SMT-017) compares versions.
- Because adapters do not rewrite the brief, tuning for a weak model is done in the template and
  the profile, where it is recorded.
- An agent that emits nothing during a long build or test run could be stopped as silent while
  healthy. Adapters report tool activity as events, and the silence limit is set per profile.
- An agent that reports blocked when it is not costs a person's time. The rate is visible in the
  journal.

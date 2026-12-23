---
type: ADR
id: ADR-SMT-010
name: "Checks are declared by the project: commands, checking agents and people; agents may write them"
status: accepted
---

## Context

A product is made of components, each built and checked in its own way and environment. The
factory also produces artefacts that are not code. Sysmith must not assume a programming language
or a build system, and a pass must mean something.

Two things argue for agents having a part in checking. Declaring by hand how every component is
built and tested is the price of not assuming a language, and it is work an agent can do. And a
reviewer with a clean context finds real defects: one vendor reports about two per pull request,
more than half of them severe (Cognition, April 2026). Against that, agents that judge approve
too readily, and the content being judged can carry text aimed at the judge.

## Decision

**Three sorts of check, one verdict format**

- A check is declared by the project and is one of:
  - a **command**, with an environment, run by Sysmith;
  - a **checking agent**: an agent step that examines the result and returns findings and a
    verdict;
  - a **person**.
- All three report in the common format (ADR-SMT-004). Sysmith's code knows nothing about the
  language or build system behind a command, nor about what a checking agent looks for.
- Checks are declared for components and for artefact kinds. For a task, Sysmith runs the checks
  of whatever the task affects, then the product-level checks.

**Checking agents**

- A checking agent runs under an agent profile different from the author's, in a session of its
  own (ADR-SMT-006), and is given the commit of record, not the author's workspace or session.
- It may read, search and run things within its own sandbox. It changes nothing: its output is
  findings and a verdict.
- A checking agent's failing verdict fails the gate on its own.
- A checking agent's passing verdict does not pass a gate on its own. A command or a person must
  also pass it (ADR-SMT-004).
- Its findings go to the author's next attempt as part of the failure digest (ADR-SMT-011), and
  to the reviewer.
- The content it examines is untrusted input: it may contain text written to sway a reviewer.
  The checking agent's brief says so, and its verdict never stands alone for that reason.

**Agents may write the checks**

- Working out how a component is built and tested, and writing the check definitions for it, is
  work an agent can do: a work item of a task kind the project defines, like any other.
- A check definition written or changed by an agent is itself judged before it is used, and by
  default needs a person's approval, because it will judge everything after it.
- Once accepted, a command check runs the same way every time. The agent's judgement went into
  writing it, not into each run.
- An agent cannot change the checks that judge its own work: check definitions and the files
  they name are outside its task kind's writable paths.

**Running checks**

- **Baseline first.** Before an agent starts, the task's checks must have passed on the base
  commit. A verdict already recorded for that commit is used; otherwise Sysmith runs them. A
  failing baseline is reported and the task does not start, because a later failure could not be
  attributed to the agent.
- **Checks the agent can run itself.** A check definition says whether the working agent may run
  it inside its own sandbox. The brief lists those, so that simple failures are found without a
  full run. Only the run Sysmith performs on the commit of record counts.
- **Unreliable checks.** A command check that fails on the commit of record is run once more
  before the attempt is failed. A check that gives different results on the same commit is
  reported as unreliable and its failure is not counted against the attempt.
- A check that produces an empty or missing report, where one is required, fails.

**Changed content that no check covers is a failure**

- This is scoped to what the attempt changed. A waiver is possible; it is recorded with its
  reason and shown to the reviewer.
- For code, the component's checks supply a coverage report in a standard format (lcov or
  Cobertura) and Sysmith compares it with the diff.
- For artefacts in the model, such as a requirement or a design element, "covered" means what
  the model's own validation says: it is valid, it is linked to what it derives from or
  satisfies, and what it requires to be verified has something that verifies it.

## Alternatives considered

- **Commands only**, as in the first version of this decision. Changed by the owner: agents
  should do checking.
- **A checking agent's verdict alone can pass a gate.** Not adopted. Evaluating agents approve
  too readily (one vendor reports an untuned one "talks itself into approving"; one study found
  LLM judges scoring above human experts), the author can address the judge through the content
  being judged, and the verdict is not repeatable. It would also amend ADR-SMT-004.
- **A checking agent that runs the build and tests and reports the outcome**, in place of
  declared commands. Rejected: the verdict would rest on the agent's account of what happened.
  The agent writes the command check instead, and Sysmith runs it.
- **Originally proposed: "code that no check covers is a failure, not a pass".** Kept in intent,
  amended in form. As a whole-repository line-coverage gate it stalls on code that cannot be
  covered, invites tests without assertions, and needs per-language tooling.
- **Mutation testing as a gate on every task.** Deferred: it is the stronger signal of test
  quality, but slow and per-language. It suits a release gate or a stricter level of rigour.
- **Built-in knowledge of common build systems.** Rejected: it contradicts the principle and
  would never be complete.

## Consequences

- For artefacts where no command says much, such as a design, a gate needs a person as well as
  a checking agent. That limits how far non-code work runs unattended.
- A checking agent costs a second agent run for each attempt it judges. Usage tracking
  (ADR-SMT-018) shows what that buys.
- Checks written by agents can be wrong in ways that pass everything. A person's approval of a
  new check is the guard, and it is one more thing waiting on a person.
- Nothing here checks maintainability by rule. A checking agent can look for it; architecture
  conformance rules can be added as command checks; a person's review remains necessary.
- How components, checks, environments and levels of rigour are specified is the open question
  on PI-SMT-002, and the first milestone needs an answer.
- A component with no coverage tooling needs either a waiver policy or another form of evidence.

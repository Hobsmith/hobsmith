---
type: ADR
id: ADR-SMT-015
name: Reuse what ecosystems and existing tools provide; build only what is Sysmith's own
status: accepted
---

## Context

Each AI ecosystem already ships an agent loop, sign-in, session handling, compaction, sub-agents,
a sandbox, hooks, instruction-file and skill formats, and usage reporting. Outside the ecosystems
there are protocols for driving agents, model gateways, sandbox runtimes, local model servers and
coverage tools. The owner's principle is to use these and not reinvent them.

Research in December 2026 looked for an existing orchestrator to build on, and for what none of
them does.

## Decision

**Sysmith builds only what nothing else provides**

- working out what to do next from the Syscribe model, and writing it down (ADR-SMT-012);
- building the brief for a step (ADR-SMT-013, ADR-SMT-016);
- judging a result independently of the agent that produced it (ADR-SMT-007, ADR-SMT-010);
- the gates where a person decides;
- the record of attempts (ADR-SMT-002), and the record and report of usage across ecosystems
  (ADR-SMT-018);
- the layout of a product's top-level repository and the commands that create and maintain it
  (ADR-SMT-019);
- generating agent assets in each ecosystem's form from one source, and checking them
  (ADR-SMT-017). The formats themselves are reused.

**Sysmith reuses, from each ecosystem**

- its agent and agent loop, through its headless mode, SDK or protocol;
- its sign-in and its own accounting of usage;
- its session handling, compaction, caching, code search and sub-agents;
- its sandbox and network rules, as the means of containing the agent where the profile's
  containment level can be met that way;
- its hooks, structured final output, instruction files, skills and agent definitions
  (ADR-SMT-017).

**Sysmith reuses, from outside the ecosystems**

- a common protocol for driving agents, supported from the start alongside each agent's own
  command-line mode (ADR-SMT-005);
- an existing model gateway for usage accounting and local models; Sysmith does not build one;
- an existing sandbox runtime; Sysmith selects and configures it;
- existing local model servers;
- standard report formats for tests and coverage, and existing tools that compare coverage with
  a diff;
- SQLite for the journal, and published naming conventions for traces where Sysmith emits them.

**Rules for reuse**

- Before Sysmith implements a capability, the design records which existing tool was considered
  and why it was or was not used.
- A reused ecosystem feature is reached through that ecosystem's definition and capabilities
  (ADR-SMT-014), never by name in the orchestration, so no vendor becomes a dependency of the
  factory.
- Reuse stops where it would move the system of record or the verdict out of Sysmith's hands:
  project state stays in Syscribe, and the checks that decide a pass run outside anything the
  agent or its ecosystem controls.
- Every external tool Sysmith relies on is pinned, checked at start-up and recorded with each
  attempt.

**Where Sysmith deliberately does not use what an ecosystem offers**

Each of these follows from the third rule above: the limit or the verdict must not depend on the
agent being limited or judged.

- An agent's own limit flags. Sysmith enforces time limits from outside (ADR-SMT-005).
- An ecosystem's own worktree option for the agent's workspace. It shares the repository's
  `.git` with the agent (ADR-SMT-009).
- An agent's own statement that it is done. Sysmith judges the workspace (ADR-SMT-013).

A further exception is added to this list when it is made, with its reason.

## Alternatives considered

- **Build on an existing orchestrator.** Considered and not chosen as a base:
  - OpenAI's Symphony is a published specification with a poll, reconcile, dispatch loop, close
    to ADR-SMT-012. It keeps state in memory, targets one ecosystem's agent, and puts commits,
    approvals and sandboxing out of scope. Its loop design is borrowed.
  - Bernstein is the nearest in spirit: no model in the scheduler, many agent adapters. It is a
    Python program in beta with one maintainer, and keeps its own state format, which conflicts
    with Syscribe as the system of record. Its ideas are borrowed.
  - Others surveyed were tied to a cloud sandbox or no longer maintained.
- **Build everything in Sysmith** for uniform behaviour. Rejected by the owner, and it would lag
  every ecosystem permanently.
- **Rely on one ecosystem's full stack.** Rejected in ADR-SMT-014.

## Consequences

- Sysmith has many external dependencies, several of preview grade in December 2026: the ACP
  client library was releasing several times a week, a standalone sandbox runtime was a research
  preview, and one ecosystem's ACP server was in public preview. Pinning and the benchmark
  (PI-SMT-017) are how regressions are caught.
- Behaviour differs between ecosystems because their own tools differ. Sysmith reports the
  difference; it does not hide it.
- An ecosystem's sandbox is not always a security boundary: one vendor's documentation says so
  of its own and recommends a container or virtual machine. Protected judging (ADR-SMT-007) does
  not rely on it.
- Which gateway, sandbox runtime and driving protocol are used first is settled by trial in
  PI-SMT-003 and PI-SMT-008.

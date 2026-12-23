---
type: ADR
id: ADR-SMT-007
name: An agent's freedom is a setting of its profile; the judging of its work is always protected
status: accepted
---

## Context

Sysmith must be able to launch powerful agents: ones that sign in to their own vendor, use cloud
models, search the web, call MCP servers or install dependencies. Limiting every agent to a local
model behind a proxy would cripple the factory. At the same time an agent runs code it wrote, may
read text that carries injected instructions, and its work is judged by checks that also run code
it wrote.

Two things need separating: what an agent is allowed to do, which the owner wants open to
configuration, and what protects the judging of its work, which must not depend on how much the
agent was trusted.

## Decision

**What an agent may do is a containment level, set per agent profile**

- Each agent profile (ADR-SMT-006) names a **containment level**. The project defines the levels
  it uses. Sysmith ships examples, which cover at least:
  - *gateway only*: no network except a model gateway that Sysmith controls, which holds the
    credentials. Suited to local models and to stricter levels of rigour.
  - *listed hosts*: network access to named hosts, such as a model vendor, package registries or
    an MCP server. The agent may hold its own credential.
  - *open*: unrestricted network access, with the agent's own tools and credentials.
- A containment level also says which credentials and which extra tools an agent is given.
- A project may restrict which levels its task kinds accept, for example by level of rigour.
- The containment level an attempt ran under is recorded with the attempt and shown to the
  reviewer.
- Sysmith does not pick a level silently: a profile without one is refused.

**What is always protected, at every level**

- The agent works in its own workspace and cannot write Sysmith's copy of any repository, another
  attempt's workspace, the journal or the model outside what its task kind allows.
- Sysmith, not the agent, inspects the diff, creates the commit of record and runs the checks
  (ADR-SMT-009, ADR-SMT-010).
- **Checks run outside the agent's sandbox, and in a sandbox of their own**, because they execute
  code the agent wrote. A check sandbox holds no credentials and cannot reach Sysmith's state.
- Sysmith never runs git, hooks or build steps in a directory the agent could write, outside a
  sandbox.
- Time and cost limits are enforced by Sysmith (ADR-SMT-005).

These do not limit what an agent can do in its workspace. They limit what its output can do to
the verdict.

**Mechanism**

- The sandbox is an interface (ADR-SMT-005). The first implementation is a rootless container on
  the same machine. Network rules are enforced by how the sandbox is built, not by asking the
  agent.
- Where a model gateway is used, it holds the model credentials and logs usage.
- The agent interface does not require the agent to run on the same machine. An agent that runs
  elsewhere and returns its work can be wrapped later; its result is judged in the same way.

## Alternatives considered

- **Originally proposed: "the sandbox has no network access except the model endpoint", for every
  agent.** Kept as one containment level, no longer the only one. As a fixed rule it excludes
  agents with their own sign-in, web tools or MCP servers, and it has no clear meaning when the
  model endpoint is a public API.
- **My first amendment: a model gateway as the only exit for every agent.** Rejected by the
  owner for the same reason.
- **No containment at all: run agents directly on the host.** Rejected: workspace isolation and
  protected judging cost an agent nothing it needs, and without them a pass cannot be trusted.
- **Run checks on the bare host.** Rejected: in 2026 several coding agents had sandbox escapes
  through "write-then-execute", where the agent writes a file that a trusted tool outside the
  sandbox later runs (reported by Pillar Security and the Cloud Security Alliance).

## Consequences

- At the *listed hosts* and *open* levels, workspace content can leave the machine, and injected
  instructions can make an agent send it somewhere. A credential given to the agent can be
  misused by it. The project accepts this per profile; Sysmith makes the choice visible and does
  not prevent it.
- With an agent that calls its vendor directly, Sysmith sees only the usage the agent reports,
  and enforces cost limits from that. A gateway gives an independent count.
- At the *gateway only* level, dependencies must be in the sandbox image or a local mirror.
- An allow-listing proxy is itself attack surface: one agent's proxy had a hostname bypass in
  2026.
- Which levels the first milestone implements, whether work may go to a cloud model, and whether
  the gateway is an existing product or part of Sysmith, are open questions on PI-SMT-008.

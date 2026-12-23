---
type: ADR
id: ADR-SMT-014
name: AI ecosystems are first-class and can be mixed within one project
status: accepted
---

## Context

Sysmith will be used to build complete products, and its owner must be able to use different AI
ecosystems, such as GitHub Copilot, OpenAI's ChatGPT and Codex, and Anthropic's Claude, as well as
local models. ADR-SMT-005 says how an agent is wrapped and driven. An ecosystem is more than its
agent. It brings together:

- its own agent or agents, tuned for its own models;
- its own way of signing in, often a subscription sign-in and not an API key;
- its own models, and its own accounting of usage: tokens, cost, or a quota of requests;
- its own conventions, such as the instruction file its agent reads from a repository;
- sometimes its own place of execution: an agent that runs in the vendor's cloud against a
  repository and returns a branch or a pull request.

## Decision

- An **ecosystem** is a named provider that Sysmith is configured with. Its definition states:
  - how its agent is started: a local command, a protocol such as ACP, or a remote service;
  - how it signs in, and which credential it uses, by reference;
  - which models it offers;
  - how usage is reported, and in what unit;
  - which **capabilities** it has: an event stream, reported cost, a spending cap of its own,
    resuming a session, running under a restricted network, running without a person present.
    Listing a capability describes the ecosystem; it does not make Sysmith enforce anything. In
    particular Sysmith sets no limit on spend (ADR-SMT-018).
- An agent profile (ADR-SMT-006) names an ecosystem. A project may use several ecosystems, and a
  single pipeline may mix them, for example an author in one and a reviewer in another.
- **The brief is the same for every ecosystem** (ADR-SMT-013). An ecosystem's adapter may deliver
  it in that ecosystem's own form, for instance as the instruction file its agent reads, without
  changing what it says. Sysmith does not maintain per-ecosystem instruction files in the
  product's repository by hand.
- **Capabilities are optional.** Sysmith works with the least an agent can do: take a brief, edit
  files, stop. Where a capability is missing, Sysmith does the job itself if it can (it enforces
  time limits from outside) or records that it could not (cost unknown). A step may require a
  capability, and a profile that lacks it is then refused for that step.
- **An ecosystem's agent is a worker for one step.** Sysmith does not hand control of the plan to
  an ecosystem's own task or multi-agent features. Inside a step the agent may use whatever its
  ecosystem offers, including sub-agents, within its containment level (ADR-SMT-007).
- **Remote agents fit the same interface.** For an agent that runs in a vendor's cloud, the
  adapter hands over the base commits and the brief and receives a branch. Sysmith inspects,
  commits and checks the result exactly as for a local agent. This is not in the first milestone.
- **Credentials stay out of the record.** Sysmith refers to a sign-in by name. No credential is
  written to the model, the journal, a brief or a log.
- Usage is recorded in the unit the ecosystem reports, with cost where it is known, so that
  subscription-based and metered ecosystems can both be accounted for.

## Alternatives considered

- **One agent for everything, switching only the model behind it.** Not sufficient: it gives up
  each ecosystem's own agent, which is tuned for its models, and subscriptions that only that
  agent can use. It remains available as one ecosystem among others.
- **My earlier wording in ADR-SMT-005: one adapter per model class (local, frontier).** Replaced:
  the unit that varies is the ecosystem, not the class of model.
- **Support only ecosystems that speak a common protocol (ACP).** Rejected as the only route.
  ACP is supported from the start alongside each agent's own command-line mode, and the route
  for each ecosystem is chosen by trial (ADR-SMT-005, PI-SMT-003). In December 2026 its client
  library was still changing quickly and some ecosystems were reachable only through adapters.
- **Use one ecosystem's orchestration features as the factory.** Rejected: it ties the product's
  development to one vendor, which is what this decision exists to avoid.

## Consequences

- Chat products are not agents that Sysmith can drive. What it drives in each ecosystem is that
  ecosystem's programmable agent. Research on 19 December 2026 found one for each ecosystem
  considered that its documentation says can run unattended: Claude Code's `claude -p`, Codex's
  `codex exec`, GitHub Copilot's `copilot -p`, and the open agents. The findings are recorded on
  PI-SMT-003. They come from documentation; none has been tried.
- An agent's own sub-agents are visible to Sysmith only through its event stream, and their
  usage is counted only where the ecosystem reports it.
- A subscription sign-in belongs to a person. Whether a vendor's terms allow it to be used by an
  unattended factory is the owner's question to settle per ecosystem (open question on
  PI-SMT-003).
- Results will differ between ecosystems on the same step. The journal records the ecosystem with
  each attempt, and the benchmark (PI-SMT-017) compares them.
- Usage reports have gaps where an ecosystem reports only a quota or nothing (ADR-SMT-018).
- With a remote agent, the workspace leaves the machine by design. That is a containment level
  the project must define and accept (ADR-SMT-007).

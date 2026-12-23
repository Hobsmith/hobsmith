---
type: ADR
id: ADR-SMT-005
name: Replaceable interfaces; wrap existing coding agents, through ACP or their headless CLI
status: accepted
amendments:
  - date: 2026-12-19
    by: claude
    reason: Title brought in line with the accepted decision, which supports ACP alongside the command-line route; the owner asked for the fix. No change to the decision.
    kind: clarification
---

## Context

Coding agents, models, sandboxes and workspace mechanisms change quickly. Sysmith must serve
weak local models and frontier models. Writing and maintaining an agent tool loop is a project of
its own.

## Decision

- Agents, model endpoints, sandboxes and workspaces each sit behind an interface, so each can be
  replaced without touching the loop.
- Sysmith wraps existing coding agents instead of writing a tool loop.
- **Two ways of driving an agent are supported from the start**: the Agent Client Protocol (ACP),
  as the common route where an ecosystem's support for it is good enough, and the agent's own
  non-interactive command-line mode otherwise. Which is used for each ecosystem is decided by
  trial (PI-SMT-003).
- **Plan for several adapters from the start, one per AI ecosystem** (ADR-SMT-014): for example
  one for an agent that takes an arbitrary local endpoint, and one for each vendor ecosystem the
  owner uses. Which come first is an open question on PI-SMT-003.
- The agent interface captures: the brief, the working directory, the model endpoint, limits, the
  raw event stream, usage normalised to input, output and cached tokens with cost where known, an
  exit classification (finished, blocked, limit reached, agent error, infrastructure error) and
  the agent's version.
- Sysmith enforces an attempt's wall-clock limit, and a token or cost limit where the profile
  sets one, itself, by stopping the agent's process group. It
  does not rely on an agent's own limit flags.
- Sysmith judges the workspace, never the agent's own claim of success.
- Where an ecosystem offers a first-party library for the same job in Rust, it may be used in
  place of either.

## Alternatives considered

- **Originally proposed, and my first position: command-line mode first, ACP later.** Changed
  after research on 19 December 2026.
  - Every ecosystem considered has a headless command-line mode: `claude -p`, `codex exec`,
    `copilot -p`, and the open agents.
  - All of them are also reachable through ACP: GitHub Copilot's agent and OpenCode directly,
    Codex and Claude Code through adapters. ACP carries permission requests that Sysmith can
    answer by policy, cancellation, session resume and a usage update.
  - With reuse as a principle (ADR-SMT-015), one protocol is preferable to maintaining a wrapper
    per ecosystem.
  - The risks that argued for "later" remain: the Rust client library was releasing several
    times a week, one ecosystem's ACP server was in public preview, and per-turn token usage was
    not yet stable in the protocol. Hence both routes, and a trial.
- **Vendor SDKs as the main route.** Not possible from Rust in general: in December 2026 only
  GitHub Copilot had a first-party Rust library; the others offered TypeScript and Python.
- **One agent for every model.** No agent served every model: Claude Code runs only Claude
  models, and Codex requires an endpoint that speaks its own API. GitHub Copilot's agent came
  closest, offering several vendors' models and local endpoints.
- **Write a minimal tool loop.** Not the default. Benchmarks show the same model swinging by ten
  points or more between harnesses, and the largest gains come from inside the agent's loop. A
  small built-in loop may be added later as a baseline adapter to measure the wrapped agents
  against.

## Consequences

- An adapter that exposes no event stream gives Sysmith no way to detect a stuck agent; an event
  stream is required of every adapter.
- Each adapter pins and records the agent's version, because agent releases change behaviour.
- Results with local models may be poor through a wrapped agent tuned for frontier models. The
  benchmark (PI-SMT-017) measures this.

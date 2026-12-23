---
type: ADR
id: ADR-SMT-001
name: Rust orchestrator in its own repository, using Syscribe through its CLI and its MCP server
status: accepted
---

## Context

Sysmith needs a long-running, dependable control program, and it needs to read and update a
Syscribe model. Syscribe is developed separately and releases often. It offers two interfaces to
other programs: a command-line tool, and an MCP server over standard input and output.

Checked against Syscribe 0.66.0 on 19 December 2026:

- The MCP server offers 79 tools. They include writes the command-line tool does not have:
  creating an element, and applying a batch of creates, updates, moves and deletes atomically,
  with a dry run by default. They also include the queries the orchestration needs: the next
  item, whether an item may be called done, an item's briefing, its steps, open questions,
  coverage gaps, impact and validation.
- The server is long-lived, keeps the model loaded and reloads it when files change.
- Writes through the server always count as an agent's, so the project's agent policy applies.
- Claiming a work item is not done through the server; its own instructions reserve that to the
  `syscribe claim` command. The command-line tool also ingests more test-result formats.

## Decision

- Sysmith is written in Rust, in a repository separate from Syscribe.
- Sysmith uses both of Syscribe's interfaces, each for what it does best:
  - **the MCP server** for reading the model in the decision loop, and for guarded writes:
    creating work items and applying a set of changes as one;
  - **the command-line tool**, with `--json` where it is offered, for claiming and releasing work
    items, ingesting results, start-up checks, and anything the server does not offer.
- Sysmith does not link the `syscribe-model` crate.
- Sysmith requires a minimum Syscribe version and checks it at start-up.
- Python is used only for benchmarks or agent SDKs that need it.

## Alternatives considered

- **The command-line tool only**, as first proposed. Amended by the owner: it cannot create an
  element or apply several changes atomically, which planning needs (ADR-SMT-012), and it parses
  the whole model on every call.
- **The MCP server only.** Not possible in 0.66.0: claims go through the command-line tool.
- **Link the `syscribe-model` crate.** Rejected: it ties Sysmith's build to Syscribe's internal
  types and release cadence. The two interfaces above are the ones Syscribe documents and tests.
- **Write model files directly.** Rejected: it bypasses Syscribe's guarded writes and the agent
  policy.
- **Python or TypeScript orchestrator.** Rejected: the owner's choice is Rust, for a single static
  binary and strong typing of the state machine.

## Consequences

- Sysmith depends on two surfaces of Syscribe. Each result shape it reads, from either, is
  covered by a test against the pinned minimum version.
- The MCP server's results are shaped for LLM clients. How stable they are for a program has not
  been checked; the tests above are how a change would be caught.
- Sysmith runs and supervises a Syscribe server process for each model it works on, and must
  cope with it stopping.
- A missing or too-old `syscribe` is a start-up error, not a run-time surprise.
- Every model write is attributed to Sysmith: by name on the command line, and by nature through
  the server.
- Agents are given Syscribe separately (ADR-SMT-016). The server's 79 tool definitions are a
  large cost in an agent's context, so a small model gets the command-line tool and an agent that
  loads tools on demand gets the read-only server.

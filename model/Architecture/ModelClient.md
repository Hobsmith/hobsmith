---
type: PartDef
name: ModelClient
domain: software
satisfies:
  - REQ-SMT-007
  - REQ-SMT-012
  - REQ-SMT-023
---

Hobsmith's only access to the Syscribe model (ADR-SMT-001). It uses Syscribe's MCP server, kept
running with the model loaded, for reads and for guarded writes (creating elements, applying a set
of changes as one), and the `syscribe` command-line tool for claims, result ingestion and start-up
checks.

- Reads work items, briefings, readiness and open questions.
- Writes claims, questions and evidence, always naming Hobsmith as the actor.
- Never issues a command that approves a requirement, accepts a decision or answers a question.
- Checks the Syscribe version at start-up.

---
type: PartDef
name: AgentAdapter
domain: software
satisfies:
  - REQ-SMT-024
  - REQ-SMT-020
  - REQ-SMT-030
  - REQ-SMT-033
  - REQ-SMT-053
---

Interface to one coding agent (ADR-SMT-005). An adapter starts the agent in a sandbox with a
brief, a working directory, a model endpoint and limits, and returns the raw event stream,
normalised usage, an exit classification and the agent's version. It places the brief for the
agent without rewriting it, and the agent's outcome is read from a result file (ADR-SMT-013).

An adapter drives an agent either through the Agent Client Protocol or through the agent's own
headless command-line mode, whichever serves that ecosystem better. Tests use a scripted fake
adapter.

Each adapter belongs to an AI ecosystem (ADR-SMT-014), whose definition gives its sign-in, models,
unit of usage and capabilities. An adapter may start a local command, speak a protocol, or hand
work to a remote agent and receive a branch. The Orchestrator sees no difference beyond the
declared capabilities.

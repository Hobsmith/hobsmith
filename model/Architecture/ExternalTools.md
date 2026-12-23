---
type: PartDef
name: ExternalTools
domain: software
satisfies:
  - REQ-SMT-035
---

The register of what Hobsmith reuses (ADR-SMT-015): for each reused function, which external tool
serves it, the pinned version, and how to ask it for its version. Covers the route for driving
each ecosystem's agent, the sandbox runtime, the model gateway, the asset converter, `syscribe` and
`git`.

Checked at start-up. Each attempt records what it used.

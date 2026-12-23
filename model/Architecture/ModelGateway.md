---
type: PartDef
name: ModelGateway
domain: software
satisfies:
  - REQ-SMT-019
---

The model endpoint for agents whose containment level routes them through it, and the only
destination reachable at a gateway-only level (ADR-SMT-007). It forwards model API calls to the
endpoint configured for the role, holds the credentials and reports usage to
Hobsmith. Agents at other levels may call their model vendor directly.

Whether this is an existing product that Hobsmith configures or a small proxy inside Hobsmith is an
open question on PI-SMT-008.

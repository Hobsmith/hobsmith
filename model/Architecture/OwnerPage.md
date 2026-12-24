---
type: PartDef
name: OwnerPage
domain: software
satisfies:
  - REQ-SMT-042
implementedBy:
  - repo:src/web.rs
  - repo:defaults/web/app.js
---

The page of `hobsmith web` (ADR-SMT-040): what runs, what waits for the owner, the way each item went, and the same decisions as the commands, sent through the OwnerInbox. It listens on this machine only and answers who has its token. It holds no state of its own.

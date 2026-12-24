---
type: PartDef
name: OwnerInbox
domain: software
satisfies:
  - REQ-SMT-042
  - REQ-SMT-043
implementedBy:
  - repo:src/control.rs
  - repo:src/live.rs
---

What the owner decides or adds while Hobsmith works (ADR-SMT-034). A command or the page puts a decision into an inbox of small files; the process that drives applies it at once and answers. When none drives, it is applied where it was given.

A note becomes part of the item's text. The run compares that text between two steps and gives the author the new one; a session that takes messages while it works gets the note at once. Every decision names who made it, and a process that Hobsmith started as an agent is refused.

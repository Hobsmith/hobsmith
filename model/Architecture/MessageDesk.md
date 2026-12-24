---
type: PartDef
name: MessageDesk
domain: software
satisfies:
  - REQ-SMT-049
implementedBy:
  - repo:src/message.rs
---

What people write, the same whatever channel brought it (ADR-SMT-051). A plugin is a channel when it has the event `message` and the action `reply`. A message becomes one item or one goal at most; one of a sender who is not trusted waits for a person. The sender hears what became of it.

---
type: PartDef
name: TaskRunner
domain: software
satisfies:
  - REQ-SMT-046
  - REQ-SMT-047
implementedBy:
  - repo:src/task.rs
  - repo:src/schedule.rs
---

Tasks and what starts them (ADR-SMT-036): the clock, a merge, an event, the owner. A task is a small workflow of scripts, judging agents, actions and other tasks that belongs to no item. It runs in stretches and holds the place of an agent only while it needs one; a running item makes way for it after its current step. Recurring items are no tasks: Syscribe says when one is due, and Hobsmith records each time that it was done.

---
type: PlanningItem
id: PI-SMT-076
name: "sysmith web: a page to follow the work and decide (ADR-SMT-040)"
status: done
itemType: task
parent: PI-SMT-036
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # c965602 before the history was made public
questions:
  - id: Q1
    text: May the page answer to one more name, for a proxy on this machine, so that a phone reaches it through Tailscale?
    status: answered
    answer: Make the change; Tailscale is installed later.
    answeredAt: 2026-12-22T08:00:00Z
---

Asked for by the owner on 22 December 2026, for this machine only for now. `src/web.rs` and `defaults/web/`. `--name` lets a phone
reach it through Tailscale; not yet tried with it.

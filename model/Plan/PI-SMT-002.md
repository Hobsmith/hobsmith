---
type: PlanningItem
id: PI-SMT-002
name: "Decide how task kinds, pipelines, gap rules, components and checks are specified"
status: done
itemType: task
parent: PI-SMT-026
questions:
  - id: Q1
    text: How are components, checks, environments and levels of rigour specified?
    status: answered
    answer: 'Both, linked: components and checks in TOML files in the top-level repository, a component may name the architecture element it implements. Host-tool environments for milestone 1; two example rigour levels.'
    answeredAt: 2026-12-19T10:48:01Z
  - id: Q2
    text: How are task kinds, pipelines, gap rules and entry conditions declared, and how does a work item name its task kind?
    status: answered
    answer: Task kinds, pipelines and gap rules in TOML files in the top-level repository; entry conditions and gap rules as named queries, or scripts for the rest. A work item names its kind through a Syscribe stereotype; a first-class Syscribe field is the fallback.
    answeredAt: 2026-12-19T10:48:01Z
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # 58df8cf before the history was made public
  - path: Architecture/ConfigFormat/_index.md
---

Settle the form of the project configuration that everything else reads: task kinds and their
pipelines, roles and agent profiles, gap rules and entry conditions, components, checks, their
environments, and levels of rigour. Record the outcome as an ADR and as an example configuration
for the fixture products.

This was deliberately deferred; the rest of the milestone needs the answer. The questions on this
item are for a person.

## Decided by the owner on 19 December 2026

- Components, checks, environments and rigour levels are declared in TOML files in the top-level
  repository. A component may name the architecture element it implements.
- An environment, for the first milestone, is a named set of required tools with versions and an
  optional set-up command, run on the host. Container images may follow under the same names.
- Two example rigour levels ship; a level is a name and a list of checks and gates.
- Task kinds, pipelines and gap rules are declared in the same place. Entry conditions and gap
  rules are named queries, or scripts for the rest (ADR-SMT-020).
- A work item names its kind through a Syscribe stereotype. This has not been tried on a work
  item; trying it is the first step here. A first-class Syscribe field is the fallback.

What remains for this item is the design of the files themselves.

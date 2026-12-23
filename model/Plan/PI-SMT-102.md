---
type: PlanningItem
id: PI-SMT-102
name: "A release with a program to download"
status: todo
itemType: task
parent: PI-SMT-036
acceptance:
  - id: A1
    text: "A tag makes a draft of a release with a program that runs on any Linux of x86-64"
  - id: A2
    text: "The owner publishes the first one"
  - id: A3
    text: "The README and the website say how to install it"
---

Asked for by the owner on 23 December 2026. The program is linked statically with musl; it was tried on Ubuntu 24.04 and Alpine. The text of the release is `notes/release.md`. A new release of Syscribe would make a second download of what still has to be built.

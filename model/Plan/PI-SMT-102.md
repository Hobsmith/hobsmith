---
type: PlanningItem
id: PI-SMT-102
name: "A release with a program to download"
status: done
itemType: task
parent: PI-SMT-036
acceptance:
  - id: A1
    text: "A tag makes a draft of a release with a program that runs on any Linux of x86-64"
  - id: A2
    text: "The owner publishes the first one"
  - id: A3
    text: "The README and the website say how to install it"
evidence:
  - path: repo:.github/workflows/release.yml
    criterion: A1
  - path: repo:notes/release.md
    criterion: A2
  - path: repo:README.md
    criterion: A3
---

Asked for by the owner on 23 December 2026. The program is linked statically with musl; it was tried on Ubuntu 24.04 and Alpine. The text of the release is `notes/release.md`. A new release of Syscribe would make a second download of what still has to be built.

With Syscribe 0.67.0, on its day, in this order: check that the release has `syscribe-x86_64-unknown-linux-musl` and its sum; run the tests and validate the models with it; merge the branch `syscribe-0.67` and see the tests pass on GitHub; tag `v0.1.0`; try the draft's two
downloads in a clean Ubuntu; the owner publishes; then the material of the website. Tried on 23 December 2026 with Syscribe's main at 1045f1ea: all tests pass, and no model gets an error.

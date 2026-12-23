---
type: PlanningItem
id: PI-SMT-100
name: "The repository can be made public"
status: done
itemType: task
parent: PI-SMT-036
acceptance:
  - id: A1
    text: "The tree holds no private name, path, address or key, and GitHub recognises the licence"
  - id: A2
    text: "A stranger can install it and begin with the README alone"
  - id: A3
    text: "It is public, with a history that begins with the clean tree"
evidence:
  - path: repo:LICENSE
    criterion: A1
  - path: repo:README.md
    criterion: A2
  - commit: 145544dc36e3b3f682e7538fba74595eb16df4a5
    criterion: A3
---

Asked for by the owner on 23 December 2026: "lets also set up the hobsmith repository - make sure it is publishable - license, etc." The older history names a private project and the owner's
address, so it stays in a private archive, as with the website. Private reports of weaknesses are switched on.

"go public - but fix the history" (the owner, the same day). The public history begins with one commit. The commits that finished items name as their evidence are in the private archive.

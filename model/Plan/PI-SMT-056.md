---
type: PlanningItem
id: PI-SMT-056
name: "Keep the work of an interrupted attempt, and restart the drive"
status: done
itemType: task
parent: PI-SMT-036
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # 7843c0d before the history was made public
---

When an attempt is cut short, keep the workspace's changes as a commit on a hidden ref, to resume from where a profile allows it. `sysmith init` writes a systemd user unit that restarts `sysmith drive`, for the owner to install.

Set aside by the owner on 19 December ("not now"); needs an ADR.

Taken up by the owner on 22 December 2026 and built with ADR-SMT-034. The systemd unit is not written: `drive --stay` is meant to run under one.

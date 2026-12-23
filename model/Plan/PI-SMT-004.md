---
type: PlanningItem
id: PI-SMT-004
name: "Project skeleton: crate, command-line interface and configuration loading"
status: blocked
itemType: task
parent: PI-SMT-027
blockedBy:
  - PI-SMT-002
  - PI-SMT-024
---

Create the Rust crate, the `sysmith` command with its sub-commands as stubs, finding the
top-level repository from the current directory, start-up checks for
every external tool Sysmith relies on (REQ-SMT-035), and loading and validation of the project configuration in the
form decided in PI-SMT-002.

---
type: PlanningItem
id: PI-SMT-123
name: "One web server: hobsmith web stays, watch --serve goes"
status: done
itemType: task
parent: PI-SMT-036
priority: medium
acceptance:
  - id: A1
    text: "`hobsmith watch` has no `--serve` and no `--page`, and its views in the terminal and as JSON lines work as before"
  - id: A2
    text: "`hobsmith web` still answers only requests that name its own address"
evidence:
  - path: repo:src/main.rs
    criterion: A1
  - path: repo:src/web.rs
    criterion: A2
---

Hobsmith had two web servers: a read-only one for viewers (ADR-SMT-030) and the page of ADR-SMT-040. The owner asked to trim the overlap.

## Done

25 December 2026. `src/serve.rs` and the example page are removed; the check of the `Host` header moved to `src/web.rs` with its test.
The README shows the page of `hobsmith web`.

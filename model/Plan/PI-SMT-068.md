---
type: PlanningItem
id: PI-SMT-068
name: "The guide: `sysmith guide` prints a manual an LLM can learn (ADR-SMT-032)"
status: done
itemType: task
parent: PI-SMT-036
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # ddd809c before the history was made public
---

Build ADR-SMT-032 once it is accepted:

1. `src/guide.rs` and the command `sysmith guide [topic] [--out dir]`.
2. The written topics in `defaults/guide/`: overview, files, workflows, content, skills, operating, setup.
3. The generated topics: `cli`, `reference`, `examples`.
4. The tests that compare the manual with the code (actions, facts, verdicts, decisions, placeholders,
   configuration keys, the TOML blocks).
5. `SKILL.md` for `--out`.

Built on 20 December 2026 with the tests of ADR-SMT-032 section 4, and tried on an agent that had only the manual.

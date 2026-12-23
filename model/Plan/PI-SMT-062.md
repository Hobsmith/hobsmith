---
type: PlanningItem
id: PI-SMT-062
name: "A result without its result file is sent back once with a reminder"
status: done
itemType: task
parent: PI-SMT-036
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # 0635506 before the history was made public
---

The first product's PI-EX-051 changed files in three attempts but never wrote `.sysmith/result.json`.
Sysmith accepted each result with "(no summary)". The reviewer marked the empty notes as blocking
in all three rounds and asked whether the factory had lost them. It had not: the agent never wrote
them, and the reviewer's finding did not make it do so.

When an attempt changes files but writes no readable result file, Sysmith should give the same
agent session one short follow-up turn: "Write `.sysmith/result.json` now, with the summary and
the notes the item asks for." Only if that also fails is the result taken without notes. The
reviewer's brief then says that the author wrote no result file, so the reviewer does not suspect
the factory.

Partly built with ADR-SMT-034: an attempt that ran out of time without its result file goes on before anyone judges. Still open: one that ends by itself without the file.

Built with ADR-SMT-038: the verdict `incomplete`.

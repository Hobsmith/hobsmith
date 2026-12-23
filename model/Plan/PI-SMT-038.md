---
type: PlanningItem
id: PI-SMT-038
name: "Split an item instead of retrying it"
status: todo
itemType: task
parent: PI-SMT-036
---

When an item exhausts its attempts or keeps breaking off, run a planning step on it that splits it into smaller items with narrower `writes`, for the owner's approval like any plan, before asking the owner what to do.

**Evidence.** The owner split PI-EX-009 into 009 and 014, and PI-EX-011 into 011 and 015, by hand; the split items passed.

Needs an ADR (amends ADR-SMT-012).

---
type: PlanningItem
id: PI-SMT-026
name: "Slice 1: one goal driven end to end with one local agent"
status: todo
itemType: feature
parent: PI-SMT-001
---

The thinnest path through the whole loop, built first so that every later item extends something
that runs.

**What it does.** In a product's top-level repository, the owner states a goal. Sysmith launches
a planning agent, checks its proposal, writes the work items and waits for the owner's approval.
It then drives one work item of one task kind with OpenCode on the local Qwen model. The task
kind is **model work**: the agent writes proposed decisions, requirements, architecture elements
or plan items into the model, and the result is judged by `syscribe validate` and by the
kind's writable paths. A coding task kind follows in slice 2. Each run goes through: brief, run,
result, check of the diff against the kind's writable paths, declared command checks, retry with
a failure digest, and either a branch ready for review with a summary, or an escalation. Each
attempt and its usage is recorded.

**Changed by the owner on 19 December 2026:** architecture work is done by Claude through
Sysmith, development and tests by OpenCode on the local model. Slice 1 therefore drives both
Claude Code (PI-SMT-035) and OpenCode (PI-SMT-030), and has two task kinds: model work (Claude) and
code (OpenCode).

**Deliberately left to slice 2 (PI-SMT-027).** Checking agents and the
independence rule. Gap rules and nested goals. Agent assets beyond a hand-written brief
template. Script points. ACP, unless the trial shows it is the better route for OpenCode. The
usage report beyond a plain listing. `sysmith init` beyond the minimum layout. Model writes on a
task branch other than the result itself.

**The test product is the first product built with Sysmith** (a private project), an independent implementation
of a large industrial standard that the owner wants built by Sysmith once Sysmith runs.
Its goal, PI-EX-001, asks for the big-picture architecture first, configurator included. Slice
1 is tried against it as each part is built.

**Done when** the end-to-end acceptance of this slice passes on the first product's goal, the owner has seen
a run from goal to review branch, and what the run showed about the local model's plans and
context use is written down for slice 2.

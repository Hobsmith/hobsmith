---
type: ADR
id: ADR-SMT-044
name: "A session that grows too long hands over to a fresh one with a note"
status: accepted
amendments:
  - date: 2026-12-22
    by: claude
    reason: Reviewers hand over as well, now that each finding is written to a file as soon as it is made and Sysmith adds to the verdict what is missing there. Approved by the owner.
    ref: PI-SMT-089#Q1
    kind: scope-change
---

## Context

A local model gets slower as its context grows. Over the 145 sessions that the event stream of the first product holds on 22 December 2026,
the model wrote 84 tokens a second below 50,000 tokens of context, 65 between 100,000 and 150,000 and about 50 above 200,000, tools
included; half of all agent time went by above 150,000. `context_budget` in a profile bounds only the brief. A fresh session begins at
about 10,000 tokens, but knows only the files and the brief.

## Decision

- **`hand_over_at`** in a profile gives the tokens of context above which an author's session hands over. Not given, it never does.
- **Between two steps**, and not while a tool runs. The old session is asked for a note in at most 600 words: what is done and checked,
  what it found out with its place, what it decided and what did not work, what is next. Then a fresh session goes on with the brief, the
  files and the note.
- **It is the same attempt**, with the same time limit, and counts once. At most four handovers; none in the last fifth of the time, none
  when the result file is written. Without a note the old session goes on.
- **`hand_over_half`** lets only items with an even number hand over, so that the two can be compared before it is used for all. The note
  is an event (`handover`) and is shown on the page.
- **Reviewers write each finding down** as soon as they have it, in `.sysmith/findings.jsonl`, and may withdraw one. A fresh session, or the
  next try after a session that broke off, begins with them. Sysmith adds to the verdict what stands there and is missing, and a pass with a
  blocking one becomes a revise. With that, reviewers hand over too; their note says what they looked at and what is left. (Amended on
  22 December 2026: at first only authors did, since a reviewer that forgets is worse than a slow one.)
- Only for an adapter that keeps sessions (OpenCode, unconfined).

## Alternatives considered

- **The agent's own compaction.** It comes near the end of the context window, here at some 390,000 tokens, and says nothing of what it dropped.
- **Smaller items.** They help too, and are asked for in planning; how much a session reads is known only when it runs.
- **Several agents with a part each.** Parallel sub-agents mostly made such work worse in one study (arXiv 2610.10263).

## Consequences

- What the note leaves out is lost, or looked up again. Whether the time saved is worth it is to be measured: time and rounds per
  item, even against odd.
- With contexts of a known size, two agents could share the model's context; that is another decision.

## Built

Built with a test in which one session hands over and a fresh one ends the work in the same attempt, one writes no note and goes on, and one
with an odd number is left alone. Not yet measured with a real model.

## Accepted

Accepted by the owner on 22 December 2026, after it was built.

---
type: PlanningItem
id: PI-SMT-071
name: "GitHub Copilot as an ecosystem: an adapter for the Copilot CLI"
status: done
itemType: task
parent: PI-SMT-036
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # f787241 before the history was made public
---

Asked for by the owner on 22 December 2026. The interface is there (ADR-SMT-005, ADR-SMT-014): a third adapter
beside `claude-code` and `opencode`, named `copilot`.

Built on 22 December 2026 without a Copilot account, at the owner's direction. The CLI (1.0.129) was run
unchanged against a scripted model server, which it accepts without a sign-in:

- `adapter = "copilot"` in `src/agent.rs`: the brief on standard input, JSON lines out, usage from
  `--usage-output-file`. `sandbox = "ecosystem"` gives no shell, writes in the workspace only, references
  read-only and Syscribe read-only; `"none"` gives every tool; `"bwrap"` is refused.
- A containment with one `host:port` uses the model server there, offline.
- Its events in `watch` and `log`; answers 429 and 402 make the drive wait (ADR-SMT-031).
- `sysmith mcp-shim`, because Syscribe ends on Copilot's first request (notes/syscribe-issues.md, 8).
- One item went through a whole drive with it: author, check, review and merge.

Not tried, for lack of an account: GitHub's own models, the sign-in, what a used-up quota really answers, and
the figures for premium requests and AI credits.

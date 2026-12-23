# Syscribe issues found while building Sysmith

Recorded for Syscribe's owner, and filed on its GitHub repository. Each entry: version, what happened, how to reproduce, and what
Sysmith does about it. Nothing here is worked around silently.

## 1. `evidence.add ... rationale=` silently records a waiver (0.66.0)

Filed as https://github.com/sjames/syscribe/issues/593.

- **What happened.** `syscribe set PI-X evidence.add commit=<sha> rationale="..."` adds the entry,
  but an entry with `rationale:` is a *waived* entry. `syscribe set PI-X status=done` then refuses
  with "evidence is required before an item is done, and PI-X has none", although the item has
  two evidence entries.
- **Expected.** Either `evidence.add` warns that `rationale` waives the entry (or takes a separate
  `waive=` flag), or the refusal says "has only waived evidence".
- **Reproduce.** On any leaf PlanningItem: `set evidence.add commit=<valid sha> rationale=x`, then
  `set status=done`.
- **Sysmith.** Never passes `rationale` on evidence it records.

## 2. `apply_changes` writes a batch that leaves the model invalid (0.66.0, MCP)

Filed as https://github.com/sjames/syscribe/issues/594.

- **What happened.** A batch creating a PlanningItem whose `parent` does not exist was written
  with `dry_run: false`. The dry run reports the new error (E7xx) in `validationDelta.newErrors`,
  but the real run writes anyway.
- **Expected, or at least worth a flag.** The tool is described as atomic (all-or-nothing); that
  holds for operations that fail, not for operations that succeed but make the model invalid. An
  option such as `refuse_new_errors: true` would make the guarded write a guarantee.
- **Sysmith.** Always dry-runs, and refuses a batch with any new error
  (`ModelClient::apply_checked`).

## 3. `next-id` with no existing ids: not a bug

Looked as if the note and the id were interleaved on one stream. Checked on 19 December 2026:
the id goes to standard output and the note to standard error; only the terminal mixed them.
Not filed.

## 4. `blockedBy` cannot cite a question (0.66.0)

Filed as https://github.com/sjames/syscribe/issues/595.

- **What happened.** A PlanningItem with `blockedBy: [PI-EX-001#Q1]` fails validation with E720
  "unresolved PlanningItem blockedBy reference 'PI-EX-001#Q1'". Questions are citable as
  `PI-X#Q3` from bodies, and `blockedBy` is documented as "permissively resolved like
  evidence.ref", so waiting on a person's answer looked expressible this way.
- **Wanted.** Let `blockedBy` cite a question, satisfied once the question is answered or
  deferred. It is the natural way to hold work until a person decides.
- **Sysmith.** Keeps planned items at `status: blocked`, cites the approval question in their
  body, and moves them to `todo` itself once the owner has approved.

## 5. `apply_changes` rewrites the formatting of untouched front matter (0.66.0, minor)

Filed as https://github.com/sjames/syscribe/issues/596.

- **What happened.** An `update` op that only added `questions:` to PI-EX-001 also changed the
  quoting of `name` (double to single quotes) and the indentation of the `metadata` and
  `achieves` lists. The diff is noisier than the change.
- **Wanted.** Keep the existing formatting of fields the operation does not touch.

Issue 2 was seen again here: the same batch was written although it added error E720.

## 6. Evidence and `done` in one update are refused (0.66.0, MCP)

Filed as https://github.com/sjames/syscribe/issues/597.

- **What happened.** One `update` operation setting `evidence` and `status: done` together is
  refused by `require_before_done`, which looks at the evidence before the operation. The refusal
  comes back as `isError: false`, `written: false` with a `reason`.
- **Sysmith.** Sends evidence and status as two operations in one batch, and treats
  `written: false` after a real write as a refusal (`ModelClient::apply_checked`). Before this
  fix, Sysmith took the refusal for success; found by the demo run of `sysmith run`.

## 7. `next` skips a composite whose steps are all done as "work its 0 open step(s)" (0.66.0)

Filed as https://github.com/sjames/syscribe/issues/604.

- **What happened.** After every step of the first product's goal PI-EX-001 was done, `next` still skipped
  the goal with `composite: work its 0 open step(s)`, a reason that waits on work that does not
  exist. Reproduced on a minimal model that validates with 0 errors.
- **Sysmith.** `drive::actions` turns that reason, for a goal of a planned kind that is `todo`,
  into the goal's next planning round. It recognises the reason by its text, which will need
  changing when Syscribe changes the wording.

## 8. The MCP server ends on a request before `initialize` (0.66.0, MCP)

Filed as https://github.com/sjames/syscribe/issues/615.

- **What happened.** GitHub Copilot CLI 1.0.129 opens a server with `server/discover`. Syscribe ends with
  "expect initialized request" instead of answering "method not found", so Copilot has no Syscribe.
- **Sysmith.** The Copilot adapter starts Syscribe through the hidden command `sysmith mcp-shim`, which
  answers that one request (`bridge::mcp_shim`). It can go when Syscribe answers it.

## 9. `next` cannot order by priority (0.66.0; a request, not a defect)

Filed as https://github.com/sjames/syscribe/issues/622.

- **Need.** Items are offered by id, so a pressing new item comes last.
- **Sysmith.** Keeps `priority` as a tagged value of `Sysmith::WorkItem` and sorts the candidates itself
  (`src/priority.rs`, ADR-SMT-035). That can go when Syscribe orders by priority.
- **Done.** Syscribe has it since 22 December 2026, and Sysmith uses it (PI-SMT-083).

## 10. Evidence cannot say which criterion it is for (0.66.0; a request, not a defect)

Filed as https://github.com/sjames/syscribe/issues/624.

- **Need.** One piece of evidence makes an item `done`, however much it asked for.
- **Sysmith.** PI-SMT-074 keeps the criteria in the item's text and the match in the commit of record until then.
- **Done.** Syscribe has it since 22 December 2026, and Sysmith uses it (PI-SMT-083).

## 11. A setting's `value` cannot come from a feature parameter (0.66.0; a request, not a defect)

Filed as https://github.com/sjames/syscribe/issues/625.

- **Need.** A container that differs in one value between two variants is written twice, with opposite `appliesWhen`
  (the first product's ADR-EX-007, gap 10). A placeholder in `features[].value` is refused (E682) when the type has a range, and
  stays as text, without a finding, when it has none.
- **The first product.** Goes on repeating the container. When Syscribe has it, the mapping of variants in ADR-EX-007 can be simplified.
- **Later.** Works on Syscribe's main (df3df8ee, installed 22 December 2026; it still calls itself 0.66.0): the value is filled in and
  checked for the chosen configuration. The same version has the priorities of #622 and the acceptance criteria of #624.

## 12. Completeness knows only attributes (main df3df8ee; a request)

Filed as https://github.com/sjames/syscribe/issues/627.

- **Need.** A missing mandatory reference or sub-container, and one too many, are not reported under `isComplete` (ADR-EX-007, gap 1).
- **The first product.** Its configurator checks both.
- **Done.** On main since 23 December 2026, for 0.67.0: `isComplete` counts references, parts and too many of them.

## 13. A range needs both ends (main df3df8ee; a request)

Filed as https://github.com/sjames/syscribe/issues/628.

- **Need.** ADR-EX-122 writes `Any` into the name of a type with an open side and no range, so nothing checks the other side.
- **Done.** On main since 23 December 2026, for 0.67.0: `*` is an open end, as in `[0, *)`.

## 14. No way to ask for a field's support (main df3df8ee; a request)

Filed as https://github.com/sjames/syscribe/issues/629.

- **Need.** A build of main and the release both say 0.66.0.
- **Sysmith.** `tools::check_required` looks for the fields in `syscribe template PlanningItem` until then.

Not filed: a value that a tool computes. `isDerived: true` on the entry exempts it from W685 already.
- **Done.** On main since 23 December 2026, for 0.67.0: `syscribe capabilities` and `[syscribe] requires`; the branch `syscribe-0.67` asks for the version instead of looking.

## 15. A scenario cannot say that an action ran (main df3df8ee; a request)

Filed as https://github.com/sjames/syscribe/issues/635.

- **Need.** The first machine of the first product had 20 passing scenarios and every transition reached, and did not repeat a request
  after a timeout. `mutate` shows the missing assertion; no step can make it.
- **The first product.** Counts the requests in a variable of the machine where that is the point (PI-EX-950).
- **Done.** On main since 23 December 2026, for 0.67.0: `Then action <A> ran`, `did not run`, `ran <n> times`.

## 16. No static Linux binaries in the release v0.67.0

Filed as https://github.com/sjames/syscribe/issues/640.

- **What happened.** Both musl builds failed: `libc::time_t` is deprecated there, and `deny(warnings)` makes an error of it (`recurrence.rs:143`).
- **Need.** Hobsmith's README and its release tell people to download `syscribe-x86_64-unknown-linux-musl`.
- **Hobsmith.** The branch `syscribe-0.67` and the release 0.1.0 wait for that file. With the line mended it was built and tried here.

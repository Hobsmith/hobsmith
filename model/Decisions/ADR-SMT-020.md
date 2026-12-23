---
type: ADR
id: ADR-SMT-020
name: "Sysmith is scriptable: every command can be driven by a program, and a project may supply scripts at declared points"
status: accepted
---

## Context

The owner wants Sysmith to be scriptable wherever that makes sense. Two things are meant by it.

- **From outside.** A person's own scripts, a scheduler or a build server should be able to drive
  Sysmith and read what it reports.
- **From inside.** Task kinds, pipelines and gap rules are data (ADR-SMT-004), and data runs out.
  A rule such as "this work item may start once the interface it depends on has been stable for
  two approved revisions" is awkward as a declaration and easy as a few lines of script.
  ADR-SMT-012 already notes that gap rules and entry conditions need "a small query form" whose
  shape is undecided.

Two accepted decisions limit how far scripting can go. The loop is deterministic and contains no
LLM (ADR-SMT-003), and each action is computed from the model, the configuration and recorded
verdicts and nothing else (ADR-SMT-012). A script that could do anything, at any point, would
undo both.

## Decision

**Sysmith can be driven by a program**

- Every Sysmith command runs without a person present and never waits for input unless asked to.
- Every command that reports something can report it as JSON with a versioned shape, and uses
  documented exit statuses that distinguish success, a failed result, waiting on a person, and
  an error of Sysmith's own.
- `sysmith next` and the usage report are the same data a person sees, so a script can decide
  from them. A running `sysmith run` or `sysmith serve` can emit its events as a stream.

**A project may supply scripts at declared points**

- Sysmith defines a fixed set of **script points**. A project's configuration may attach a
  script to a point. Where it attaches none, the declarative form, or Sysmith's default, applies.
- A script is a command kept in the top-level repository (ADR-SMT-019). It is given its input as
  JSON and returns its output as JSON, each in a versioned shape. It can be written in any
  language; Sysmith embeds no scripting language of its own.
- There are two sorts of point.

*Deciding scripts* answer a question the decision function asks:

  - whether a gap exists, and what work item to write for it (a gap rule);
  - whether a work item's entry conditions hold;
  - an extra check on a planning proposal before it is written;
  - the order among ready work items, where a project wants its own;
  - which checks a change affects, where path matching is not enough.

*Action scripts* do something at an event, and decide nothing:

  - preparing a workspace before an agent starts, and clearing up after;
  - adding a section to a brief;
  - telling someone that an item waits on them, or that a goal was escalated or finished;
  - exporting records.

**What keeps the loop explainable**

- A deciding script's answer is **recorded as a verdict**, tied to the model revision,
  configuration and script version it was given, exactly like a check's. The decision function
  reads the recorded answer. It stays a function of the model, the configuration and recorded
  verdicts (ADR-SMT-012), and `sysmith next` can show which script said what.
- A deciding script is run again only when what it was given changes.
- A deciding script is given a read-only view of the model and nothing else: no network, no
  credentials, no access to workspaces or the journal, and a time limit. It is expected to give
  the same answer for the same input. Sysmith cannot prove that it does; the restrictions remove
  the usual causes.
- A script that fails, times out or returns something malformed is an error that stops the item
  it concerns and is reported. It is never read as "yes".

**What a script cannot do**

- pass a gate, supply a check's verdict, or stand in for a person's decision;
- change a recorded verdict, the journal or an attempt's record;
- relax a containment level or the protections on judging (ADR-SMT-007);
- claim work, or write to the model, except by returning a proposal that Sysmith checks and
  writes itself, as it does for a planning agent's.

Judgement that needs a model belongs in an agent step, where it is briefed, contained, recorded
and counted (ADR-SMT-013). A deciding script is not the place to call an LLM, and running it
without a network is what holds that line.

**Who may change scripts**

- Scripts are part of the factory configuration. They are versioned and reviewed with it, and an
  agent cannot change a script that governs its own run (ADR-SMT-017, ADR-SMT-019).
- A script written or changed by an agent needs the same approval as a check written by one
  (ADR-SMT-010).

## Alternatives considered

- **Declarations only**, with a query form that grows as needs appear. Rejected by the owner.
  Every project would wait on Sysmith for each new kind of rule, and the query form would become
  a language by accident.
- **An embedded scripting language**, such as Starlark, Lua or Rhai, or WebAssembly modules.
  Starlark in particular is deterministic and sealed by design, which suits deciding scripts.
  Not chosen as the first form: it fixes one language for every project and adds an interpreter
  to maintain, where commands reuse what a project already has (ADR-SMT-015). It remains a
  candidate for deciding scripts if separate commands prove too slow or too loose, and is
  recorded as an open question on PI-SMT-025.
- **Hooks anywhere**, each able to change the outcome, as in many build servers. Rejected: the
  loop could no longer be explained from the model and the record, and a hook could pass what a
  check failed.
- **A general workflow language for pipelines.** Still rejected, as in ADR-SMT-004. Scripts
  answer questions at fixed points; they do not define the sequence of work.
- **Let scripts write to the model directly.** Rejected: the guarded writes and the agent policy
  would be bypassed (ADR-SMT-001).

## Consequences

- The set of script points, and the JSON shapes at each, become an interface that projects
  depend on. They are versioned with the layout of the top-level repository (ADR-SMT-019).
- A project's behaviour can now differ from another's in ways that are not visible in a
  declaration. `sysmith next` naming the script behind each decision is what keeps it legible.
- A badly written deciding script can stall a project or flood it with work items. The limit on
  planning rounds without progress (ADR-SMT-012) and a person's view of written work apply to
  script-written work as to any other.
- Running each deciding script as a separate sandboxed command costs time on every model change.
  Recording answers against their inputs is what keeps that affordable.
- This answers part of the open question on PI-SMT-002: the "small query form" may be a script.
  The declarative form for the common cases is still to be decided there.

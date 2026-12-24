---
type: ADR
id: ADR-SMT-053
name: "The project chooses where the work is done: clones, worktrees or one tree; finished work is cleared away"
status: accepted
---

## Context

The owner on 24 December 2026, told that each item gets a clone: "i think we need to support all possibilities. 1. all work on a single tree 2. worktrees 3. clones like you propose. Also handle the cleanup".

A clone for each item (ADR-SMT-009) costs little for most projects: 0.07 s and 3 MB for the site, 1 s and 14 MB for the first product. What costs is the build in it, from the beginning each time, and that nobody took it away: 83
workspaces of the first product held 7.9 GB.

## Decision

`[drive] workspace` in project.toml, for the whole project:

| | `clone` (default) | `worktree` | `tree` |
|---|---|---|---|
| Where | a clone for each item and each judge | a worktree of the product's repository for each | one folder for all, one after the other |
| Items at once | yes | yes | one |
| Built files of the last item | gone | gone | stay, so the next build is short |
| An agent without a sandbox can reach | its clone | the product's `.git` too: branches and settings | the tree |
| Checks once more on a clean copy | yes | yes | no: there is no copy, and a build from the beginning is what the tree is to avoid |

1. The one tree is a folder of Hobsmith's own, beside its state, and **not the owner's checkout**. In that one Hobsmith keeps its books in the model while agents work, and the owner may be working too; half-written files of an agent
   would be read as the model and stand in the owner's way.
2. In the one tree a judge sees the result where the author made it, brought back to the commit first: what git ignores stays, all else is as it is in the commit. To compare with the base, the base stands there for a moment.
3. Special steps have a clone of their own in every way, as they change the files: planted faults, trials of the reviewer, scripts of tasks, the proof of a script against a mistake.
4. Under Hobsmith's sandbox, and for confined checks, the shared `.git` of a worktree can be read and not changed. The owner's hooks do not run for Hobsmith's work.
5. **Cleared away:** a workspace goes when its item is finished: when nobody works on it and no result is kept for it to go on from. An item that is stuck keeps its own, for whoever looks into it.

## Consequences

- With `tree`, REQ-SMT-014 (the checks once more on a clean copy) does not hold; the manual says so.
- With `worktree`, `/.hobsmith/` is written into `.git/info/exclude` of the product, once.

## Alternatives

- **The owner's checkout as the one tree**: see 1.
- **Clones that share their objects with the product** (`--shared`): smaller by a few megabytes, and broken when the product's repository drops an object.

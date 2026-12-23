---
type: ADR
id: ADR-SMT-008
name: Git is the version control tool
status: accepted
---

## Context

Sysmith creates workspaces, records base commits, commits results and later merges them.
Products may use submodules, Git LFS or Google's repo tool.

## Decision

Git is the version control tool. Sysmith drives the `git` command-line tool.

## Alternatives considered

- **Jujutsu (jj).** Rejected: no support for submodules or Git LFS. Checked against jj 0.48.0
  (3 December 2026): its Git compatibility page lists submodules, Git LFS, `.gitattributes`,
  partial clones and hooks as unsupported.
- **A git library** (libgit2, gitoxide) in place of the command-line tool. Not chosen for the
  first version: the command-line tool is the reference behaviour for LFS, submodules and
  alternates. It may be revisited for speed.

## Consequences

- Sysmith requires a minimum git version and checks it at start-up.
- If jj gains submodule and LFS support, its cheap workspaces would be worth another look. The
  workspace interface (ADR-SMT-009) keeps that possible.

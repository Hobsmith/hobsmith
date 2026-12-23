---
type: ADR
id: ADR-SMT-009
name: A workspace is a set of pinned repositories; agents may checkpoint, Sysmith makes the commit of record
status: accepted
---

## Context

Each attempt needs an isolated place to work, created from a known state, and its result has to
become a commit that can be checked and reviewed. Products may be a single repository, or use
submodules, Git LFS or Google's repo tool. Existing coding agents commit as they go and use git
history as working memory.

## Decision

**Workspace**

- A workspace is a *set* of git repositories, each pinned to an exact commit, some writable and
  the rest read-only. The journal and the attempt record hold a set of commits from the start.
  The first version supports a set of one.
- The repositories and their pinned commits come from the manifest in the product's top-level
  repository (ADR-SMT-019), which is itself part of every workspace.
- Sysmith keeps its own clean mirror of each repository. The agent never has write access to it.
- The agent's workspace is a local clone made from that mirror. It is thrown away or archived
  after the attempt.
- Sysmith may use git worktrees of its own mirror, for example to check out the commit of record
  for the checks. Worktrees are not used for repositories with submodules.
- The workspace is an interface (ADR-SMT-005), so these are defaults, not limits.

**Commits**

- Agents may make checkpoint commits on a local branch inside their workspace.
- Only Sysmith produces the **commit of record**. It takes the final tree from the workspace into
  its clean mirror, inspects the net diff against the base, and creates the commit itself, with
  the attempt, agent, model and prompt version recorded on it.
- The agent's own commits are kept as an attempt reference for audit and for resuming. They are
  never the reviewed branch.
- Sysmith gives agents no credentials for the product's repositories, and only its commit of
  record reaches a reviewed branch. Only Sysmith claims work, merges and records evidence.

## Alternatives considered

- **Originally proposed: "agents only edit files; Sysmith commits".** Amended after discussion
  with the owner. Forbidding commits fights the defaults of wrapped agents and removes their
  checkpoints. What the rule protected is kept: the agent cannot push or merge, and the judged
  commit is exactly what was checked.
- **Use an ecosystem's own worktree option** for the agent's workspace, as reuse
  (ADR-SMT-015) would suggest. Not used, for the reason given under worktrees below: it shares
  the repository's `.git` with the agent. This is a deliberate exception to reuse.
- **Use the agent's commits as the reviewed history.** Rejected: a clean net diff can hide a
  dirty history, such as an acceptance test edited in one commit and restored in the next.
- **One git worktree per task as the agent's workspace.** Rejected: a worktree shares the main
  repository's `.git`, which would have to be writable in the sandbox, giving the agent Sysmith's
  hooks and configuration. Separately, git 2.56 says of worktrees that "the support for
  submodules is incomplete. It is NOT recommended to make multiple checkouts of a superproject."
- **Originally proposed wording: "git advises against multiple checkouts of a repository with
  submodules", as a reason to avoid worktrees altogether.** Narrowed: the advice covers only
  superprojects.

## Consequences

- At a containment level that grants an agent network access and its own credentials
  (ADR-SMT-007), Sysmith cannot stop the agent from pushing somewhere of its own choosing. What
  it guarantees is what reaches the product's reviewed branches.
- Sysmith must import the agent's result without trusting the agent's repository: its
  configuration, hooks, filter drivers and `.gitattributes` are untrusted input.
- A clone that borrows objects from the mirror breaks if the mirror prunes them. The mirror is
  not pruned while attempts are live, and shared LFS storage is never pruned automatically.
- Commit-pinned manifests for the repo tool are described by its own documentation as not
  extensively tested. Multi-repository support (PI-SMT-016) must test them before relying on them.

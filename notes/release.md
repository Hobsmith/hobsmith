**You choose where the work is done, finished work is cleared away, and nothing hangs for ever.**

**Clones, worktrees or one tree.** `workspace` under `[drive]` in `project.toml`:
- `"clone"`, the default: a clone for each item and each judge.
- `"worktree"`: a git worktree for each, for a repository so large that a clone takes long.
- `"tree"`: one folder for all, one after the other, where what was built stays, for projects that take long to build. There is no last check on a clean copy then.

Hobsmith never works in your checkout. **The workspace of a finished item is removed now.** They had been left lying; the first start with 0.4.0 clears the old ones away and says how many. One that is stuck keeps its own.

**A check has an end.** It is stopped after an hour, or after its `timeout`, with all that it started, and has failed. Before, a test with an endless loop held everything up. Scripts that decide whether an item starts, or what is
missing, have ten minutes. **If a check of yours takes more than an hour, give it a `timeout`.**

**What was it all?** `hobsmith status --usage` shows time, tokens and cost by profile, model and kind of work, and how much went into attempts that did not finish; `--days 7` for the last week.

**Also**
- A result that no longer fits what was merged since is brought up to date by Hobsmith, and its author settles the conflicts. Before, it went on in its old state.
- `approvals`, `allow`, `refuse` and the commands for plugins work from any folder of the project.
- Settings that never did anything are named by `hobsmith check` as a warning, and can go: `rigour`, `setup`, `implements`, `agent_may_run`, and checks with `sort = "agent"` or `"person"`. `sort = "command"` can be left out.

**When you come from 0.3:** `repo` of a component is no setting any more, as it had no effect; take the line out if you have it.

**Install** (Linux, x86-64; nothing has to be built):

```sh
mkdir -p ~/.local/bin && cd ~/.local/bin
curl -fL https://github.com/sjames/syscribe/releases/latest/download/syscribe-x86_64-unknown-linux-musl -o syscribe
curl -fL https://github.com/Hobsmith/hobsmith/releases/latest/download/hobsmith-x86_64-unknown-linux-musl.tar.gz | tar xz --strip-components=1 hobsmith-x86_64-unknown-linux-musl/hobsmith
chmod +x syscribe && cd -
syscribe --version && hobsmith --version   # "not found"? Put ~/.local/bin on your PATH, or log in anew
```

You also need git and an agent, such as OpenCode or Claude Code, that is set up with a model.

**Begin** with the [README](https://github.com/Hobsmith/hobsmith#begin) or `hobsmith guide setup`.

**Before you let it run:** agents write files and run commands on your machine. [SECURITY.md](https://github.com/Hobsmith/hobsmith/blob/main/SECURITY.md)
says what confines them.

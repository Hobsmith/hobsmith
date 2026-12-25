**Change the workflow while it runs: edit, save, and the next step goes by it.**

**No restart.** Edit `hobsmith/*.toml` (the workflow, profiles, checks, schedules) while a drive runs. Each running item finishes its current step, then goes on with the new settings; no finished step is done again. Before, a drive took a change only when nothing was running.
- Settings with a mistake are not used: the drive says what is wrong and goes on with those from before.
- A step that you add before the place where an item is does not reach that item, only later ones. A planning round or a task is seen through to its end first.
- Commit the edit soon: with uncommitted changes in the checkout, results are held and not merged.

**Also**
- A profile that is given another agent or model begins a session of its own. Before, it could try to go on with the session of the old one.
- The follow-up item for the open findings of a review is done when its author answers each one with the reason why it stays. Before, it stopped without a word when there was nothing to change.
- The help of `hobsmith run` says what becomes of a passed result: what the workflow says, which may be a merge.

**When you come from 0.4:** nothing to change.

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

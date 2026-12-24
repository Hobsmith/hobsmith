**It begins to work at once, skills become something you can build with, and a goal has an end.**

**One command to begin.** `hobsmith init` takes the coding agent that is on your machine (Claude Code, OpenCode, Copilot CLI, Pi, Antigravity or Muse Code) and sets it up so that it works as it
is, with the model that the agent itself is set to. Nothing has to be filled in. `--agent` names another.

**Skills and templates.**
- `hobsmith brief <item>` shows what an agent will be told, and why each part is in it, before anything runs.
- Write once what several templates need: `{{> name}}` puts in a shared part. `{{facts.test}}` puts in what your project says of itself, in skills too, so that a skill can go to the next project as it is.
- One skill for who writes and who judges: `## Steps` goes to the one, `## Judge by` to the other.
- A skill can bring its own check, and `hobsmith skills` counts how often each was used and how often the work was done again.

**Not for code alone.** A template and a complete kind for texts, and the words of all templates speak of work.

**A goal ends.** When its planner says that it is reached, you are asked; your yes closes it, and anything else goes back to the planner as what is missing.

**What you can rely on more.**
- The checks run once more on a clean copy before a result is published: what passed only because of a leftover file goes back.
- A result that approves a requirement, answers your question or accepts a decision that you keep is refused, also when it was written straight into the files.
- You hear of a check that is broken on the branch itself, once. Files that no check looked at are named to the reviewer and in the commit.
- Checks can run confined by the kernel, without your files, keys or network: `confined = true` (Linux 6.7 or newer; off by default).
- `containment = [...]` on a kind or a component now holds. **Before, it was read and had no effect.** If you relied on it to keep work with certain agents, look at what ran.

**When you come from 0.2:** `hobsmith check` may name a step that breaks a `containment` list of yours; nothing runs until that is mended. `hobsmith run` no longer starts an item that waits for
your answer. The manual has a new topic, `hobsmith guide extending`.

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

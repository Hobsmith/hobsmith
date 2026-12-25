**Easier in the first hour.** We followed our own README in new projects, with Claude Code and with a local model, and mended what stood in the way.

- `hobsmith check` warns when nothing confines an agent (`sandbox = "none"`). The manual said so, and only `hobsmith drive` did it.
- `hobsmith check` says when another project on this machine has the same name. Before, only the drive refused it.
- `hobsmith --help` is short: one line for each command, those of every day first. `hobsmith help <command>` has the rest.
- Open questions on finished items no longer stand among what needs you. `hobsmith status` counts them, and the page of `hobsmith web` folds them; they can still be answered.
- What the review of a follow-up item leaves open is said, and `hobsmith history` shows what the last review found.
- An agent may name a Python test (`tests.test_x.Case.test_y` or `tests/test_x.py::Case::test_y`) as evidence; it is no longer sent back for that.
- The manual says plainly that with `reserved = []`, as `init` writes it, the workflow approves plans and accepts decisions (ADRs) without asking you.

**When you come from 0.5.0 or 0.4:** nothing to change.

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

**A security fix. If you rely on the sandbox, take this version.**

An agent that was confined to its workspace (`sandbox = "bwrap"` or `"ecosystem"`) could leave hooks, filters or other commands in the git repository of that workspace. Hobsmith's own
git then ran them outside of the sandbox. Now the settings of that repository are put back before each use, and hooks and the like are taken out. All versions before 0.2.2 have
the fault. (0.2.1 was tagged and not released.) It was found by reading Hobsmith's own requirements against its code; we know of nobody who used it.

What stays, and is now said plainly in [SECURITY.md](https://github.com/Hobsmith/hobsmith/blob/main/SECURITY.md): the commands of your gate, such as your tests, run what the agents wrote, as you and outside of the agent's sandbox.

Also: when Claude Code is done and only waits for something that it had started in the background, Hobsmith goes on after 15 seconds. In 0.2.0 it waited until that had ended.

And a note to a running item (`hobsmith note`) is handed on live only to the first author of its workflow. A later one, such as a designer, may not be allowed to do what it asks; then it goes back to
the first author after the current step.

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

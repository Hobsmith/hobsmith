**Tell a running agent one more thing.** `hobsmith note <item> "The limit must be 8, not 16"` puts the note into the item's text, and its author goes on from the
result so far with it, without a restart. Claude Code has it with its next step, in the middle of its work; other agents after the current step. The reviewers
judge by it too. The page has it at every running item.

**If you use messages, tasks or several agents at once, take this version:** in 0.1.0 a message could be lost with "database is locked" when two parts of Hobsmith wrote
at the same moment.

Also new:

- A task that waits for an agent, such as one that asks you something, goes before the next step of a running item.
- An edit of an item's file counts as soon as it is committed, also while the item is worked on.
- `hobsmith check` names an item that asks to write what its kind may not. A merge that is held says which files are in its way.
- Two projects of the same name no longer share their saved state. The state of a project that is gone is put aside, not removed.
- Claude Code gets a shell where you set `sandbox = "none"`, for a role that has to run something. Everywhere else it has none, as before.
- Hobsmith's own model has caught up: requirements, architecture, and tests that are linked with the ones that run.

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

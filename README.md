# Hobsmith

[![Test](https://github.com/Hobsmith/hobsmith/actions/workflows/test.yml/badge.svg)](https://github.com/Hobsmith/hobsmith/actions/workflows/test.yml)

> Syscribe writes it down. Hobsmith builds it while you sleep.

Hobsmith is a factory of AI agents that runs on your own machine, for software and for any other work whose results are files. It takes work items from a
[Syscribe](https://github.com/sjames/syscribe) model, has agents do them one by one, checks and reviews every result, and merges what
passes. Requirements, decisions, tests and results stay linked, in plain files in your git repository.

A *hob* is a household spirit of English folklore that does the work at night.

- `hobsmith init` makes a project, `hobsmith guide` prints the manual.
- Linux, Rust, git and Syscribe are needed; agents run in OpenCode or Pi, with a local or a hosted model, or in Claude Code.

<img src="examples/web.png" width="480" alt="The page of hobsmith web: what needs you, the item that runs and where it is, and what finished lately">

## Install

You need Linux, git 2.40 or newer, and one of the agents, set up with a model. Hobsmith and
[Syscribe](https://github.com/sjames/syscribe) are one program each; for x86-64:

```sh
mkdir -p ~/.local/bin && cd ~/.local/bin
curl -fL https://github.com/sjames/syscribe/releases/latest/download/syscribe-x86_64-unknown-linux-musl -o syscribe
curl -fL https://github.com/Hobsmith/hobsmith/releases/latest/download/hobsmith-x86_64-unknown-linux-musl.tar.gz | tar xz --strip-components=1 hobsmith-x86_64-unknown-linux-musl/hobsmith
chmod +x syscribe && cd -
syscribe --version && hobsmith --version   # "not found"? Put ~/.local/bin on your PATH, or log in anew
```

Or build both, with a current [Rust](https://rustup.rs) and a C compiler:

```sh
cargo install --locked --git https://github.com/sjames/syscribe --tag v0.67.1 syscribe
cargo install --locked --git https://github.com/Hobsmith/hobsmith hobsmith
```

## Begin

In a git repository, new or old:

```sh
hobsmith init --name Demo --prefix DM   # writes hobsmith/ and model/, and never overwrites a file
hobsmith check                          # says "configuration ok", or what is missing
```

`init` takes the coding agent that is on your machine: Claude Code, OpenCode, Copilot CLI, Pi, Antigravity or Muse Code, in this order (`--agent` names another). It
works as it is, with the model that the agent itself is set to. How the agent is confined stands in `hobsmith/profiles.toml`, and `init` tells you. All else that can be
set: `hobsmith guide setup`, written so that an AI assistant can do it with you.

Then say what you want, and what is to be done for it. A requirement:

```sh
cat > model/Requirements/REQ-DM-001.md <<'END'
---
type: Requirement
id: REQ-DM-001
name: "Counting a text file"
status: draft
reqDomain: software
---

The program shall count the lines, the words and the characters of a text file.
END
```

And a work item:

```sh
cat > model/Plan/PI-DM-001.md <<'END'
---
type: PlanningItem
id: PI-DM-001
name: "Say exactly what is counted"
status: todo
itemType: task
achieves: [REQ-DM-001]
acceptance:
  - id: A1
    text: "Requirements say what is printed, what a word is, and what happens when the file does not exist"
metadata:
  - type: Hobsmith::WorkItem
    kind: model-work
---

Break REQ-DM-001 down into three or four requirements that can be tested.
END
```

A new project has the kind `model-work`, for work on the model itself; for code, you add a kind with your build and your tests
(`hobsmith guide setup`, step 3). Now commit, and let it run:

```sh
git add -A && git commit -m "Begin"
hobsmith drive     # works until everything is done or waits for you
hobsmith status    # what runs, and what needs you
hobsmith web       # the same as a page on your machine, where you answer and decide
```

`hobsmith guide` lists the topics of the manual.

**Before you let it run:** agents write files and run commands. [SECURITY.md](SECURITY.md) says what confines them. On Ubuntu, the
sandbox (`bwrap`) needs an AppArmor profile that grants it `userns`; `hobsmith check` tells you.

## How it is made

Hobsmith is built from a Syscribe model of its own: the decisions are in [model/Decisions](model/Decisions), the work in
[model/Plan](model/Plan). Until 23 December 2026 it was called Sysmith, and the older texts still say so. "The first product" in them is a
private project that it was tried on. The public history begins on that day too; commits that finished work items name are older and
not in it. The website, [hobsmith.work](https://hobsmith.work), was made with it, and
[its repository](https://github.com/Hobsmith/hobsmith.github.io) shows a whole project that it drives.

Want to help? See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

Apache License 2.0, see [LICENSE](LICENSE).

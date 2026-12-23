# Hobsmith

[![Test](https://github.com/Hobsmith/hobsmith/actions/workflows/test.yml/badge.svg)](https://github.com/Hobsmith/hobsmith/actions/workflows/test.yml)

> Syscribe writes it down. Hobsmith builds it while you sleep.

Hobsmith is a software factory of AI agents that runs on your own machine. It takes work items from a
[Syscribe](https://github.com/sjames/syscribe) model, has agents do them one by one, checks and reviews every result, and merges what
passes. Requirements, decisions, tests and results stay linked, in plain files in your git repository.

A *hob* is a household spirit of English folklore that does the work at night.

- `hobsmith init` makes a project, `hobsmith guide` prints the manual.
- Linux, Rust, git and Syscribe are needed; agents run in OpenCode or Pi, with a local or a hosted model, or in Claude Code.

![The page that shows a run: the workflow of an item, where it is, and what is finished](examples/watch.png)

## Install

You need Linux, git 2.40 or newer, a current Rust, and one of the agents. Hobsmith needs a newer Syscribe than the last release, so
both are built from their source:

```sh
cargo install --locked --git https://github.com/sjames/syscribe --rev df3df8ee syscribe
cargo install --locked --git https://github.com/Hobsmith/hobsmith hobsmith
```

## Begin

In a git repository, new or old:

```sh
hobsmith init --name Demo --prefix DM   # writes hobsmith/ and model/, and never overwrites a file
hobsmith guide setup                    # what to set, step by step; written so that an AI assistant can do it with you
hobsmith check                          # says what is still missing: the models in hobsmith/profiles.toml, first of all
```

Then write a work item in `model/Plan`, commit, and let it run:

```sh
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

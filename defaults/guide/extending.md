# Extending Hobsmith

Hobsmith itself is small on purpose: what a product needs is put in from outside. Nothing of the following needs a change of Hobsmith's own code, but
for the last. Take the first row that does what you want: the higher, the less there is to look after.

| You want | You write | Where | Topic |
|---|---|---|---|
| agents that know how things are done here | a **skill**, a **template**, a shared **part** | `hobsmith/skills/`, `templates/`, `parts/` | `skills`, `content` |
| another order of work, another judge, another way back | a **workflow**: steps, and where each verdict leads | `kinds.toml` | `workflows` |
| something checked by a program | a **check**: any command | `components.toml` | `files` |
| a program that decides where the work goes | a **command step** of a workflow | `kinds.toml` | `workflows` |
| an item that starts only under a condition of yours | an **entry script** | `entry` in `kinds.toml` | `files` |
| work written when something is missing | a **gap rule**, with a query or a script of yours | `kinds.toml` | `files` |
| something done at a time, or after a merge | a **task** with a **schedule** | `kinds.toml` | `files` |
| to be told | an **alarm command** | `[notify]` in `local.toml` | `files` |
| mail, a messenger, an issue tracker, a calendar | a **plugin**: events that come in, actions that go out | `hobsmith/plugins/<name>/` | `plugins` |
| your own view, statistics, another program that steers | the **JSON output** and the **event stream** | `--json`, `events.jsonl` | `operating` |
| a coding agent that Hobsmith does not know | an **adapter**, in Rust | `src/agent.rs` | below |

## What a program of yours gets, and what it answers

Each is an ordinary command, in any language. None links against Hobsmith.

| Program | Gets | Answers |
|---|---|---|
| check | the workspace as its folder | exit code 0 is a pass; the end of its output goes to the author |
| command step | the workspace; the facts of the walk in the file named by `HOBSMITH_EVENT` | exit code, or `{"verdict": "...", "reason": "..."}` as its last line |
| script of a task | a fresh clone of the product's branch, and `HOBSMITH_EVENT` | the same |
| entry script | the item's id in `HOBSMITH_ITEM` | exit code 0 lets the item start |
| script of a gap rule | the product's folder | a JSON list of `{"id": "...", "name": "..."}`: what is missing |
| alarm command | a title and a message as its last two arguments; `HOBSMITH_PRODUCT`, `HOBSMITH_EVENT`, `HOBSMITH_ITEM` | nothing |
| plugin | one JSON request on its input | one JSON answer on its output |

A check may take an hour, or as long as its `timeout` says; a script that decides whether an item starts, or what is missing, ten minutes. Then Hobsmith stops it with
all that it started, and that is a failure.

Checks and scripts run as you and outside of an agent's sandbox; the checks of an environment can be confined (`confined = true`, topic `files`). A plugin is confined to what its `plugin.toml` names, and does nothing before you have
enabled it.

## A decision by a program

This step sends an item that touches the database to a second judge, and all others straight on:

```sh
#!/bin/sh
# hobsmith/rules/route.sh
if git diff --name-only HEAD~1 | grep -q '^db/'; then
  echo '{"verdict": "database", "reason": "it changes the schema"}'
else
  echo '{"verdict": "other", "reason": "no change of the schema"}'
fi
```

It is named as a check in `components.toml`, stands as `command = "route"` in a step of the workflow, and `on = { database = "dba", other = "land" }` says where
each answer leads.

## Steering it from another program

- `hobsmith next --json`, `status --json`, `brief --json` and most other commands print one JSON document with a `shape` that says its version.
- `hobsmith watch --json` prints what is now, and then each event as it comes. `events.jsonl` in the state folder holds them all.
- `hobsmith pause`, `resume`, `answer`, `accept`, `send-back`, `note` and `priority` decide in your name. An agent that Hobsmith started may not use them.
- The model is files in git: a program can write a work item as well as you can. It counts when it is committed.

## Sharing it

The `hobsmith/` folder is committed with the product, so whoever clones the product has it all. Skills that take their words from `[facts]` in `project.toml` can be
copied to another product as they are. A plugin can be signed by its maker. Agents cannot change this folder: their lessons go into a skill only when a
reviewer has kept them.

## Another coding agent

Hobsmith knows OpenCode, Claude Code, Pi, Antigravity, Muse Code and Copilot CLI. If yours can print what one of these prints, set `program` of the ecosystem to a script
that starts it. Otherwise it needs an adapter: the trait `Adapter` in `src/agent.rs`, which starts the program with a brief, reads its output for signs of life and
for the usage, and finds the result file. The one for Pi is a short example. Adapters are part of Hobsmith's code and are not loaded at run time.

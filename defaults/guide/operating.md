# Operating Hobsmith

Run every command from the product's repository, or give `-C <dir>`. Most commands take `--json` for
machine-readable output.

## The commands you use every day

| Command | Use |
|---|---|
| `hobsmith check` | validate the layout, configuration, tools and graphs. Run it after every edit; it exits non-zero on a problem |
| `hobsmith next` | what Hobsmith would do next, and why the rest cannot start. Changes nothing |
| `hobsmith drive` | run on its own: reconcile, run every item that can start, plan every goal that needs it, repeat until what is left waits on a person or is blocked |
| `hobsmith drive --stay` | the same, but it does not end: when nothing can start it waits for a decision or a change, then goes on |
| `hobsmith answer <item>#<q> "<text>"` | answer a question for the owner |
| `hobsmith accept <item>` | merge a result that waits on its branch, and mark the item done |
| `hobsmith note <item> "<text>"` | add to an item's text, also while it is worked on: its author goes on from the result with it |
| `hobsmith send-back <item> "<notes>"` | give a waiting result back to its author with your notes |
| `hobsmith priority <item> <level>` | `low`, `medium`, `high`, or `urgent` (a running item makes way after its current step) |
| `hobsmith web` | a page in the browser to follow the work and the agents, answer, accept, send back, set priorities and pause. The hob at its top asks when something needs you, works, winks when an item has passed, and sleeps |
| `hobsmith pause`, `resume`, `stop` | let running items finish their current step, then wait, go on, or end the drive. `stop --now` cuts the step short |
| `hobsmith run <item>` | drive one item until it passes, is blocked or runs out of attempts. Its workflow says what becomes of a passed result: `hobsmith:merge` merges it, `hobsmith:hold` leaves it on the branch `hobsmith/<id>` for you |
| `hobsmith plan <goal>` | run one planning round for a goal |
| `hobsmith approvals`, `allow`, `refuse` | the actions of plugins that wait for a person, and the answer |
| `hobsmith plugins` | the plugins, what they bring, do and may touch, who signed them, and which are enabled |
| `hobsmith plugin install`, `enable`, `verify`, `sign` | copy a plugin into the product, agree to it, check its signature, sign one |
| `hobsmith sources <id>...` | compares elements with the text of what they cite (needs a node `hobsmith:check-sources`) |
| `hobsmith gaps` | what the gap rules find missing; `hobsmith gaps <goal>` writes the work items now |
| `hobsmith task [<name>]` | list the tasks and those under way, or start one now |
| `hobsmith trial` | try the reviewer on a planted fault; `--report` shows what the trials say so far |
| `hobsmith schedule` | the schedules, and when each ran last and runs next |
| `hobsmith scout <goal>` | let the goal's scout look for work now |
| `hobsmith reconcile` | bring the model up to date: release approved planned items, mark `done` the items whose branch has been merged |
| `hobsmith status` | is a driver alive, what does it run, what waits on a person. Open questions on finished items are only counted: no work waits for them, and `hobsmith web` shows them. Exit 0 well, 1 stalled, 2 something waits on a person |
| `hobsmith status --usage` | time, tokens and cost by profile, model and kind of work, and how much went into attempts that did not finish; `--days 7` for the last week |
| `hobsmith watch` | live view; `--json` a snapshot then every event as JSON lines; `--serve` a read-only HTTP server for a viewer; `--once` the snapshot only; `--item <id>` one item |
| `hobsmith init` | set a project up, with the agent that is on this machine; `--agent`, `--name`, `--prefix` |
| `hobsmith skills` | how often each skill and lesson was given, and how often the work made with it was done again |
| `hobsmith brief <item> [<step>]` | the brief that an agent would get now, and why each skill and section is in it or not. Nothing runs |
| `hobsmith log <item>` | what an agent did in an item's attempts (tools, text, tokens); `--follow` keeps following |
| `hobsmith history <item>` | an item's runs: nodes walked, attempts, checks, reviews, and what the last review found |
| `hobsmith graph <kind>` | print a kind's workflow graph as TOML |
| `hobsmith guide` | this manual |

Run `hobsmith drive --stay` in the background (under `nohup`, `tmux` or a systemd user service); it writes
`heartbeat.json` so `hobsmith status` can tell a live driver from a dead one. Only one drive runs on a product.

## Stopping and going on

Hobsmith saves where each item is at every step, with its result, its review findings and its counts. When a
drive ends in any way (`hobsmith stop`, `SIGTERM`, a crash, a power cut), the next one goes on from the step
that was running, and keeps the files the agent had written. An item that stopped on its own (its attempts
used up, a question to the owner) goes on from its last result once the reason is dealt with. `hobsmith status`
lists such results as `kept`. If the item's text was changed meanwhile, the author starts from its result with
the new text. A planning round is not saved: it starts again.

## One more thing

`hobsmith note PI-XX-003 "The limit must be 8, not 16"` writes the note into the item's text, with who gave it and when, and commits it. When the
item is under way, its current step ends first; then the author goes on from the result so far with the note, and the checks and reviews follow
anew. The reviewers read the item's text, so they judge by the note too. The page has it at every running item ("Add a note").

The first author of the workflow is told at once where its agent takes messages while it works (Claude Code so far) and has the note with its next step; then nothing is begun
anew. `hobsmith note` says which of the two it is.

An edit of the item's file does the same as soon as it is committed. A result that waits for you is given back with `send-back` instead, and
what is done gets an item of its own.

## Work that comes back

Give an item `recurs: monthly` (or `weekly`, `every 6 weeks`, `{ every: P1Y, on: "06-01" }`; `syscribe help due` has all of it), and it is
done again whenever it is due: "look for newer versions of what we depend on". A drive that stays (`hobsmith drive --stay`) starts it on the day.

- After its result is merged, Hobsmith logs the time under `completions:` with the commit, and the item stays `todo`. It does not set it to
  `done`: that would end the recurrence, and is how you end it yourself.
- When the author looked and found nothing to change, that counts as done too, with what it said as the note. No review sees such a time.
- A time that failed is tried again the next day.
- `syscribe due` shows what is due and when each was done last.

To run a task of `kinds.toml` at a time of the day or after a merge, use a schedule (see the topic `workflows`).

## A first run on a product

1. `hobsmith check` is clean.
2. Create a goal in the model (a `PlanningItem` with `Hobsmith::WorkItem` `kind: goal`) and a plan
   approval path (see "Deciding as the owner").
3. `hobsmith plan <goal>`: an agent proposes items; the review and the workflow approve them
   (or the owner does), and they appear as `todo` items.
4. `hobsmith next` lists what can start. `hobsmith run <item>` on a small one; read `hobsmith history <item>`
   and the branch `hobsmith/<item>`.
5. Merge what you like by hand once, then `hobsmith reconcile`; or let the graph's `hobsmith:merge` do it
   and run `hobsmith drive`.

## A work item

A work item is a file of the model, for example `model/Plan/PI-TL-001.md`:

```markdown
---
type: PlanningItem
id: PI-TL-001
name: Count the words of one file
status: todo
itemType: task
achieves: [REQ-TL-001]        # a requirement id; or give `parent: PI-TL-000` (a goal or another item)
metadata:
- type: Hobsmith::WorkItem
  kind: code
  writes: ["src/tally/**", "tests/**"]
---

What to do, in the words an agent needs: files to write, the behaviour, how it is checked.
```

Use `syscribe -m model next-id PI-TL` for a new id; never invent one. `syscribe -m model template PlanningItem` shows
the fields. `syscribe validate` may warn about a requirement with no `shall` or no child: harmless. An item's status
is `todo`, then `in-progress` while Hobsmith holds it (`claimedBy`), then `done`; a dropped or stuck item is `blocked`.

## Deciding as the owner

Hobsmith asks a question by writing it into the model on the item concerned (a `question` entry with an
id such as `#Q4`), and by raising an alarm if `local.toml` has a `[notify]` command. `hobsmith status`
and `hobsmith next` list what waits. Decide with:

```
hobsmith answer PI-XX-001#Q4 "Approved"
hobsmith accept PI-XX-002
hobsmith send-back PI-XX-003 "The limit must be 8, not 16"
```

A decision is applied at once, also while a drive runs: the command puts it in the drive's inbox and prints
what became of it. With no drive running, the command applies it itself. `--by <name>` says who decides (the
default is git's `user.name`). An agent that Hobsmith started may not use these commands.

`hobsmith web` serves the same decisions as a page, at `http://127.0.0.1:7879/`. "Technical view" draws an item's whole workflow as a circuit: every step with its agent and model, every decision with all its answers and how often each was taken, tries used against the limit, checks, and the running session's tokens; under it stands every decision in order, with its reason. "Bigger picture" draws the loop around the items (plan, do, merge, test, plan again) with where it is, what else brings new work and when, and all work items: what is done, and the open ones in the order they can be done, with what waits for what.
A running item is drawn as a flow chart of its kind's workflow: the way from start to end, where it is, what is next, and which ways back
were taken and how often. "Watch the agent" on a running item shows what
its agents say and do as it happens, and "How it went" the same for a finished one; `hobsmith log <item> --follow` is that in the terminal. It listens on this machine only, and its
printed address holds a token: whoever has it can decide in your name, so do not pass it on. `--new-token` makes the old
one useless.

To open it on a phone, use Tailscale: install it on this machine and on the phone under one account, turn on HTTPS for the
tailnet, then run

```
tailscale serve --bg 7879
hobsmith web --name <this machine>.<your tailnet>.ts.net
```

and open the `https://` address that is printed. The page still listens on this machine only; Tailscale takes the
connection, encrypted, from your own devices and hands it over. Do not use `tailscale funnel`, which opens it to the
internet; what comes that way is refused. Turning on HTTPS puts the machine's full name in the public log of certificates:
give the machine a name that says nothing about you first. When a phone is lost, remove it from the tailnet and run `--new-token`.
 What reaches the owner:
the graph's `person` node (a verdict no edge handles, or an edge that names it), a decision the
project reserves (`[owner] reserved`), and what no agent can obtain (a document, an account, hardware).
Accepting an ADR or approving a plan on the owner's behalf is the owner's choice: only when
delegated in `[owner]`.

## What is stored and where

`~/.local/state/hobsmith/<product>/`:

- `journal.sqlite`: items, attempts (with profile, model, prompt version, tokens, cost), visits, content
  records, checks, reviews, alarms, id reservations. Read it with `sqlite3`; never edit it.
- `events.jsonl`: every event of the product in order, one JSON object per line (`v`, `seq`, `at`,
  `run`, `item`, `kind`, `type`, ...). Old files are rotated and gzipped (`events.jsonl.N.gz`).
  Event types: `work_start` (with the versions of Hobsmith, Syscribe and git), `drive_start`, `drive_settings`, `drive_idle`, `drive_end`, `decision`, `gap`, `nudge`, `handover`, `task_node`, `task_end`, `trial`, `results`, `item_start`, `item_end`, `node_enter`, `node_exit`, `limit`,
  `attempt_start`, `attempt_end`, `agent`, `check`, `review`, `waiting`, `alarm`, `outage`, `outage_end`.
- `walks/<item>.json`: where an unfinished item is, for its next run; `inbox/`: decisions waiting to be applied;
  `control.json`: a pause or a stop.
- `work/<item>/`: the item's workspace, removed when it is finished; `logs/`: each agent's own log; `heartbeat.json`.

## Outages

When a run fails and its model server does not answer, or Claude's usage limit is rejected, Hobsmith
does not count an attempt: it waits (probing a local endpoint every 30 s, or until the limit's reset
time), then runs the same brief again. After `[drive] outage_wait` (default 12h) the attempt ends as
`infra_error`, an alarm is raised, and the run fails with the item untouched. `hobsmith watch` shows the
wait.

## When something stops

| Symptom | Look at | Usual cause and fix |
|---|---|---|
| `hobsmith check` fails | its message names the file and key | fix that key; re-run |
| An item waits ("turn: person") | `hobsmith next`, the item's questions | answer it, or add a node so the graph decides next time |
| An item is held on `hobsmith/<id>` | `hobsmith history <id>` | an `owner` verdict, a conflict its author could not resolve, or a dirty checkout: `hobsmith accept` or `hobsmith send-back` |
| `status` says `BROKEN check` | the check itself, on the product's branch | it failed before any result was made, so it is held against none and finds no new fault: mend it first. You get an alarm (`failed`) once until it passes again |
| An item failed with attempts used up | `hobsmith history`, `hobsmith log` | read the digest; split or rewrite the item, or raise the profile's limits |
| An agent refused (changed a protected path) | the attempt's reason | the template or a skill should say what it may write |
| The driver is stalled (`status` exit 1) | `heartbeat.json`, `hobsmith log --follow` | a hung agent or model server; stop the drive, restart it |
| Nothing starts | `hobsmith next` | dependencies not `done`, write paths overlap a running item, the machine or a profile has no free slot |
| An agent keeps making the same mistake | the failed attempts' logs | write a skill (or a lesson) and give it to that kind |

Never edit the journal, the state folder or a workspace by hand while a drive runs. Avoid committing to the
product's checkout while a drive runs: decide with the commands above, and `hobsmith pause` for other edits.

## Change the settings while a drive runs

Edit `hobsmith/*.toml` (the workflow graph, profiles, checks, schedules) and save. Nothing has to be restarted:

- Each running item finishes its current step. Then the drive takes the new settings, and the item goes on at its next step with them.
- What an item has behind it is not repeated: a step put in before the place where it is does not reach it. When its next step
  is no longer in the graph, it starts over from its result.
- Settings with a mistake are not used. The drive says what is wrong and goes on with those from before; `hobsmith check` tells you the same.
- Commit the edit soon: with uncommitted changes in the checkout, results are held and not merged.

A planning round or a task is seen through to its end first, and nothing new starts meanwhile. Templates and skills are read
each time they are used.

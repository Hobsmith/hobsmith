---
type: ADR
id: ADR-SMT-051
name: "Messages of any channel become work"
status: accepted
amendments:
  - date: 2026-12-23
    by: claude
    reason: "An answer to a trusted sender is sent without a person's approval"
    kind: scope-change
    ref: PI-SMT-097#Q1
---

## Context

The owner wants one Hobsmith that makes work of what comes in: it watches for messages, understands them and plans what follows. "Email is just a channel - so we must generalize it. It can be telegram or any other
mechanism." (23 December 2026)

Plugins bring events and do actions already (ADR-SMT-048), but every event has fields of its own, so a task is written for one channel. And the action that writes a work item was made for chores that come back: while its last
item is open it writes no other, so a second message would be left lying.

## Decision

- **A message is the same whatever brought it.** A plugin that is a channel offers the event `message` and the action `reply`. A message has `id`, `text`, `from` (who, as the channel knows them), `conversation` (what it belongs
  to: a thread, a chat, an issue) and, if there is one, `title` and `name`. `reply` takes `conversation`, `to`, `answers` (the id of the message) and `text`. What only one channel has stays in `data`, and no task needs it.
- **One front desk for all channels.** A schedule with `event = "*/message"` takes the messages of every enabled channel. A new channel is a new plugin and no new task.
- **`hobsmith:reply` answers where the message came from.** The task does not name the channel. Who gets the answer is taken from the message and never from the agent.
- **Each message has its own work.** In a task that a message started, `hobsmith:write-item` writes an item for that message, whatever else is open, and never two for the same one. The agent chooses by its verdict
  what it becomes: an answer, a work item of a kind, or a goal, which is then planned as every goal is. The item names the message it came from.
- **What a stranger asks for waits for a person.** The item is shown whole, in the same list as other actions, before it is written. A sender may be named in this machine's settings as trusted; then it is written at once. That counts only for a
  channel that can prove who writes (`sender = "proved"` in its plugin.toml), as the account of a messenger does. The sender's line of a mail proves nothing.
- **An answer to a trusted sender needs nobody**, on a channel that proves who writes, unless the project's `ask` names `reply`. Otherwise the owner would have to allow each answer to themselves. Every other answer waits as the plugin says.
- **The conversation goes on.** The front desk is given what was said before in it, and which items came of it. When such an item is done, dropped or has a question, that starts a task as well, which can tell the one who asked.
- **Several products come after that.** A front desk of its own, which hands each request to the product it is about, needs only what is decided here. How products share a machine is not decided here.

In this order: the message, the front desk and `reply`; an item for each message, and the approval; the conversation and the news of its items; then a channel to a real service, Telegram first, as it proves who writes and needs no server.

## Alternatives considered

- **A task for each channel.** Works today. The same rules would stand in it several times, and differ soon.
- **A built-in mail client.** One channel for good, and its faults in the core.
- **Work starts from any message.** Whoever knows the address could have this machine work for them, or against its owner.
- **Trust in what the agent makes of the sender.** The agent reads what the sender wrote.
- **A chat in which the agent acts at once.** Others do that. Here a message becomes work that is checked and recorded.

## Consequences

- The example `folder-mail` becomes a channel; its old event and action go.
- A channel that cannot prove its senders always needs a person before work begins, so nobody can start it from outside alone by mail.
- What people write is kept in the journal and, for an item, in the model. Whoever publishes the repository publishes that too; the front desk can be told to leave the text out.

## Accepted

Accepted by the owner on 23 December 2026, before it was built.

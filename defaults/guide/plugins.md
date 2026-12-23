# Plugins

A plugin connects a product with something outside it: mail, a messenger, an issue tracker, a build server. It is a folder with a
`plugin.toml` and one or more programs, in any language. It can bring **events**, each of which starts a task, and offer **actions**, which a
task can do. Hobsmith starts a program, writes one JSON request to its input and reads one JSON answer from its output.

`examples/plugins/folder-mail` in Hobsmith's repository is a mailbox made of two folders. Copy it to try all this without an account.
`examples/plugins/telegram` is a chat with a Telegram bot: make a bot with @BotFather and give its token as the secret `TELEGRAM_TOKEN` in local.toml.

## Channels: messages become work

Mail, a messenger, comments of an issue tracker: whatever brings what people write is a **channel**. A plugin is one when it has the event `message` and the action
`reply`. A task never names the channel, so a new channel is a new plugin and nothing else.

```toml
# check: kinds
[schedule.desk]
event = "*/message"                 # the messages of every enabled channel
task = "front-desk"

[task.front-desk]
description = "Read a message and decide what it becomes"

[task.front-desk.workflow]
start = "read"

[task.front-desk.workflow.node.read]
role = "front-desk"
profile = "reader"
template = "templates/desk.md"      # has {{out.event}}, the message, and {{out.conversation}}, what was said before and what came of it
changes = false
verdicts = ["answer", "work", "goal", "leave"]
on = { answer = "answer", work = "work", goal = "goal" }

[task.front-desk.workflow.node.answer]
action = "hobsmith:reply"           # sends the agent's `text` back where the message came from

[task.front-desk.workflow.node.work]
action = "hobsmith:write-item"      # one item for each message, with the agent's `name`, `text` and `acceptance`
write = { kind = "model-work" }

[task.front-desk.workflow.node.goal]
action = "hobsmith:write-item"
write = { kind = "goal" }           # which Hobsmith then plans

[schedule.news]
event = "*/news"                    # work that a message asked for is done, was stopped, or has a question
task = "tell"

[task.tell.workflow]
start = "say"

[task.tell.workflow.node.say]
role = "front-desk"
profile = "reader"
template = "templates/news.md"
changes = false
verdicts = ["answer", "leave"]
on = { answer = "answer" }

[task.tell.workflow.node.answer]
action = "hobsmith:reply"
```

- The agent writes its verdict to its result file with `summary`, `text` and, for work, `name` and `acceptance` (a list): say so in the template.
- Who gets an answer is taken from the message. The agent cannot choose it.
- **What a stranger asks for waits for a person**, who sees the whole item before it is written (`hobsmith approvals`), and so does each answer, unless the plugin says that it needs nobody.
  Whom you trust stands in local.toml. Their wishes are written at once, and answers to them are sent at once unless the project's `ask` names `reply`:

```toml
[product.my-product.plugin.chat]
trusted = ["12345678"]              # as the channel names them, in `from`
```

  That counts only for a channel that proves who writes (`sender = "proved"` in its plugin.toml). Anyone can put any sender into a mail.
- What people write is kept in the journal, and with an item also in the model. Whoever publishes the repository publishes it too.

A message, as the program of the event `message` tells it, and the input of `reply`:

```json
{"id": "77", "from": "12345678", "name": "Ann", "conversation": "12345678", "title": "", "text": "The start page should name local models first."}
```

```json
{"to": "12345678", "conversation": "12345678", "answers": "77", "text": "That is done."}
```

`conversation` is what belongs together: a thread, a chat, an issue. `title`, `name` and `data` may be left out.

## What a plugin says of itself

`hobsmith/plugins/<name>/plugin.toml`:

```toml
name = "calendar"                   # the same as the folder's
version = "0.1.0"
description = "A calendar on the network"

[event.begins]
description = "A meeting begins within the hour"
run = "python3 calendar.py"         # a command line, run in the plugin's folder
every = "2m"                        # how often Hobsmith asks
timeout = "1m"                      # default 1m

[action.note]
description = "Add a note to a meeting"
run = "python3 calendar.py"
input = ["meeting", "text"]         # its fields; a task gives every one
approval = "person"                 # the default; "none" for an action that does no harm
repeatable = false                  # true: doing it twice with the same key is the same as doing it once

[needs]                             # all it gets; see "What it may touch"
network = ["calendar.example.org:443"]
secrets = ["CALENDAR_PASSWORD"]         # in the environment of its programs
folders = ["folder"]                # settings whose value is a folder that it reads and writes
```

## Installing and enabling it

A plugin belongs to one product: it stands in `hobsmith/plugins/<name>/` of its repository and is committed with it.

```
hobsmith plugin install ~/Downloads/calendar     # copies it there; it does nothing yet
hobsmith plugin enable calendar                  # shows what it wants and who signed it, asks, and writes this into project.toml
```

```toml
[plugin.calendar]
version = "0.1.0"
digest = "sha256:..."               # over every file of the plugin; written by `enable`
signed_by = "ann"                   # when a publisher this machine trusts had signed it
settings = { folder = "work" }     # given to its programs
ask = ["note"]                      # actions a person has to allow although the plugin says "none"
```

When a file of the plugin changes, it stops until somebody enables it again. `install` refuses a version older than the one that is there,
which may have a hole that the newer one closed, unless you say `--older`.

What belongs to one machine stands in local.toml. A secret is a command that prints it, so that the secret itself is in no file of Hobsmith's:

```toml
[product."My Product".plugin.mail]
settings = { user = "me" }          # over those of project.toml

[product."My Product".plugin.mail.secrets]
CALENDAR_PASSWORD = "pass show mail"
```

`hobsmith plugins` shows what is there, what is enabled, what each brings and does, and how many events came. `hobsmith check` says what is wrong.

## What it may touch

The kernel confines the programs of a plugin (Landlock and seccomp; Linux 6.7 or newer, no privilege needed). They can

- read the system's programs and libraries, `/etc`, and their own folder;
- write to a home of their own in the state folder, and to the `folders` they name;
- connect to the TCP ports in `needs.network`; without any, they have no network at all.

They cannot read your files or the product, change themselves, talk to other programs of the machine, or look into their memory. What is
**not** enforced: the *host* in `needs.network`. A plugin that may use port 993 can reach port 993 of any machine, and with any network it can send
small packets such as those that look up names. So a plugin that gets both a secret and the network has to be trusted with the secret.

`unconfined = true` under `[plugin.<name>]` lifts all this. `hobsmith plugins` says so.

## Who made it

The maker signs the folder with a key of OpenSSH, such as the one used for a code forge:

```
hobsmith plugin sign ./mail --key ~/.ssh/id_ed25519     # writes plugin.sig; do it again after every change
hobsmith plugin verify ./mail
```

The one who runs it says in local.toml, which is on the machine and in no repository, whom it trusts:

```toml
[publisher.ann]
keys = ["ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAI..."]

[plugins]
signed_only = true                  # run nothing else, whatever a project says (default false)
```

- A signature that does not fit the files stops the plugin always.
- One by an unknown key is shown with its fingerprint and counts as none. Get a maker's key from the maker, not from where the plugin was.
- Once a trusted publisher had signed a plugin, the next version has to be signed by the same one, unless you say `--new-signer`.
- Take a key out of local.toml when it was stolen: what it signed is not trusted any more.

A signature says who made a plugin and that nobody changed it since. It does not say that the plugin is good.

## An event starts a task

```toml
[schedule.calendar]
event = "calendar/begins"             # instead of `cron`
task = "prepare"

[task.prepare]
description = "Prepare a meeting, or leave it"

[task.prepare.workflow]
start = "read"

[task.prepare.workflow.node.read]
role = "assistant"
profile = "reader"
template = "templates/meeting.md"   # has {{out.event}}, the event's title, text and data
changes = false
verdicts = ["note", "leave"]
on = { note = "write" }

[task.prepare.workflow.node.write]
action = "plugin:calendar/note"
with = { meeting = "{{event.id}}", text = "{{answer.text}}" }
on = { refused = "read" }           # its verdicts: done, failed, refused
limit = { visits = 3, on = "person" }
```

- Each event starts the task once, by its id, also after a crash. At most five are under way at a time.
- `with` fills every field: `{{event.<field>}}` from the event or its data, `{{answer.<field>}}` from the last agent's answer. Take from the
  event what must not be the agent's choice, such as which meeting it is.
- A script of the task finds the event in `.hobsmith/out/event.md`.

## Nothing leaves without a person

An action is written down with its whole input before anything happens. Unless plugin and project both let it pass, the task then waits,
and holds no place meanwhile. `hobsmith approvals` and the page of `hobsmith web` show exactly what would be done; `hobsmith allow <number>` or
`hobsmith refuse <number> "why"` answers. An agent cannot answer.

When Hobsmith is stopped in the middle of an action, nobody knows whether it was done. A `repeatable` one is done again with the same key;
any other asks a person again.

## What strangers write

Whoever can send a mail can write to the agent that reads it. So:

- The agent proposes and cannot act: it picks a verdict, and the action takes only the fields that `with` gives it.
- Its profile needs a sandbox. `hobsmith check` refuses a task of an event whose agent runs without one, unless the schedule says
  `unconfined = true`.
- A plugin reads the same text. It is confined, but it can do all that it `needs`: read it before you enable it.

## Writing one

A request for an event, and its answer:

```json
{"protocol": 1, "event": "begins", "settings": {"folder": "work"}, "state": {"last": 41}}
```

```json
{"events": [{"id": "42", "title": "Release", "text": "What is left to do?", "data": {"with": "ann@example.org"}}], "state": {"last": 42}}
```

`id` is what makes an event the same event; telling one again does no harm. `state` is optional and comes back in the next request.

A request for an action, and its answer:

```json
{"protocol": 1, "action": "note", "key": "My Product-7", "input": {"meeting": "42", "text": "Two items are open."}, "settings": {"folder": "work"}}
```

```json
{"ok": true, "message": "added"}
```

`key` is the same whenever this one action is done again; give it to a service that knows such keys. `"ok": false` with a `message` is a
failure. A program that ends with an error, prints something else or takes too long has failed too; the last line of its error output is the reason.

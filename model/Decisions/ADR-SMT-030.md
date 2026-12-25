---
type: ADR
id: ADR-SMT-030
name: "Sysmith publishes what happens as a stream of events, with snapshots, for any viewer to draw: sysmith watch in text, as JSON lines, or served over HTTP"
status: accepted
---

## Context

`sysmith status` (ADR-SMT-023) shows a snapshot: the driving process, each running item, the node of
its workflow (ADR-SMT-028) and how long it has run. Everything else is spread over the journal, the
agents' logs and the workspaces, and only SQL or reading an agent's JSONL gets it out. While
the first product was driven, the owner asked what was happening inside an attempt, and the answer had to
be read by hand from OpenCode's log: the tool calls, the edits, the long pauses of the model, the
tokens.

The owner asked (20 December 2026) for a watch mode whose data can be used to make a
visualisation. Sysmith is a generic orchestrator (ADR-SMT-028): it should publish facts in a stable
form and leave the drawing to whatever the owner chooses: a page, a dashboard, a terminal view.

## Decision

### 1. One stream of events per product

The driving process appends every event to `events.jsonl` in the product's state directory, one JSON
object per line, written whole and in order. Each event has:

| Field | Meaning |
|---|---|
| `v` | the format's version, 1 |
| `seq` | its number, rising by one, never reused for the product |
| `at` | the time, RFC 3339 with milliseconds |
| `run` | the id of the driving process's session (`drive` or `run`) |
| `item`, `kind` | the work item and its kind, where there is one |
| `type` | one of the types below |

| Type | Extra fields |
|---|---|
| `drive_start`, `drive_end` | `command`, `pid`; at the end `reason` |
| `item_start`, `item_end` | `base`; at the end `outcome`, `branch`, `commit`, `attempts`, `cost_usd`, `duration_ms` |
| `node_enter` | `node`, `sort`, `visit`, `came_from`, `verdict_in`, `variant` |
| `node_exit` | `node`, `verdict`, `reason`, `to`, `duration_ms` |
| `limit` | `node`, `visits`, `to` |
| `attempt_start`, `attempt_end` | `attempt`, `role`, `profile`, `model`; at the end `exit`, `tokens`, `cost_usd` |
| `agent` | `attempt`, `what` (`tool`, `text`, `turn`), `tool`, `target`, `summary`, `tokens` |
| `check` | `check`, `verdict`, `duration_ms` |
| `review` | `verdict`, `findings` (counts by severity), `summary` |
| `waiting` | `who` (`person`, `owner`), `question` |
| `alarm` | `name`, `message` |

`agent` events come from the agent's own log as it is written. Each ecosystem's adapter turns its
log into the same few fields, so a viewer does not need to know OpenCode or Claude Code. `target`
is the file or command a tool acted on, cut to 200 characters; whole outputs stay in the agent's
log, whose path `attempt_start` gives.

Events are facts, not text for people. The progress lines of `drive` and `run` stay as they are.

### 2. Snapshots

`sysmith watch --json --once` prints one snapshot, for a viewer that starts in the middle:

- the driving process and its heartbeat (ADR-SMT-023);
- for each running item: its kind, its workflow graph (nodes with their sort, edges with their
  verdicts, limits), the node it is at, the path walked so far with each verdict, and its current
  attempt with the agent's last activity;
- what waits on a person, and what `sysmith next` would do;
- `seq`, the number of the last event the snapshot includes.

A graph is the same JSON that `sysmith graph <kind> --json` prints, so a viewer can draw the graph
once and then move along it with `node_enter` and `node_exit`.

### 3. `sysmith watch`

- `sysmith watch`: a text view for a terminal, redrawn as events come.
- `sysmith watch --json`: the snapshot, then every event after it as JSON lines, until stopped.
  `--from <seq>` resumes after an event already seen; `--item` keeps one item.
- `sysmith watch --serve [address]`: an HTTP server, on `127.0.0.1` by default, with
  `GET /snapshot` (the snapshot), `GET /events` (server-sent events, resumable with
  `Last-Event-ID` as `seq`), `GET /graph/<kind>` and `GET /history/<item>` (an item's past events
  from the stream and the journal). It serves no page of its own and changes nothing: it is read
  only. It listens beyond the machine only when the owner gives another address.

`watch` reads the stream and the journal; it does not need the driving process, and several may run
at once.

### 4. Keeping the stream

The stream is rotated by size (default 50 MB, `[watch] keep` in the product's local settings);
rotated files keep their numbering. The journal stays the record of what happened (ADR-SMT-013);
the stream is how it is seen as it happens, and may be deleted without losing a decision.

## Alternatives considered

- **Sysmith draws the visualisation itself** (a web page in Sysmith). Rejected for now: it ties
  Sysmith to one view. A page can be written on top of `--serve`, and may ship as an example.
- **Viewers read the journal directly.** It has no agent activity, no node visits as they happen,
  and its tables are Sysmith's to change. The stream is a published format with a version.
- **OpenTelemetry traces.** A good fit for spans (item, node, attempt), and an exporter can be added
  later from the same events; not a first step, since it needs a collector to see anything.

## Consequences

- Any viewer works from one documented format, for live and past runs alike.
- Each adapter gains a small reader of its agent's log; a new ecosystem adds one.
- The format has a version; adding a field or a type keeps version 1, changing one raises it.

## Amended (25 December 2026): one web server

The owner had the overlap of `watch --serve` and `hobsmith web` (ADR-SMT-040) removed. `--serve`, `--page` and the example page are
gone; `hobsmith web` is the one page and the one server. A viewer of one's own reads the same facts from `hobsmith watch --json`,
`hobsmith graph <kind> --json` and `hobsmith history <item> --json`. What is said of `--serve` above and below is history; the
stream, its format, the snapshot and the views in the terminal stay as decided.

## Built (20 December 2026)

Built in PI-SMT-066: the stream (§1) with every type listed, `agent` events from OpenCode's and
Claude Code's logs (one `turn` per model message, tool paths relative to the workspace), the
snapshot (§2), `sysmith watch` in text, `--json` (with `--from`, `--item`, `--once`) and
`--serve` (§3), and `sysmith log` and `sysmith history`. The server answers only requests whose
`Host` names its own address, and serves a page of the owner's at `/` with `--page`; the example
page `examples/watch.html` draws each running item's graph with its current node, a timeline of its
walk, its attempts, and the agents' activity. Not yet: `[watch] keep` (the rotation size is fixed at
50 MB), and `node_exit` for the end nodes of a walk, which `item_end` stands for.

Compression (20 December 2026, the owner's request): a stream that passes 50 MB is renamed to
`events.<n>.jsonl` and compressed at once to `events.<n>.jsonl.gz` (gzip; the real stream shrinks to
about an eighth). The `.gz` appears whole or not at all and the plain file goes after it, so a
reader finds one of the two at every moment; plain files left by an older Sysmith, or by a
failed compression, are compressed at the next rotation. `read_from`, the server, `sysmith log`,
`history` and `watch` read both forms. The follower now notices a rotation by the number of the
newest rotated file, not only by the stream getting shorter.

## Accepted

Accepted by the owner on 20 December 2026, to be built in PI-SMT-066.

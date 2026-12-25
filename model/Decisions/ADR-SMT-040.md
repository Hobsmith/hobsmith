---
type: ADR
id: ADR-SMT-040
name: "sysmith web: a page on this machine to follow the work and decide, on the same inbox as the commands"
status: accepted
amendments:
  - date: 2026-12-22
    by: claude
    reason: The page also draws all work items, which of them waits for what, and the loop around them. Asked for by the owner.
    ref: PI-SMT-091#Q1
    kind: scope-change
  - date: 2026-12-22
    by: claude
    reason: The page draws where an item is in the workflow of its kind. Asked for by the owner.
    ref: PI-SMT-090#Q1
    kind: scope-change
  - date: 2026-12-22
    by: claude
    reason: The page also shows what the agents say and do on an item, to read only. Asked for by the owner.
    ref: PI-SMT-084#Q1
    kind: scope-change
  - date: 2026-12-22
    by: claude
    reason: The page answers to one more name, given with `--name`, for a proxy on this machine that takes HTTPS for it (Tailscale), as the owner asked on the same day. It still listens on this machine only.
    ref: PI-SMT-076#Q1
    kind: scope-change
---

## Context

The owner decides with commands (ADR-SMT-034), which asks for a terminal and the ids. `sysmith watch --serve` is read only and has
no page of its own, by ADR-SMT-030. The owner asked for a page for a phone on 22 December 2026, and to keep it on this machine for now.

## Decision

- **`sysmith web`** serves a page of Sysmith's own: what needs the owner (open questions, held results with their review and
  their change), what runs, what is next with its priority, and what finished lately. It answers, accepts, sends back, sets
  priorities and pauses. `watch --serve` stays as it is, for viewers.
- **One set of rules.** The page sends the decisions of ADR-SMT-034 through the inbox, or has them applied at once when no
  drive runs. It offers no other: it starts no task, stops no drive and changes no configuration.
- **This machine only.** It refuses to listen on an address that can be reached from elsewhere. It speaks plain HTTP.
- **A token.** Everything but the empty page needs it. It is made once for a product, 256 random bits, kept in the state folder in
  a file only its owner reads, and given in the printed address after the `#`, which browsers do not send. `--new-token` replaces it.
- **Who decides** is the person the server was started for; what the page says about it is ignored.
- **Other sites** get nothing: a request must name this server, one from a page elsewhere is refused, and the token travels
  in a header that such a page cannot set.
- **Agents write much of what is shown**, so it is only ever set as text, and the page may load and run only its own files.

- **The flow of an item** is drawn from the workflow of its kind and the item's events: the way when all goes well from top to bottom, the
  step it is at, the next one, the ways back that were taken with their reason, and steps aside only when they were entered. Drawn by
  the page's own script, without a library. (Amended on 22 December 2026.)
- **The bigger picture**: all work items, those that are done as a list, and the open ones in an order in which they can be done, with a line
  from each to what waits for it. It needs no configuration. It gives no percentage and no date: nothing in the model says how
  large an item is, and later steps are not planned yet. (Amended on 22 December 2026. A view of the parts of the product, named by a
  table in project.toml, was built first and taken out again: the owner wants nothing to configure here.)
- **The loop around the items** stands above them: plan, review of the plan, the items, merge, tests of the product, and back, as the configuration
  has it, with the step it is at; and what else brings new work (the scout, gap rules, schedules) with when it is due, and where the
  open items came from. (Amended on 22 December 2026.)
- **The technical view** of an item draws its whole workflow: each step with its agent and model, each decision with all its answers and
  how often each was taken, the tries used against the limit, the checks, and the tokens of the session that runs; and it lists every
  decision in order with its reason. (Amended on 22 December 2026.)
- **What the agents say and do** on a running or finished item can be read: their messages, the tools they used and on what, the
  checks and reviews, from the event stream. The page asks for what is new every two seconds while it is open. It shows no output of
  tools and takes no message to an agent. (Amended on 22 December 2026.)
- **One more name, if asked.** With `--name` it also answers to that name, for a proxy on this machine such as `tailscale serve`, and
  takes a page's request under it only from `https://` that name. What Tailscale marks as come from the public internet
  (Funnel) is refused. (Amended on 22 December 2026.)
- **The one server.** `watch --serve` is gone, by the owner's word; what it gave to a viewer comes from `hobsmith watch --json`.
  (Amended on 25 December 2026.)

## Alternatives considered

- **Listening on the home network, or beyond.** Not without encryption, since the page decides. Through Tailscale or a tunnel
  that ends on this machine it can be reached without a change here except the name it answers to; to be decided when wanted.
- **A login with a password.** A random token is stronger, and there is one user.
- **Extending `watch --serve`.** A server that is read only is easier to give away safely.
- **A framework for the page.** It is one screen; three files in the binary do.

## Consequences

- Whoever can read the owner's files can read the token. An unconfined agent could; the commands have the same limit (ADR-SMT-034).
- A phone cannot reach it yet.

## Built

Built with a test over HTTP of the token, of other sites, of the file's mode, of each decision and of what is refused, and tried in
Chrome on a copy of the first product: a question answered, a change read, and a result accepted.

## Accepted

Accepted by the owner on 22 December 2026, after it was built.

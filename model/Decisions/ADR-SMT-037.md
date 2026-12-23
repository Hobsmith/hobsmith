---
type: ADR
id: ADR-SMT-037
name: "An agent that has written nothing is told to begin, in the same session, instead of being stopped"
status: accepted
---

## Context

Some sessions end at their time limit with no file written, and all they found out is lost. PI-SMT-039 asked for a
watchdog that stops such a session early and tries again. The logs of 57 author sessions on the first product say otherwise:

- Of 53 sessions that wrote files, 23 wrote the first one after more than 15 minutes, and some after 35. An early stop would
  have ended good work.
- Those that wrote nothing were at work. One had put all 233 items of a module's specification in order when its 40
  minutes were up.
- The same command repeated many times was seen once, and was a plain rebuild. A single runaway answer ends at the
  model's own limit.

So what is missing is not a stop but a word: write it down.

## Decision

- A profile has `write_by`, three fifths of `attempt_time` unless given, or `never`. When an author has changed no file by
  then, Sysmith stops it between two steps (or at the latest five minutes later) and goes on with the same session, with a
  message: how much time has gone, that nothing is saved, and to begin with the first file. It is the same attempt, and the
  session keeps what it learned.
- When an attempt's time is up with nothing written all the same, the next attempt goes on with that session once, told to
  write now. After that a new session starts, as before.
- Whether anything was written is read from the workspace, not from the agent's words or events.
- It needs an adapter that keeps sessions: OpenCode without bubblewrap today. For others nothing changes.
  ADR-SMT-016 starts a fresh session for each step and allows an immediate retry to go on with the last one; both cases
  are of that kind.

## Alternatives considered

- **Stop early and start again.** See above: it throws away the search that has to be done.
- **Ask agents to keep notes in a file.** It works for every agent, and depends on the agent doing it; the ones that
  need it are those that write nothing. Worth adding for adapters that keep no sessions.
- **Detect repeated commands and long answers.** The logs give no case for it.

## Consequences

- A session that goes on is long, and a long session is slower and may be compacted by the agent.
- A good session that writes late is interrupted once, at a cost of a message.

## Built

Built with a test in which one agent writes when it is told to, and another in the attempt after. That OpenCode 2.2.7 keeps
what a stopped session knew was tried with a scripted model. Not yet seen with a real model.

## Accepted

Accepted by the owner on 22 December 2026, after it was built.

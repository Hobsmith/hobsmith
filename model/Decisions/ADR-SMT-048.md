---
type: ADR
id: ADR-SMT-048
name: "Plugins bring events and do things outside, as programs that speak JSON"
status: accepted
---

## Context

The owner wants an orchestrator that takes mails and messages and does something about them, and others to be able to extend Sysmith. Sysmith
starts work by the clock and after merges, and what it does stays in the repository. Checks, gap rules and sources are commands of the
product already; what comes from outside and what goes there has no place yet.

What comes from outside is written by strangers, an action there cannot be taken back, and an agent does what it reads.

## Decision

- **A plugin is a folder** in `sysmith/plugins/` with a `plugin.toml` and programs in any language. A program gets one JSON request and prints
  one JSON answer. It is in the product's repository, so a change to it is seen like any other.
- **The project enables it with its version.** Another version stops until the project agrees to it.
- **An event starts a task** (`event` in a schedule). Sysmith asks the plugin as often as that says. Each event is taken once, by its id; events and
  the plugin's state are noted in the journal together.
- **An action is a node of a task** (`plugin:<plugin>/<action>`). Its input is written down field by field from the event and the agent's answer,
  before anything is done.
- **A person allows each action**, unless plugin and project both let it pass. The project can ask for more than the plugin, and not for less.
  A person sees the whole input. An agent cannot answer.
- **An action that was cut short is not simply done again**, unless the plugin says that doing it twice is the same as once: a person is asked.
- **An agent that reads an event needs a sandbox**; without one the owner says so in the schedule (`unconfined`).
- **A program gets the secrets it asked for** and nothing else of Sysmith's environment. No agent gets one.

## Alternatives considered

- **Libraries loaded into Sysmith.** One language, one version of the compiler, and a plugin that crashes takes Sysmith with it.
- **MCP servers.** Made for tools an agent calls by itself; here the agent must not act by itself. A plugin can speak to one.
- **Plugins from a registry.** Later, if there are ever enough of them; copying a folder does for now.

## Consequences

- A plugin runs as the user. What it says of the network is shown and not enforced. Confining plugins is open.
- An event that is asked for every two minutes is up to two minutes late. A program that waits for events itself is left for later.
- Checks and sources stay commands of the product; giving them a place in a plugin is the next step.
- The journal has a new version: an older Sysmith does not open it any more.

## Accepted

Accepted by the owner on 22 December 2026, after it was built.

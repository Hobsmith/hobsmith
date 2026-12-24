# Hobsmith: overview

Hobsmith is an orchestrator for AI agents that build a product. It is generic: it knows nothing of any
language, build tool or domain. The product describes its work, its checks, its agents and its
workflow in files, and Hobsmith carries them out, records what happened, and asks a person only when
the product's own rules say so.

Hobsmith works with **Syscribe**, a model of the product in Markdown files with YAML front matter (read
and written with the `syscribe` command). The model holds the design (requirements, decisions,
architecture) and the **plan** (work items). Hobsmith reads the plan, runs agents on work items,
checks their results and merges them.

## Concepts

| Term | Meaning |
|---|---|
| **Product** | the repository Hobsmith serves: its files (code, texts, whatever is made there), the Syscribe model and a `hobsmith/` folder of configuration |
| **Work item** | a Syscribe `PlanningItem` that carries the stereotype `Hobsmith::WorkItem` with a `kind` |
| **Goal** | a work item of kind `goal`: it is planned, not driven. Hobsmith asks an agent to propose the items that achieve it |
| **Kind** | a type of work (`code`, `text`, `model-work`, ...) with the paths it may write, and a workflow |
| **Workflow** | a graph of nodes the product writes for each kind. Hobsmith walks it and decides nothing itself |
| **Node** | one step of a workflow: an agent, a command, a group of commands, a built-in action or a person |
| **Verdict** | the word a node answers with (`pass`, `revise`, `done`, ...). An edge of the graph follows each verdict |
| **Agent** | an LLM run by a tool (Claude Code, OpenCode) on a **profile**: model, limits and containment |
| **Role** | the part an agent plays in a node (`author`, `reviewer`, `arbiter`, `planner`); a role may also be asked a question |
| **Brief** | the text an agent is given: a Markdown **template** with placeholders, plus **skills** |
| **Skill** | a Markdown file of know-how that Hobsmith puts in the briefs it applies to |
| **Check** | a command (or an agent, or a person) that judges a result |
| **Owner** | the person Hobsmith asks. Only decisions the product reserves, and verdicts no node handles, reach the owner |
| **Journal** | Hobsmith's SQLite database of what happened; plus an event stream `events.jsonl` |

## The life of a work item

1. A goal is **planned**: a planner agent proposes work items (a JSON proposal), a reviewer judges
   the plan, and the plan is approved by the workflow (or by the owner, if `plan.approve` is reserved).
   Approved items are written into the model as `todo`.
2. `hobsmith drive` picks every item that can start: its dependencies are done, the paths it may write
   do not overlap running items, the machine and profiles have room. It **claims** the item in the
   model (a commit), makes a **workspace** (a clone of the product at the base commit) and **walks the
   item's workflow graph**.
3. In a typical graph an *author* agent changes files, a *gate* of commands judges the result, a
   *review* agent of another profile reads it and gives `pass`, `revise` or `owner`, and a *land*
   action merges it into the product's branch. A `revise` goes back to the author with the findings.
4. A loop is always bounded by a `limit`. When a review keeps failing, an **arbiter** node decides.
   When an item keeps failing, a node decides whether to split, rewrite or drop it.
5. After the merge Hobsmith accepts the ADRs the result proposed, files the review's open findings as
   a follow-up item, appends the lessons the review kept to their skills, and `reconcile` marks the
   item `done`.

Everything else (a failure, a stall, a rate limit) is handled by the graph's edges, by Hobsmith's
mechanical limits (attempts, time, visits), or by waiting out an outage. The owner is asked only when
the graph leads to the node `person`.

## Where things live

```
<product>/
  model/                    the Syscribe model (path set in project.toml)
  hobsmith/
    project.toml            product name, model path, id prefix, references, drive and owner settings
    components.toml         environments, components, checks, rigour levels
    kinds.toml              task kinds, their workflows, roles that may be asked
    profiles.toml           containment, ecosystems, agent profiles
    templates/*.md          briefs
    skills/*.md             skills
    fragments/*.md          optional fragments added to briefs by variants and edges
    rules/*                 scripts that nodes and entry queries run
    checks/*                scripts that checks run
~/.config/hobsmith/local.toml            this machine only: reference paths, machine capacity, alarms
~/.local/state/hobsmith/<product>/       journal.sqlite, events.jsonl, work/ (workspaces), logs/, heartbeat.json
```

Agents run in a workspace, never in the product's own checkout. Their results travel on branches
named `hobsmith/<item id>`. The `hobsmith/**` folder is protected: an agent cannot change it, so an
agent cannot change its own rules, checks or skills.

## Rules that never change

- Hobsmith's code names no product, language or tool for a product. Everything product-specific is
  in `hobsmith/`.
- An agent reads the brief it is given and nothing else about the factory. What an agent must know is
  in the template, in the skills, or in the model.
- A result is judged by something other than its author: the commands of the gate and, by default,
  an agent of another profile.
- Hobsmith never accepts an ADR or approves a plan for the owner unless the owner has delegated it
  (`[owner] reserved`); and it never pushes to a shared remote on its own.
- No credential is in any file of `hobsmith/`. A profile names a sign-in; `local.toml` and the agent's
  own login say what it is.

# Setting up a product: a procedure for an LLM that helps a person

You are helping a person configure Hobsmith for their product. Follow these steps in order. Do not
guess what the person has or wants: ask. Make one change at a time, run `hobsmith check` after each,
and show the person what you changed. Read the `overview`, `files`, `workflows`, `content`, `skills`
and `examples` topics before editing anything.

## 0. Ground rules

- You are configuring; the person decides. Never accept an ADR, approve a plan or answer an owner's
  question for them unless they have told you to act as their delegate for that product.
- Never write a credential, token or password into any file. Profiles name a sign-in; the tool's own
  login holds the secret.
- Never overwrite a file without reading it first and telling the person. `hobsmith init` itself never
  overwrites.
- Start from the defaults and change them only for a reason you can state. A smaller graph is easier
  to trust.
- Treat the product's repository and model as the person's. Do not push to a remote and do not delete
  branches.

## 1. Find out what exists

Check: is there a Git repository? A Syscribe model (a `model/` folder with `.syscribe.toml`)?
`syscribe --version` (needs 0.67.0 or newer)? `hobsmith --version`? Is there already a `hobsmith/` folder (if so,
read every file and `hobsmith check` first; you are extending, not starting)? Which agent tools are
installed (`claude`, `opencode`, `pi`, `agy`, `muse`)? Is a local model server running (`curl -s localhost:8080/v1/models`)?

## 2. Ask the person (all at once, then wait)

1. What is the product, in two sentences, and what name and short **id prefix** (such as `TL`)?
2. Where is the model, or should one be created? (`hobsmith init` creates `model/` with its `.syscribe.toml`, the
   `Plan`, `Decisions` and `Requirements` folders and the `Hobsmith::WorkItem` stereotype, so a new product needs no
   other command. The repository must be a Git repository; make one commit before the first run.)
3. Which agents and models may do the work? (Claude Code with which models? OpenCode with which local
   or hosted models?) What may each be trusted to do alone? Which must run only on local models?
4. Which machine limits matter (GPU memory means one big model at a time; how many agents at once)?
5. What are the **checks** that decide a result is acceptable: the build, the tests, linters,
   `syscribe validate`? What are their commands? Which tools do they need installed?
6. Which paths may agents change, and which must they never change?
7. What should the workflow decide **without** them, and what must always reach them? (Merging reviewed
   results? Accepting ADRs? Approving plans? Spending money?)
8. Is there reference material outside the repository agents must read (specifications, vendor docs)?
9. How should they be told when something needs them (a desktop notification command, none)?

## 3. Write the configuration

1. `hobsmith init --name <Name> --prefix <PFX>`; read what it wrote. It sets both profiles to the first agent it finds (`--agent` names another), with an empty
   `model`: the agent then takes the model that it is set to itself. That works as it is. Go on with what the person wants otherwise.
2. `profiles.toml`: one ecosystem per tool, with `adapter` `claude-code`, `opencode`, `pi`, `antigravity`, `muse` or `copilot`; one containment
   per trust level (`local` for a local model server with `network = ["127.0.0.1:<port>"]`, `vendor` for
   a hosted service); one profile per role of agent you will need (at least an author and a **different**
   reviewer). Leave `model` empty for the tool's own, or set it to a name the tool accepts (`opencode models`, `pi --list-models`, `agy models`, `claude --help`). Set
   `attempt_time` and `silence` generously for a slow local model; a small model needs more.
   To use a tool `init` did not set up (for example Claude Code for the reviewer), add its `[ecosystem.*]`
   (`adapter = "claude-code"`, `signin = "claude-subscription"`; the sign-in name is only a label) and a
   containment for it (`[containment.vendor]` with `network = "vendor"` and `sandbox = "ecosystem"`), then
   point the profile at them. Hobsmith does not verify that a model name exists.
3. `components.toml`: the environments (tools and versions in `requires`; `hobsmith check` runs
   `<tool> --version` for each and fails if it is missing or older), the components (paths), the command
   checks (`run`). Test each `run` command by hand first, on the product as it is
   **now**: it must exit 0 on good code and non-zero on bad, and a gate must pass on the starting state.
   A test runner that exits non-zero when it finds no tests (`pytest` exits 5) fails every first item:
   make sure a test exists, or make the command tolerate none. A tool the command needs that is not a
   command of its own (a Python module such as pytest) is not verified by `hobsmith check`: run the command.
4. `kinds.toml`: keep the shipped `model-work` and `goal` kinds; add a kind for each class of work
   (`code`; for texts the `text` kind of the same topic): copy the complete `code` kind of the `files` topic, then change its `writable` and `protected`
   paths, its gate, and its template. Keep `hobsmith/**` protected.
5. `templates/*.md`: copy the shipped ones (a new kind's template is a copy of `templates/model-work.md`) and add
   the product's facts to them (language, conventions, what a result must contain). Every template must include
   `{{skills}}` if skills are used.
6. `project.toml`: `[owner] reserved`; `[drive] parallel`; `[references.*]` with a description. With `reserved = []`,
   as `init` writes it, the workflow approves plans and accepts ADRs without asking: tell the person so. Reserving
   `plan.approve` or `adr.accept` is enough to keep that decision for the person: Hobsmith then does not make it.
   To also stop **agents** from accepting ADRs through Syscribe, add `ADR = ["accepted"]` under `[agents]
   human_only_status` in the model's `.syscribe.toml`. Delegating `adr.accept` (leaving it out of `reserved`)
   needs that entry to be absent; `hobsmith check` verifies.
7. `~/.config/hobsmith/local.toml`: the paths behind the references, `[machine] parallel`, and `[notify]`. The file
   may already exist with other products' entries: read it, add only this product's tables, and tell the person.
   Leave a table out to leave it at its default (no `[notify]` means no alarm command; no `[machine]` means 1).
8. Skills: `init` writes three; `result-file` and `small-steps` apply to every kind (`kinds: ["*"]`), and
   `syscribe-model` to `goal` and `model-work`, so add a new kind to its `for.kinds` if its agents read the model.
   Write the two or three more the person already knows are needed (build and test commands, file layout, the mistake
   an agent made last time). Keep them short.

After each file: `hobsmith check`. A `FAIL` must be fixed; a `warn` should be explained to the person (for
example "the reviewer uses the author's model; a model reviews its own work more kindly").

## 4. Dry run

1. Make a small, safe work item of the new kind in the model (see "A work item" in the `operating` topic).
   Commit the model: Hobsmith works from commits.
2. `hobsmith next` to see it can start; then `hobsmith run <id>`; then read `hobsmith history <id>` and the
   branch `hobsmith/<id>`. Fix what the first run teaches (a template that did not say where to write, a
   check that is slow, a missing skill) rather than the item.
3. Show the person the result and ask whether to let `hobsmith drive` run, and whether the graph should
   merge on its own (`hobsmith:merge`) or hold for them (`hobsmith:hold`).

## 5. Mistakes to avoid

- A cycle in the graph with no `limit` (check refuses it), or an edge to a node that does not exist.
- A judge (`changes = false`) on the author's profile or model.
- A check that cannot fail (always exits 0), or one that needs a tool not in `requires`.
- `protected` paths that miss `hobsmith/**`: agents could then rewrite their own rules.
- `sandbox = "none"` without telling the person it runs the agent unconfined.
- Templates that tell the agent to give a verdict the graph has no edge for.
- Accepting `adr.accept` delegation while `.syscribe.toml` keeps ADR acceptance human-only.
- Forgetting that `parallel` has three limits: `[drive]`, `[machine]` and the profile; the smallest wins.
- Putting a secret in a file of `hobsmith/`.

## 6. Hand over

Tell the person: what you configured, which decisions you left for them (`[owner] reserved`), the
commands to run (`hobsmith check`, `hobsmith next`, `hobsmith drive`, `hobsmith status`, `hobsmith watch`),
where the logs and the journal are, and the three first things to look at when something stops
(`hobsmith status`, `hobsmith history <item>`, `hobsmith log <item>`).

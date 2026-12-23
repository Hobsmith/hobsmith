---
type: PlanningItem
id: PI-SMT-003
name: "Choose the first AI ecosystems and agent adapters, and confirm they run unattended"
status: todo
itemType: task
parent: PI-SMT-026
questions:
  - id: Q1
    text: Which coding agent comes first, and does it run unattended with a local model?
    status: answered
    answer: OpenCode first, Claude Code second. OpenCode is configured locally.
    answeredAt: 2026-12-19T10:48:01Z
  - id: Q2
    text: 'Which AI ecosystems must the first milestone support (for example GitHub Copilot, ChatGPT and Codex, Claude, local models), and with which sign-in for each: a subscription or an API key?'
    status: answered
    answer: Milestone 1 supports OpenCode and Claude Code. OpenCode uses a Qwen model served locally through llama-swap. Claude Code uses the owner's subscription sign-in, with an API key as a configured alternative.
    answeredAt: 2026-12-19T10:48:01Z
  - id: Q3
    text: For each subscription sign-in, do the vendor's terms allow unattended use by Sysmith?
    status: answered
    answer: Subscription for now, for the owner's own use only; an API key is the configured alternative. The owner checks the vendor's current terms before the first unattended run.
    answeredAt: 2026-12-19T10:35:22Z
claimedBy: claude
claimedAt: 2026-12-19T10:53:13Z
---

Choose the AI ecosystems to support first (ADR-SMT-014) and, in each, the agent that can be driven
without a person: at least one that takes an arbitrary local endpoint and one vendor ecosystem.
For each candidate, confirm by trying it: how it signs in, that it runs unattended, what it emits
and reports, how it is stopped, and which capabilities it has. Re-examine whether ACP should be
the common adapter (ADR-SMT-005). Record versions and findings.

This development machine has no GPU for local models; the local-model trial needs the target PC
or a remote endpoint.

## Findings so far

From documentation read on 19 December 2026 through summarising tools. Nothing here has been
tried; flags must be checked against each tool before use.

| Ecosystem | Agent to drive | From Rust | Hosted agent | Local models |
|---|---|---|---|---|
| Anthropic Claude | Claude Code, `claude -p` | spawn the command; no Rust library | cloud sessions; Managed Agents (beta) | no, Claude models only |
| OpenAI | Codex, `codex exec` | spawn the command; libraries are TypeScript and Python | Codex cloud, no documented public interface | only an endpoint speaking its Responses interface |
| GitHub Copilot | Copilot CLI, `copilot -p` | first-party Rust library | cloud agent with a REST interface (preview) | yes, by provider configuration |
| Open agents | OpenCode, Pi | spawn the command | none | yes |

- All four are also reachable through ACP: Copilot (public preview) and OpenCode directly, Codex
  and Claude Code through adapters.
- Each emits a stream of JSON events and can run with no permission prompts. Claude Code and
  Copilot have a spending cap; Codex has no turn or time limit and reports tokens but not cost.
- The chat products themselves cannot be driven by a program.
- Sign-in: Anthropic documents a long-lived token for a person's own scripts, and does not allow
  subscription credentials to serve other people. OpenAI recommends keys for automation and says
  one sign-in must not be shared across concurrent jobs. GitHub's terms say nothing either way;
  an organisation token bills the organisation.
- Checked on this machine on 19 December 2026: OpenCode 2.2.7 is installed, and its help lists
  `opencode run` (run with a message) and `opencode acp` (start an ACP server). Neither was run
  against a model. Which model provider it is configured with was not looked at.
- Told by the owner on 19 December 2026: OpenCode here is configured for a Qwen model served
  locally through llama-swap. So the first agent runs against a local model, with no vendor
  sign-in. Which Qwen model, and on what hardware, was not recorded.

## Decided by the owner on 19 December 2026

- OpenCode comes first, against the local Qwen model; Claude Code second.
- The first milestone supports those two ecosystems only.
- Claude Code uses the owner's subscription sign-in, for the owner's own use only, with an API key
  as a configured alternative. The owner checks the vendor's current terms before the first
  unattended run.

What remains for this item is the trial: drive each agent unattended by both routes (its
command-line mode and ACP), and find out whether OpenCode has a sandbox of its own.

For slice 1 (PI-SMT-026) only the OpenCode trial is needed. The Claude Code trial is done with the
second adapter, in PI-SMT-009.

## Trial results: OpenCode 2.2.7 on the local model (19 December 2026)

Run by claude in throwaway git repositories, with `opencode run --format json --archived --model
llamacpp/qwen4-35b`, standard input closed.

- **Runs unattended.** Both runs completed with exit status 0 and no prompt.
- **Event stream.** One JSON object per line: `step_start`, `text`, `tool_use` (tool, input,
  status, output) and `step_finish` (reason, token counts, cost). Enough for supervision and
  usage.
- **Usage.** Each step reports input, output, reasoning and cache-read tokens; cost is 0 for the
  local provider. A trivial prompt cost about 8,900 input tokens: OpenCode's own system prompt
  and tools, before any brief. That is the floor of every context budget for this agent.
- **Caching works locally.** On the second run, about 8,600 of each step's input tokens were
  read from the cache.
- **Timing.** A one-line reply took 35 s on the first run, a cold start; a one-line bug fix with
  six tool calls took 6 s.
- **Result file.** Asked to, the agent wrote `result.json` with the requested content.
- **Fix quality.** It fixed the seeded bug correctly and checked its fix.
- **Permissions are not containment.** A trial configuration denying the shell was passed through
  the `OPENCODE_CONFIG` variable. OpenCode 2.2.7 did not load it (its `debug config` lists only
  the global configuration), and the agent ran two shell commands. Its shell tool is named
  `shell`. Whether a project-level `opencode.json` is honoured was not tried.
- **No sandbox of its own** was found in the help of 2.2.7. Bubblewrap 0.9.0 is installed on this
  machine and is the candidate for the minimal wrap (PI-SMT-008).
- **Cloud models are configured too.** OpenCode here also has an NVIDIA NIM provider with cloud
  models. A profile at the local containment level must therefore name the local provider
  explicitly, and the wrap must block the network to anything but the local endpoint.

Not yet tried: the ACP route, a run inside bubblewrap, and Claude Code.

## Trial results: confining OpenCode (19 December 2026)

- **OpenCode runs its tools in a background service by default.** `opencode run` connects to
  that service unless given `--standalone`. Wrapping the command alone would leave the tools
  running outside any sandbox; a confined run must use `--standalone`, with its own home and
  configuration inside the sandbox.
- **Bubblewrap cannot create namespaces on this machine.** Ubuntu's
  `kernel.apparmor_restrict_unprivileged_userns` is 1 and no AppArmor profile allows `bwrap` to
  create user namespaces, so every `bwrap` call that needs one fails ("setting up uid map:
  Permission denied", "loopback: Failed RTM_NEWADDR"). The shell running the trial is not itself
  sandboxed. Enabling it needs root: an AppArmor profile for `/usr/bin/bwrap` granting `userns`,
  or turning the restriction off system-wide.
- **Network bridging is needed either way.** With its own network namespace, the agent reaches
  nothing; the local model endpoint is offered inside through a socket bridged to
  `127.0.0.1:8080`. A small bridge script was written for the trial; `socat` is not installed.
- **Fallback without root:** Landlock (kernel 7.0 here) can confine file access and TCP connects
  by port without privileges. It does not separate hosts, so port 8080 on any host would be
  reachable, and UDP is not covered.

## Trial results: Claude Code 2.1.353 (19 December 2026)

Run with `claude -p --output-format stream-json --verbose --no-session-persistence
--permission-mode acceptEdits --model sonnet --settings '{"sandbox":{"enabled":true,
"allowUnsandboxedCommands":false}}'`, standard input closed, on the owner's subscription.

- **Runs unattended**, exit status 0, 10 s for the seeded bug fix. It read and fixed the file.
- **Event stream**: one JSON object per line; an `init` event names the model and tools (35), each
  tool call and result is visible, and a final `result` event carries input, output, cache and
  thinking tokens and an estimated cost (about 0.07 USD here).
- **Its sandbox fails closed on this machine.** With the sandbox required and unsandboxed
  commands disallowed, every shell command was refused as "requires approval", since bubblewrap
  cannot start here (see above). Nothing ran outside a sandbox. Claude Code's sandbox on Linux
  also needs `socat`, which is not installed.
- **The result file was not written** in this run; the agent stopped after the refusals. The
  brief must say that a refused command is not a reason to stop.

Both agents' confinement therefore waits on bubblewrap being allowed to create user namespaces
on this machine, which needs root.

## Claude Code in restricted mode (19 December 2026)

Claude Code 2.1.353 has a `--restricted` mode, tried on a scratch clone of the first product:

- No tool that runs commands or code, and no web fetch. Asked to run `ls /` and fetch a page, it
  reported it had no tool for either. WebSearch stayed listed until the built-in tools were
  named explicitly with `--tools Read,Edit,Write,Glob,Grep,ToolSearch`.
- File tools confined to the working folders: a write outside the workspace was refused.
- User, project and local settings ignored; with `--strict-mcp-config`, only the MCP servers
  Sysmith names are loaded. A read-only Syscribe server (`mcp --read-only`) worked as its only
  extra tool: it read PI-EX-001 and ran validation.
- Reference folders added with `--add-dir` are readable. Writes to them are refused by
  `permissions.deny` rules passed with `--settings`, **but only with the absolute form
  `Edit(//abs/path/**)`**: with one leading slash the rule is read relative to the settings file
  and the writes went through. Tried both ways.

So a Claude Code step needs no operating-system sandbox for commands, because it has none to
run: this is the ecosystem's own containment (owner's answer to PI-SMT-001#Q1), and it does not
depend on bubblewrap. The adapter (PI-SMT-035) uses it. Model-work steps write Markdown with the
file tools and check it through the Syscribe server's validation.


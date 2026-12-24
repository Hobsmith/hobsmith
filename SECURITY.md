# Security

Please report a weakness privately, with "Report a vulnerability" on the Security tab of this repository, and not in an issue.

What to know before you run Hobsmith:

- **It starts AI agents that write files and run commands.** With `sandbox = "bwrap"`, OpenCode is confined to its workspace and to the
  hosts you name. With `sandbox = "none"` nothing confines it: it can do what you can do on this machine.
- **Your checks run what the agents wrote.** The commands of a gate, such as your tests, run as you and outside the agent's sandbox. A sandbox for them is planned and not built. If that is too much
  for a project, run Hobsmith in a virtual machine or under a user of its own.
- **Before 0.2.2** an agent in the sandbox could leave hooks and filters in the repository of its workspace, which Hobsmith's git then ran outside of it.
- **Its web page decides in your name.** It listens on this machine only and its address holds a token; do not pass that address on.
- **Plugins** are pinned by a digest, can be signed, and run confined unless you say otherwise. See `hobsmith guide plugins`.
- **No accounts or passwords** belong into a project's `hobsmith/` folder.

Only the latest version gets fixes.

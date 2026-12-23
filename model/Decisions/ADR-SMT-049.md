---
type: ADR
id: ADR-SMT-049
name: "A plugin runs only as it was agreed to, with what it said it needs, and may be signed"
status: accepted
---

## Context

A plugin (ADR-SMT-048) is a program of somebody else that Sysmith starts by itself, again and again, next to mails and passwords. The version in
its own file was all that the project agreed to, and what it said of its needs was only shown. Bubblewrap, which confines agents, needs user
namespaces, and Ubuntu forbids them to programs without a profile; so it does on the owner's machine.

## Decision

- **The project agrees to files, not to a number.** `sysmith plugin enable` shows what a plugin wants, asks a person, and writes the SHA-256 of
  all its files into project.toml. It is compared before every start. A link in a plugin is refused.
- **The kernel confines its programs**: Landlock for files, TCP ports, signals and other processes; seccomp for sockets, so that no program of
  the machine (Docker, the service manager) can be asked to do what the plugin may not. Neither needs a privilege. A plugin gets the
  system read-only, its own folder read-only, a home of its own, the folders and ports it named, and the secrets it named.
- **Where the kernel cannot, a plugin does not run**, unless the project says `unconfined`.
- **A maker signs with OpenSSH** (`ssh-keygen -Y`, for the purpose `sysmith-plugin`), over the name, the version and the digest of every file.
- **Whom to trust stands in local.toml**, not in the repository: a repository cannot vouch for itself. A machine can run signed plugins only.
- **A signature that was there cannot quietly go**: a next version needs the same publisher, or a person who says otherwise. An older version is
  not installed over a newer one without a word.
- **Agents cannot install, enable or sign.**

## Alternatives considered

- **Our own keys, or minisign.** One more key to keep and one more tool; nearly everyone who writes a plugin has an SSH key.
- **Sigstore.** Ties a signature to an account and a public log; needs the network and their services to check it.
- **Bubblewrap.** Hides more, and does not run here. Agents keep it for now.
- **A proxy that lets through named hosts only.** The one thing missing below. It needs a network namespace, which bubblewrap would bring.

## Consequences

- **The host in `needs.network` is not enforced**, only the port, and UDP is open to a plugin with any network. A plugin that gets a secret and
  the network has to be trusted with it. The manual says so.
- An agent that runs unconfined can change a plugin's files between the comparison and the start. Such agents could change anything of the
  owner's; the answer is to confine them.
- A signature says who, not that it is good.
- Linux only, 6.7 or newer; on x86_64 and aarch64.

## Accepted

Accepted by the owner on 22 December 2026, after it was built.

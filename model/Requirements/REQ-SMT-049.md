---
type: Requirement
id: REQ-SMT-049
name: "A message of any channel shall be able to become work, and its sender shall hear of it"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-001
breakdownAdr: ADR-SMT-051
verificationMethod: test
---

Hobsmith shall take messages in through plugins, without knowing the channel.

1. {#any} No channel shall be named in Hobsmith's code.
2. {#one} A message shall become at most one work item or one goal.
3. {#strangers} What a sender asks for whom the owner has not named as trusted shall start only when a person allows it.
4. {#proved} Whether a sender is who they say shall count only as far as the channel proves it.
5. {#reply} The sender shall be told what became of the message, if the project wants that.
6. {#kept} A message that was taken in shall not be lost by a fault of Hobsmith's.

## Rationale

Work begins where people write already. The last clause has its reason: a message was lost when two parts wrote the journal at once (24 December 2026).

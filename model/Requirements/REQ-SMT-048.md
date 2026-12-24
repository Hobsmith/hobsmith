---
type: Requirement
id: REQ-SMT-048
name: "Plugins shall bring events in and do things outside, within what the owner agreed to"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-004
breakdownAdr: ADR-SMT-049
verificationMethod: test
---

A project shall be able to add programs that tell Hobsmith what is new and do things outside of it.

1. {#agreed} A plugin shall run only in the version whose content the owner agreed to; after any change of it the owner shall be asked again.
2. {#confined} It shall reach only the folders, the network addresses and the secrets that it named, unless the owner lifts this.
3. {#person} An action with an effect outside shall wait for a person where the plugin or the project says so.
4. {#signed} Who signed a plugin shall be verifiable.

## Rationale

A plugin reads what strangers write and acts in the owner's name; it is the widest door into a project.

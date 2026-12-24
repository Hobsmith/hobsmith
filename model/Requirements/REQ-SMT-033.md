---
type: Requirement
id: REQ-SMT-033
name: "Hobsmith shall drive agents from different AI ecosystems within one project"
status: approved
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-006
breakdownAdr: ADR-SMT-014
verificationMethod: test
---

Hobsmith shall take the definition of each AI ecosystem from configuration, and shall run each
agent step with the ecosystem its agent profile names.

1. {#mixed} Hobsmith shall run a pipeline whose steps use different ecosystems, and shall give a step's agent the same brief whichever ecosystem runs it.
2. {#capabilities} Hobsmith shall drive an agent that can do no more than take a brief, edit files and be stopped. Where an ecosystem lacks an optional capability, Hobsmith shall either do that job itself or record that it could not, and shall refuse a profile only for a step that requires the missing capability.
3. {#usage} Hobsmith shall record usage in the unit the ecosystem reports, with cost where it is known, and shall record cost as unknown when it is not.
4. {#credentials} Hobsmith shall refer to a sign-in by name and shall write no credential to the model, the journal, a brief or a log.
5. {#no-built-in} Hobsmith's orchestration shall name no ecosystem: adding one shall need only an adapter and its definition.

## Rationale

The owner must be able to use GitHub Copilot, ChatGPT and Codex, Claude and others, with local
models, in building one product (ADR-SMT-014). Ecosystems differ in sign-in, usage accounting and
what their agents can report, so the least capable must still be drivable.

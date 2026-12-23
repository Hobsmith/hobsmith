---
type: ADR
id: ADR-SMT-050
name: "Sysmith is called Hobsmith"
status: accepted
---

## Context

The owner wants to publish this program and Syscribe as open source, in an organisation of their own on GitHub. A company had "Sysmith" as a
trademark for software consulting, and the name is taken on GitHub. "Hobsmith" was free there and in the directories of Rust, Python and
npm on 23 December 2026, and a search found nobody who uses it. A hob is a household spirit of English folklore that does the work at night.

## Decision

- **Everything has the new name**: the program and its command `hobsmith`, a product's folder `hobsmith/`, an agent's folder `.hobsmith/`, the
  actions (`hobsmith:merge`), the model's `Hobsmith::WorkItem`, the environment (`HOBSMITH_...`), branches, trailers, state and settings.
- **What was written keeps its words**: decisions, work items and commits from before say Sysmith, and so do the owner's own words in them. The code
  reads the trailers and markers of old commits and items as if they had the new name.
- **Ids stay** (`ADR-SMT`, `REQ-SMT`, `PI-SMT`): an id is never used for anything else, and changing them would break every reference.
- **No support for both names.** One product exists that was made before; it is brought over once, by hand.

## Alternatives considered

- **Provenforge.** Says what is promised; one of many "forge" names, and "proven" sounds like certified.
- **MasonBee.** The better story; a search for it finds garden bees.
- **`hob` as the command.** Shorter; a software company has marks for that name.
- **A command that brings products over.** For one product it is not worth keeping.

## Consequences

- An older build does not know a product with the new names, and the other way round.
- The ids no longer hint at the name.

## Accepted

Accepted by the owner on 23 December 2026, after it was built.

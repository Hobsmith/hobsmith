---
type: ADR
id: ADR-SMT-046
name: "What an element says of its source is compared with the source, item by item"
status: accepted
---

## Context

The first product's requirements are written from a standard and cite its items. The owner's delegate compared the 87 merged ones with it: 26 had
to be corrected, most often because a condition of an item was left out. The review had seen nothing. It reads whole files with many
citations, a long item and a diff, and judges all at once.

A study of judges that compare an answer with a reference found that going through the *reference*, point by point, was 12 to 21
percentage points better than one judgement of the whole where completeness mattered, and that taking the answer apart was not (arXiv 2603.28005,
unreviewed).

## Decision

- **An action, `sysmith:check-sources`**, stands between the gate and the review. Each element that a result adds or changes is laid beside
  the exact text of the items it cites, twelve at a time, in a fresh session that sees nothing else. The judge goes through the source.
- **The product says where the text comes from**: a command (`[source.<name>]` in components.toml) reads an element and prints what it cites.
  Sysmith knows no standard. An item that the source does not have is a gap without asking anybody.
- **A finding has to quote the source.** Sysmith looks the words up, and leaves out a finding whose words are not there.
- **The author hears once** (`gaps`), mends the element or says in its notes why the finding is wrong. What is left goes to the reviewer.
- An element whose text did not change is not compared again. The sessions use nothing of the item's budget.
- **`sysmith sources <id>...`** compares elements that are merged already.

## Alternatives considered

- **A longer instruction for the reviewer.** It has the instruction already. Asking a reviewer for more explanation made it refuse more
  right code in one study (arXiv 2603.00539, unreviewed).
- **One session for each item.** The purest, and many times the sessions; an element's paragraphs belong together.
- **Let it block.** A judge that is wrong would hold up a right result; the author and the reviewer can both say so now.

## Consequences

- A result with ten requirements takes about ten to twenty short sessions more.
- It finds what an item says and the element does not. What the element should have cited and does not, it cannot see; nor what only a
  figure shows.
- It depends on how well the text was taken from the document.

## Accepted

Accepted by the owner on 22 December 2026, after it was built.

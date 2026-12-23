---
type: Requirement
id: REQ-SMT-034
name: "Hobsmith shall keep briefs short, stable and within a context budget, and shall measure context use"
status: review
reqClass: derived
reqDomain: software
derivedFrom:
  - REQ-SMT-001
  - REQ-SMT-037
breakdownAdr: ADR-SMT-016
verificationMethod: test
---

Hobsmith shall build each brief so that it fits the context budget of the agent profile, is the
same whenever its inputs are the same, and points to content the agent can look up.

1. {#budget} Hobsmith shall not start a step whose brief exceeds the share of the profile's context budget allowed for briefs, and shall return the step to planning.
2. {#stable} The same inputs shall produce a byte-identical brief. Content that changes between attempts shall come after all content that does not.
3. {#lookup} Hobsmith shall give the agent read access to the model, in the form the profile names, and shall put into the brief the identifiers and commands needed to use it.
4. {#declared-only} Hobsmith shall supply to a step's agent only the tools and assets the step declares.
5. {#sessions} Hobsmith shall start a fresh session for each step, shall continue a session only for an immediate retry where the profile allows it, and shall not change tools, model, working directory or containment within a session.
6. {#measured} For each attempt Hobsmith shall record, where the ecosystem reports them: input, output and cached tokens, the peak share of the context window in use, the number of compactions, and the size of the brief as a share of the budget.

## Rationale

Results get worse as context fills, for every model, and a cached, stable prefix costs a fraction of
a changed one. Hobsmith controls what enters an agent's context and how work is cut up (ADR-SMT-016).

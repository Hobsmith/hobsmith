---
type: ADR
id: ADR-SMT-006
name: Roles map to model endpoints by configuration, with a capability profile per model
status: accepted
---

## Context

The factory must work with local open-weight models and with frontier cloud models. In December
2026 the strongest open-weight models did not fit a desktop PC; a 24 to 32 GB GPU ran models of
about 27 billion parameters, with a large gap to frontier models on long tasks. The first
deployment is expected to be a Linux PC with two GPUs.

## Decision

- Sysmith assumes no particular deployment. A **role** (a name the project chooses, for example coder, test author or reviewer)
  maps to a model endpoint by configuration.
- Each model has a **capability profile**: usable context and context budget, suitable
  task size, attempt limit, time limits, and agent settings. It sets no limit on spend
  (ADR-SMT-018). A local model and a frontier model are not driven
  the same way.
- An **agent profile** combines an AI ecosystem (ADR-SMT-014) and its agent adapter, a model, its settings, a prompt version and a
  containment level (ADR-SMT-007). It
  is what a pipeline step names and what an attempt records.
- **Independence is a rule; model family is a policy.** The author of an artefact never produces
  its verification: the verifying step runs in a separate context under a different agent
  profile. Whether it must also use a different model family is a configurable policy.
- The first deployment, on the two-GPU PC, is one configuration of this, not the basis of the
  design.

## Alternatives considered

- **Originally proposed: a Linux PC with two GPUs, one local model on each; the coder and the
  reviewer use different model families; servers and cloud later.** Amended: it fixed the design
  to one machine and made "different family" an invariant.
  - One model per GPU rules out a larger model split across both GPUs with roles run in turn.
  - Evidence favours a separate context and a strong reviewer over family difference as such.
    Cognition (April 2026) credits clean context. One study (arXiv 2607.21656) found a weaker
    cross-family reviewer made results worse. Models share errors even across providers
    (arXiv 2506.07962).
- **Frontier models only.** Rejected: the owner requires local models to be supported equally.

## Consequences

- Cost is accounted per completed task, not per token, so local and cloud runs can be compared.
- A profile for a weak model will need smaller tasks, which puts pressure on planning.
- The GPUs available and whether work may go to a cloud model are open questions on PI-SMT-008.

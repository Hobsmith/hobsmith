---
type: PartDef
name: HobsmithSystem
domain: software
features:
  - name: orchestrator
    type: Part
    typedBy: Architecture::Orchestrator
  - name: workPlanner
    type: Part
    typedBy: Architecture::WorkPlanner
  - name: decider
    type: Part
    typedBy: Architecture::Decider
  - name: briefBuilder
    type: Part
    typedBy: Architecture::BriefBuilder
  - name: assetProvider
    type: Part
    typedBy: Architecture::AssetProvider
  - name: externalTools
    type: Part
    typedBy: Architecture::ExternalTools
  - name: usageLedger
    type: Part
    typedBy: Architecture::UsageLedger
  - name: productRepository
    type: Part
    typedBy: Architecture::ProductRepository
  - name: scriptRunner
    type: Part
    typedBy: Architecture::ScriptRunner
  - name: modelClient
    type: Part
    typedBy: Architecture::ModelClient
  - name: taskKindRegistry
    type: Part
    typedBy: Architecture::TaskKindRegistry
  - name: journal
    type: Part
    typedBy: Architecture::Journal
  - name: workspaceProvider
    type: Part
    typedBy: Architecture::WorkspaceProvider
  - name: agentAdapter
    type: Part
    typedBy: Architecture::AgentAdapter
  - name: sandbox
    type: Part
    typedBy: Architecture::Sandbox
  - name: modelGateway
    type: Part
    typedBy: Architecture::ModelGateway
  - name: diffInspector
    type: Part
    typedBy: Architecture::DiffInspector
  - name: checkRunner
    type: Part
    typedBy: Architecture::CheckRunner
---

Hobsmith as a whole: one program, `hobsmith`, made of the parts below, working from a product's
top-level repository (its Syscribe model, factory configuration, agent assets and component
manifest), the component repositories it names, a container runtime and one or more model endpoints.

```mermaid
flowchart LR
  P[Person] -->|hobsmith run| O[Orchestrator]
  O -->|what is missing?| WP[WorkPlanner] --> MC
  O -->|what now?| DE[Decider]
  DE --> MC[ModelClient] --> S[(Syscribe model)]
  DE --> J
  UL[UsageLedger] --> J
  O --> B[BriefBuilder] --> A
  O --> AP[AssetProvider] --> A
  O --> R[TaskKindRegistry]
  O --> J[(Journal)]
  O --> W[WorkspaceProvider]
  O --> A[AgentAdapter]
  A --> SB[Sandbox: agent]
  SB -->|per containment level| G[ModelGateway] --> M[Model endpoints]
  SB -.->|if the level allows| M
  O --> D[DiffInspector]
  O --> C[CheckRunner] --> SC[Sandbox: checks]
  W -->|commit of record| C
```

The loop first plans: the WorkPlanner assesses the model against its goals and writes missing
work items. Then, for one work item:

1. Ask the Decider what is due for the item; if it may start, claim it.
2. Read its briefing and look up its task kind and pipeline.
3. Run the checks on the base commit.
4. For each attempt: create a workspace, run the agent, inspect the diff, create the commit of
   record, run the checks on it, record the attempt.
5. On a pass, record evidence and leave a review branch. Otherwise retry within the attempt
   policy, then escalate to a person.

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
  - name: ownerInbox
    type: Part
    typedBy: Architecture::OwnerInbox
  - name: ownerPage
    type: Part
    typedBy: Architecture::OwnerPage
  - name: walkStore
    type: Part
    typedBy: Architecture::WalkStore
  - name: taskRunner
    type: Part
    typedBy: Architecture::TaskRunner
  - name: pluginHost
    type: Part
    typedBy: Architecture::PluginHost
  - name: messageDesk
    type: Part
    typedBy: Architecture::MessageDesk
  - name: resultGuard
    type: Part
    typedBy: Architecture::ResultGuard
  - name: mergeKeeper
    type: Part
    typedBy: Architecture::MergeKeeper
  - name: trialBench
    type: Part
    typedBy: Architecture::TrialBench
  - name: setup
    type: Part
    typedBy: Architecture::Setup
---

Hobsmith as a whole: one program, `hobsmith`, made of the parts below, working from a product's
top-level repository (its Syscribe model, factory configuration, agent assets and component
manifest), the component repositories it names, a container runtime and one or more model endpoints.

```mermaid
flowchart LR
  P[Person] -->|commands| OI[OwnerInbox] --> O[Orchestrator]
  P <-->|sees and decides| PG[OwnerPage] --> OI
  X[Channels and services] <--> PH[PluginHost] <--> MD[MessageDesk] --> T[TaskRunner] --> O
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
  O --> WS[(WalkStore)]
  A -->|result| RG[ResultGuard] --> C
  C --> MK[MergeKeeper] -->|checked together| PR[(ProductRepository)]
  TB[TrialBench] -.->|plants faults| C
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

Between two steps of an item, Hobsmith saves where it is (WalkStore), takes up what the owner has changed (OwnerInbox), and lets something
more pressing go first. A result is judged only when it has everything the item asks for (ResultGuard): first by the checks, then by a
reviewer, and is merged together with what was merged meanwhile (MergeKeeper). Beside the items, tasks run by the clock, after a merge or
when something happens outside (TaskRunner, PluginHost, MessageDesk). Setup and TrialBench belong to no run: the one is the way in, the
other says how far the judges can be trusted.

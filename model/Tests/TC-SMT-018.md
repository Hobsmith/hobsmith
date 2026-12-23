---
type: TestCase
id: TC-SMT-018
name: "Verify independence of author and verifier"
status: review
testLevel: L1
verifies:
  - REQ-SMT-018
---

## Test Procedure

Uses in-memory pipeline definitions and a fake agent adapter.

```gherkin
Feature: Independence

  Scenario: A pipeline where the verifier shares the author's profile is refused
    Given a pipeline whose verifying step names the same agent profile as its authoring step
    When Hobsmith loads the pipeline
    Then it is refused and the error names both steps

  Scenario: A verifying step runs in a separate session
    Given a pipeline with an authoring step and a verifying step under different profiles
    When the pipeline runs
    Then the verifying step did not continue the authoring session
    And the journal records the profile of the author and of the verifier

  Scenario: The model family policy is applied
    Given a policy that requires different model families
    And a pipeline whose author and verifier profiles share a family
    When Hobsmith loads the pipeline
    Then it is refused
```

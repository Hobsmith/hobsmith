---
type: TestCase
id: TC-SMT-040
name: "Verify initialisation and use of the top-level repository"
status: review
testLevel: L1
verifies:
  - REQ-SMT-040
---

## Test Procedure

Uses temporary git repositories and the real `syscribe`.

```gherkin
Feature: Top-level repository

  Scenario: Initialising an empty repository gives a working product
    Given an empty git repository
    When I run hobsmith init
    Then the model validates with no errors
    And the configuration loads
    And the asset layout, the manifest and the instruction file exist

  Scenario: Initialising never overwrites
    Given a repository that already has a model and an instruction file with content
    When I run hobsmith init
    Then both are unchanged
    And the missing parts of the layout are added
    And the report lists what was left unchanged

  Scenario: Initialising twice changes nothing
    Given an initialised repository
    When I run hobsmith init again
    Then no file is added or changed

  Scenario: Commands find the top-level repository
    Given an initialised repository
    When I run a hobsmith command from a subdirectory
    Then it uses that repository
    When I run it from a directory outside any top-level repository
    Then it reports that there is none

  Scenario: Components are taken from the manifest
    Given a top-level repository and a second repository
    When I add the second repository to the manifest at a commit
    And a workspace is created for a work item
    Then the workspace holds the second repository at exactly that commit

  Scenario: One commit identifies the whole product
    Given a product with one component repository
    When the pinned commit of the component is changed and committed
    Then checking out the earlier top-level commit and creating a workspace gives the earlier component commit

  Scenario: Local state stays out of the repository
    Given a completed run of a work item
    When the top-level repository's tracked and untracked files are listed
    Then no journal, log, workspace or credential is among them

  Scenario: A newer layout is refused and an older one can be migrated
    Given a repository whose layout version is newer than Hobsmith supports
    When I run a hobsmith command
    Then it refuses and names both versions
    Given a repository whose layout version is older
    When I run the migration
    Then the layout is at the current version and the model still validates

  Scenario: The check command reports problems
    Given a repository whose configuration names a task kind with no definition and an external tool that is not installed
    When I run the check command
    Then both problems are reported with what to do about each
```

---
type: TestCase
id: TC-SMT-041
name: "Verify that Hobsmith can be driven by a program and runs a project's scripts at declared points"
status: review
testLevel: L1
verifies:
  - REQ-SMT-041
---

## Test Procedure

Uses a temporary top-level repository, stub agents, and small scripts written for the test in two
different languages.

```gherkin
Feature: Scriptable Hobsmith

  Scenario: Commands run unattended and report as JSON
    Given standard input is closed
    When I run each reporting command with JSON output
    Then each completes without waiting
    And each output parses and carries a shape version

  Scenario: Exit statuses tell the outcomes apart
    When I run hobsmith run on an item that passes, one that fails, one that waits on a person, and with a broken configuration
    Then the four exit statuses differ and match the documented values

  Scenario: An entry condition supplied as a script is honoured
    Given a task kind whose entry condition is a script that answers no
    When Hobsmith decides what to do next
    Then the item is not started
    And the explanation names the script and its answer
    When the model changes so that the script answers yes
    Then the item is started

  Scenario: A gap rule supplied as a script writes work through Hobsmith
    Given a gap rule script that returns one proposed work item
    When planning runs
    Then Hobsmith checked the proposal and wrote the work item itself
    And the script made no change to the model

  Scenario: A script in another language works the same way
    Given the same entry condition written in a second language
    When Hobsmith decides what to do next
    Then the decision is the same

  Scenario: A recorded answer is reused until the input changes
    Given a deciding script that has answered for a model revision
    When Hobsmith decides again with nothing changed
    Then the script is not run again
    When the model revision changes
    Then the script is run again

  Scenario: A deciding script is confined
    Given a deciding script that tries to reach the network, read a credential, read the journal and write a model file
    When it is run
    Then each of those fails

  Scenario: A failing script is an error, not a yes
    Given entry condition scripts that exit with an error, run past the time limit, and return malformed output
    When Hobsmith decides what to do next
    Then in each case the item is not started
    And the error is reported against the item

  Scenario: A script cannot pass a gate
    Given an action script whose output claims that a check passed
    And a check that fails on the commit of record
    When the attempt is judged
    Then the attempt is failed

  Scenario: A changed script does not govern the work that changed it
    Given a work item whose result changes an entry condition script
    When that work item is judged and later items are considered
    Then the earlier version of the script was the one used
    And the new version is not used until its approval is recorded

  Scenario: An action script runs at its event
    Given an action script attached to the event of an item waiting on a person
    When an item comes to wait on a person
    Then the script was run once with the item and the reason as its input
```

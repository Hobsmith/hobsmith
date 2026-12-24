---
type: TestCase
id: TC-SMT-049
name: "Verify REQ-SMT-049"
status: review
testLevel: L4
verifies:
  - REQ-SMT-049
sourceFile: repo:tests/drive.rs
testFunctions:
  - function: "messages_of_every_channel_become_work_and_their_senders_hear_of_it"
    scenario: "Messages of every channel become work and their senders hear of it"
  - function: "the_telegram_channel_hears_and_answers"
    scenario: "The channel of Telegram hears and answers"
---

The tests are written in Rust and use no model and no network: a script takes the place of the agent, so that each run is the same.

```gherkin
Feature: A message of any channel shall be able to become work, and its sender shall hear of it

  Scenario: Messages of every channel become work and their senders hear of it
    Given a product with a scripted agent in the place of a model
    When the steps of `messages_of_every_channel_become_work_and_their_senders_hear_of_it` are carried out
    Then every assertion of that test holds

  Scenario: The channel of Telegram hears and answers
    Given a product with a scripted agent in the place of a model
    When the steps of `the_telegram_channel_hears_and_answers` are carried out
    Then every assertion of that test holds
```

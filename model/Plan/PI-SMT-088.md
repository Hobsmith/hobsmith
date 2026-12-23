---
type: PlanningItem
id: PI-SMT-088
name: "Run the test plans: record what the tests say, and act on what is missing"
status: done
itemType: task
parent: PI-SMT-036
acceptance:
  - id: A1
    text: "After a merge the verdict of each test case that a test names stands in Syscribe, and its test plans show it"
  - id: A2
    text: "A test case without a result and a failing one become work without a person"
  - id: A3
    text: "The owner sees the state of the plans, unapproved requirements and new warnings"
evidence:
  - commit: 1f01f5675f7b461c00943095c7a24d93b2c28510   # f471ec7 before the history was made public
  - path: repo:tests/drive.rs
    criterion: [A1, A2]
  - path: repo:src/results.rs
    criterion: A3
questions:
  - id: Q1
    text: "Shall Sysmith record the results of the tests in Syscribe, make work of what is missing, and show plans, unapproved requirements and warnings?"
    status: answered
    answerBy: human
    answer: "yes build it, including the test plan steps"
    answeredAt: 2026-12-22T12:20:00Z
---

Built as ADR-SMT-045.

---
type: PlanningItem
id: PI-SMT-099
name: "Antigravity and Muse Code as agents"
status: todo
itemType: task
parent: PI-SMT-036
acceptance:
  - id: A1
    text: "An item goes through its whole workflow with the real Antigravity, with a scripted model"
  - id: A2
    text: "The same with a model of Google's"
  - id: A3
    text: "The same for Muse Code, or the reason why not"
questions:
  - id: Q1
    text: "Which other agents shall there be, and may Antigravity be tried without signing in?"
    status: answered
    answerBy: human
    answer: "Let's also support muse and the Google cli s. / I can't sign in now, see if you can implement without signing in"
    answeredAt: 2026-12-23T10:05:00Z
---

Asked for by the owner on 23 December 2026. Google's Gemini CLI no longer serves private accounts and is followed by Antigravity, so there is an adapter for that one only. A1 was tried with version 1.6.3 and a scripted server in Google's place. A2 waits for the owner to sign in. Muse Code has no
plan that costs nothing; "Try muse" (the owner, the same day): version 1.5.4 went through the whole workflow with a scripted server in Meta's place, without an account. A3 with a model of Meta's waits for an account. Its `--base-url` speaks the Responses API, so a local model server that has it could
do as well.

---
name: result-file
description: "How to finish an attempt: the result file and what goes in it"
for:
  kinds: ["*"]
---

## Use when

Always, as the last step.

## Steps

- Write the result file named in your brief, as one JSON object, and nothing else in it.
- `status` is `finished` or `blocked`. A blocked result has a `reason` that says what is missing.
- `summary` says what changed, in a few sentences, for someone who has not seen the work.
- Put a question for another role or for the owner in `questions`; do not guess.
- Do not claim a check passed unless you ran it.

## Check before finishing

- The file parses as JSON.
- Everything you changed is inside the paths you may change.

## Lessons

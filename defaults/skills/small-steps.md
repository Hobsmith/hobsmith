---
name: small-steps
description: Write large files in parts and end every file with a newline
for:
  kinds: ["*"]
---

## Use when

You write or rewrite a file longer than about 100 lines.

## Steps

- Write the file in parts: create it with the first part, then append the next. A very large
  single write can break off and leave nothing.
- End every file with a final newline; some compilers and tools refuse a file without one.
- After each part, read the file's end to check it is whole.

## Check before finishing

- Every file you wrote ends with a newline.
- No file holds half a sentence or an unclosed block.

## Lessons

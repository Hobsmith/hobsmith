# Contributing

Thank you for looking at Hobsmith. A small, clear issue helps most.

- **Found a fault?** Open an issue with what you did, what you expected and what happened. `hobsmith check` and
  `hobsmith history <item>` usually show the cause. Take private paths and names out of logs before you post them.
- **Want to change something bigger?** Open an issue first. Decisions are recorded in `model/Decisions`, and a change that goes
  against one needs a new decision.
- **Sending code:** `cargo test` and `cargo clippy --all-targets -- -D warnings` must pass. The tests need `git` and `syscribe`
  on the PATH and use no model or network. Write a test for what you change.
- **Written with an AI?** Fine; Hobsmith is too. You answer for what you send.

Contributions are under the Apache License 2.0, like the rest.

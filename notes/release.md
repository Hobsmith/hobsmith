The first release of Hobsmith, a software factory of AI agents that runs on your own machine.

You write down what you want in a [Syscribe](https://github.com/sjames/syscribe) model. Agents do the work item by item; your own checks and a
separate review judge every result; what passes is merged, what does not goes back, and every step is recorded.

**Install** (Linux, x86-64; nothing has to be built):

```sh
curl -LO https://github.com/Hobsmith/hobsmith/releases/latest/download/hobsmith-x86_64-unknown-linux-musl.tar.gz
tar xzf hobsmith-x86_64-unknown-linux-musl.tar.gz
install -D hobsmith-x86_64-unknown-linux-musl/hobsmith ~/.local/bin/hobsmith
```

You also need git, an agent such as OpenCode or Claude Code, and Syscribe:

```sh
cargo install --locked --git https://github.com/sjames/syscribe --rev df3df8ee syscribe
```

**Begin** with the [README](https://github.com/Hobsmith/hobsmith#begin) or `hobsmith guide setup`.

**Before you let it run:** agents write files and run commands on your machine. [SECURITY.md](https://github.com/Hobsmith/hobsmith/blob/main/SECURITY.md)
says what confines them.

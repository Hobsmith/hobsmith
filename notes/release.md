**A result that should wait for you now waits.** When a workflow ends in `hobsmith:hold`, a person decides on the result. In every release so far, the drive merged such a result on its next pass if its review had passed. Please update if one of your workflows ends that way. The workflow that `hobsmith init` writes for ordinary work merges by itself, and is not affected; its kind `known-mistake` is, and so are kinds without a `[kind.<name>.workflow]` of their own.

- Only a merge that the workflow asked for is tried again when it did not go through.
- What git ignores, such as a build folder, is no longer written down as evidence of an item. It broke the model in every other copy of the project.
- The result of a test counts for a test case that names the test in its `testFunctions`. Before, only the id in the test's name or label did.
- Work for test cases without a test asks for the id in the test's name or a label, where the results can find it.
- `hobsmith trial` can plant faults in texts too, and `--step` and `--in` choose the step and the files.
- **Removed:** `hobsmith watch --serve` and `--page`. `hobsmith web` is the one page in the browser.

**When you come from 0.5.1 or earlier:** use `hobsmith web` in place of `hobsmith watch --serve`. A passed result that an earlier version could not merge is not tried again: look at it, then `hobsmith accept <item>`.

**Install** (Linux, x86-64; nothing has to be built):

```sh
mkdir -p ~/.local/bin && cd ~/.local/bin
curl -fL https://github.com/sjames/syscribe/releases/latest/download/syscribe-x86_64-unknown-linux-musl -o syscribe
curl -fL https://github.com/Hobsmith/hobsmith/releases/latest/download/hobsmith-x86_64-unknown-linux-musl.tar.gz | tar xz --strip-components=1 hobsmith-x86_64-unknown-linux-musl/hobsmith
chmod +x syscribe && cd -
syscribe --version && hobsmith --version   # "not found"? Put ~/.local/bin on your PATH, or log in anew
```

You also need git and an agent, such as OpenCode or Claude Code, that is set up with a model.

**Begin** with the [README](https://github.com/Hobsmith/hobsmith#begin) or `hobsmith guide setup`.

**Before you let it run:** agents write files and run commands on your machine. [SECURITY.md](https://github.com/Hobsmith/hobsmith/blob/main/SECURITY.md)
says what confines them.

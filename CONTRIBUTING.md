# Contributing

Thank you for helping. People and agents follow the same rules, and [AGENTS.md](AGENTS.md) is their one home. Read it first; it is short.

1. **Set up** as the [README](README.md) says.
2. **Talk first** if the change alters what Factkeep does. Open an issue that says what goes wrong today and for whom.
3. **Work** in the order AGENTS.md gives. A fix that changes no promise needs only a failing test first.
4. **Run** `cargo xtask verify` and paste what it printed in the pull request.

Short on local disk or working on another machine? [Remote development](docs/remote-dev.md) runs code work on a remote Linux machine and syncs through git.

CI runs the same command on Linux and macOS, the tests on Windows, and a check of every dependency's licence and known flaws against [deny.toml](deny.toml). On Windows, use WSL for the full check: the folder `openspec` is a symbolic link.

Report a security problem as [SECURITY.md](SECURITY.md) says, not in an issue.

Unless you say otherwise, what you contribute is licensed as MIT or Apache-2.0, at the user's choice, with no other terms.

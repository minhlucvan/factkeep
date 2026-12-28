# Tasks

The owner accepted the plan and the change to the Vision on 26 December 2026. Each step ends with something that works.

## 1. Ask a script

- [x] 1.1 Contract: `plugin.toml`, the request, the answer, and what a task keeps of a question. `cargo test -p factkeep-contract`
- [x] 1.2 A failing test for each scenario of this part, with the red run in `verification.md`. `cargo test -p factkeep-team -p factkeep`
- [x] 1.3 Core and team: a whole bundle, its approved version, a question as tasks. `cargo test -p factkeep-core -p factkeep-team`
- [x] 1.4 The runner: allow, claim, start, limits, the clean environment, the answer. `cargo test -p factkeep`
- [x] 1.5 `query` on the command line, over HTTP and over MCP, inside the limit of 10,000 characters. `cargo test -p factkeep -p factkeep-server -p factkeep-mcp`

## 2. An agent gathers and reports

- [x] 2.1 Tools with `first`, and agent tools with their instructions. `cargo test -p factkeep-team`
- [x] 2.2 The runner starts an agent program for a waiting task, with its limits. A test uses a stand-in for the agent. `cargo test -p factkeep`
- [ ] 2.3 One real run with a real agent on the example bundle, with its cost in `verification.md`

## 3. Events

- [x] 3.1 The rules for when a trigger asks and when it stops, as pure rules. `cargo test -p factkeep-core`
- [x] 3.2 The three triggers, `--event`, and going on after a stop. `cargo test -p factkeep-team -p factkeep`

## 4. People

- [x] 4.1 The page "Plugins". `cargo test -p factkeep --test server`
- [x] 4.2 `factkeep plugin test FOLDER`, which tries a tool with invented requests, as the plugin standard says. `cargo test -p factkeep`
- [x] 4.3 A kit with the example bundle, guides, the glossary, the rest of `docs/limits.md`, the change in `D-plugin-standard`. `cargo xtask verify`
- [x] 4.4 Breaks on purpose: take out each limit and see a test fail. The runs go into `verification.md`
- [ ] 4.5 The trial: agents with a bundle against agents that write their own script, on the same questions and money. Its rules are written first, and the owner sees them before a paid run. The rules are in [evals/plugins](../../../evals/plugins/RULES.md), and nothing has run

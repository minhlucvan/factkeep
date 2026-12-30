# Tasks

The owner said go on 30 December 2026: "Add all three".

## 1. The three calls

First merge what the release joined before: the decision plugin of `claude/ask-decision-models`.

- [ ] 1.1 A failing test for each scenario. `cargo test -p factkeep --bin factkeep proxy` and `cargo test -p factkeep --test server boxed`
- [x] 1.2 Read what the server does today when a move crosses a mandate, before any code. It lets an agent do it and tells only the agent, so the server refuses that now. `cargo test -p factkeep --test server places`
- [ ] 1.3 The names in the contract, and the address of a file in the proxy. `cargo test -p factkeep-core --lib bundles` and the two of 1.1

## 2. For real

- [ ] 2.1 The admin of the owner behind the real wall, with a stand-in for the model: it builds a space with an agent and a mandate, and moves a page
- [ ] 2.2 The same once with `deepseek-flash`. The owner names the limit of the cost
- [ ] 2.3 Everything. `cargo xtask verify`

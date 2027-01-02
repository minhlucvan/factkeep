# Tasks

The owner said on 30 December 2026: "do complete ui for admin, add agent form kind of market place plgin and agent, install dsh and end to end task handling", and "join 0.4".

- [ ] 1.1 The list has plugins, and one can be taken. `cargo test -p factkeep --test server offered::`
- [ ] 1.2 The page Marketplace: cards, one page for each, and adding. `pnpm --dir web test`
- [ ] 1.3 A folder of one's own. `pnpm --dir web test`
- [ ] 1.4 The last answer, asking again, and when it starts. `pnpm --dir web test`
- [ ] 1.5 The ways there: Invite, the settings, DeepAgent and the first steps. A walk
- [x] 2.1 The setup with the real download, and a round, a message and a task with the real `dsh` and a stand-in for the model
- [ ] 2.2 The same once with the real model. **Stop:** the owner names the limit of the cost, and types the key
- [ ] 3.1 The guide, the change log and `docs/limits.md`. `cargo test -p factkeep --test documents`
- [ ] 3.2 Everything. `cargo xtask verify`

## 4. Stage 2 — one click (C4 + C6), presets and admin

Stage 2 of [one-agent-page-one-click-setup](../archive/2027-01-02-one-agent-page-one-click-setup/proposal.md).

- [x] 4.1 A preset comes built-in: researcher, writer and builder name `plugins/dsh`, wait for a yes, and their setup read says Built-in and working by itself. Admin is not added again: taking its template again is refused `exists` and writes nothing. Files: `crates/server/src/offered.rs`, `crates/cli/tests/server/one_click.rs`. `cargo test -p factkeep --test server one_click::`
- [x] 4.2 Scenarios "A preset is one add away" in `specs/marketplace/spec.md`, and `pnpm exec openspec validate add-from-a-marketplace --strict`
- [ ] 4.3 The gate: `cargo xtask verify` in a slot

The order follows the numbers. 1.1 and 1.2 each stand alone and can land first.

## 1. What is weaker than it looks

- [x] 1.1 The door, open requests and the news ask whether an agent is out, all through one function of the team. The attacks: an agent that is out reads a page, a file, a search, a history and the journal, over HTTP, MCP and the command line, with a second login, and in a request that was open before. Files: `crates/team/src/members.rs`, `crates/server/src/{caller,news,refused}.rs`, new `crates/cli/tests/server/out.rs`. `cargo test -p factkeep --test server out::`
- [x] 1.2 The hook asks if it cannot know, and the start stops if `agent.toml` cannot be read. Files: `crates/cli/src/{hook,start,settings}.rs`, `src/team/office.rs`, `tests/server/hooks.rs`. `cargo test -p factkeep --test server hooks::`

## 2. The rules

- [ ] 2.1 `skills` and `owner` in the shapes, and their limits. Files: `crates/contract/src/member.rs`. `cargo test -p factkeep-contract`
- [ ] 2.2 The skills of an agent with the approved version or the reason, who uses a page, and who stops a tool. Files: new `crates/team/src/outfit.rs`, `crates/team/tests/outfit.rs`, lines in `members.rs`, `shapes/spaces.rs`. `cargo test -p factkeep-team --test outfit`
- [ ] 2.3 The change by the person who looks after the agent, with and without the yes, and giving the agent to another person. Files: `outfit.rs`, `members.rs`, `journal.rs`, `tests/outfit.rs`. The same command
- [ ] 2.4 The refusal at `Team::query`, with a tool that runs first, a bundle that moved, and a "no" that comes at the same moment. Files: `crates/team/src/querying.rs`, `error.rs`, `tests/outfit.rs`. The same command

## 3. The ways in

- [ ] 3.1 The two actions, the reads with `used_by` on a page, the header, and one answer to who looks after an agent. With it the new words for "Tools are not promised" in `bring-a-team-into-a-space`, and a word to team-kits, who changes the sentence on the page. Files: new `crates/server/src/api/actions/agents.rs`, lines in `api/table.rs`, `api/reads/people.rs`, `caller.rs`, `keys.rs`, `login.rs`, `members.rs`, `app.rs`, `docs/openapi.json`. `cargo test -p factkeep --test server outfit::`
- [ ] 3.2 The start names skills and tools. Files: `crates/cli/src/start.rs`, `src/orders/{agent,once}.md`. The same command
- [ ] 3.3 A new "no" reaches an open window. Files: `crates/cli/src/{start,settings}.rs`, `tests/server/hooks.rs`. `cargo test -p factkeep --test server hooks::`

- [ ] 3.4 Skills, tools and giving the agent to someone, on its page. Files: new `web/app/agents/outfit.tsx`, lines in `web/app/agents/agent.tsx`. The tests of the app, and a walk

## 4. The end

- [ ] 4.1 Breaks on purpose, each noticed by a test: the check at the door, in open requests and in the news, each taken out alone; a skill at its newest version; "Used by" from a folder that waits; a change by someone who does not look after the agent; a yes over something else that waits; an agent that gives itself away; a login of before that goes on; an old login that comes back to life; a "no" by its last name only; a tool that runs first; a hook that is silent with damaged settings
- [ ] 4.2 Guides and words: `docs/for-agents.md`, `docs/commands.md`, `docs/limits.md`, `crates/cli/src/plugin/README.md`, and "Skill" and "Out" in `knowledge/Glossary.md`
- [ ] 4.3 `cargo xtask verify`, in a slot

## 5. Stage 2 — one click (C4 + C6), the read of the one page

Stage 2 of [one-agent-page-one-click-setup](../archive/2027-01-02-one-agent-page-one-click-setup/proposal.md). This part is the server read that the one page of every agent uses.

- [x] 5.1 `AgentSetup` gains `builtin`, `desktop` and `start`; the existing fields stay. Admin reads as Built-in while its `agent.toml` is the seed's; a window agent reads as not Built-in; `desktop` is a desktop app of this space seen within ten seconds; `start` is queued, preparing, failed with the plain sentence, or none. Files: `crates/server/src/{offered.rs,desktop.rs,api/table.rs}`. `cargo test -p factkeep --test server one_click::`; `cargo test -p factkeep-server desktop::`
- [x] 5.2 Scenarios "A read says how an agent begins" in `specs/agent-page/spec.md`, and `pnpm exec openspec validate give-an-agent-its-page --strict`
- [ ] 5.3 The gate: `cargo xtask openapi`, `cargo xtask check`, `cargo xtask verify` in a slot

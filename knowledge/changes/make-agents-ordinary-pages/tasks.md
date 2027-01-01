# Tasks

The owner said yes on 30 December 2026: "yes, its good", to the drawing without the cloud runner. The front page and the handbook as pages came later that day: "ok, I approve this". "Member of" is not in 0.4. Each part can join alone.

- [ ] 1.1 The look beside the page of an agent. `cargo test -p factkeep --test server looks::`
- [ ] 1.2 Icon, colour, cover and mark on its page and in Members. `pnpm --dir web test`
- [ ] 2.1 "New agent" as an empty page. `pnpm --dir web test`, and a walk
- [ ] 3.1 Its space in the side list and on its page. `pnpm --dir web test`, and a walk
- [ ] 4.1 One front page for each agent, with tabs. `pnpm --dir web test`, and the walks `agents` and `harness`
- [ ] 4.2 The handbook, each skill and what it learned as pages below it. `pnpm --dir web test`
- [ ] 4.3 Write in them with the editor of each page. `cargo test -p factkeep --test server inside::`, and a walk
- [ ] 4.4 Inbox and Outbox for an agent in a window, and its commands `agent hear` and `agent answer`. `cargo test -p factkeep-team --test messaging`, `cargo test -p factkeep --test server`, `pnpm --dir web test`, and a walk
- [ ] 5.1 The guide and the change log
- [ ] 5.2 Everything. `cargo xtask verify`

## Stage 2 — one agent page, one-click setup (C4, C6)

Owner comments C4 and C6, built on the same capability: every agent — admin, preset, custom, window — has one page and one click.

- [x] 6.1 One page template for admin and every agent: face, name, one state line, With (Built-in / Claude Code / Claude Cowork / Codex / Another), Model, one state-driven primary action, the same tabs, the handbook on the page, the click is the yes; a changed handbook asks again; a reader sees no button. Files: `web/app/agents/{one-click.ts,one-click.test.ts,front.tsx,face.tsx,face.test.tsx,next.ts,next.test.ts,yes.tsx,own-pages.tsx,its-settings.tsx,agent.tsx}`. `pnpm --dir web test app/agents`
- [x] 6.2 One-click states: DeepSeek key dialog only when missing, Starting…, Works by itself, Needs a DeepSeek key, cannot-run-here offers Claude; Claude prompt dialog with Copy prompt. Files: `web/app/agents/{key-dialog.tsx,key-dialog.test.tsx,prompt-dialog.tsx,prompt-dialog.test.tsx,one-click.ts,setup.test.tsx}`, `web/client/shapes.ts` (+ samples in `shapes.test.ts`), `web/app/questions.ts` (existing reads only). `pnpm --dir web test app/agents client/shapes.test.ts`
- [x] 6.3 Small add-agent form: Name, what it takes care of, With; presets researcher/writer/builder as one-click adds; admin not offered again; no Profile; first-steps point at admin's page for its Start; the three-step setup page and `?setup` leave the normal flow. Files: `web/app/agents/{new-agent.tsx,new-agent.test.tsx,new.ts}`, `web/app/space/{first-steps.tsx,first-steps.test.tsx}`, `web/app/market/{index.tsx,market.test.tsx}`; `web/app/agents/{set-up.tsx,setup.ts,set-up.css}` removed. `pnpm --dir web test app/agents app/space app/market`
- [ ] 6.4 Walks, server tests, films and docs that set admin up from the old three steps: `crates/cli/tests/server/walk/{frame.rs,agents.rs,harness.rs,market.rs}`, `starting.rs`, `set_up.rs`, `offered.rs`, `shapes.rs` (samples now carry `builtin`, `desktop`, `start`), the `hire`/`access` films and README/CHANGELOG. Owned by WS-A / lead; not run here. `cargo xtask verify`

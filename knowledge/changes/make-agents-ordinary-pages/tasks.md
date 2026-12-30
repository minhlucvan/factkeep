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

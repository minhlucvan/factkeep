# Tasks

The owner asked for this in release 0.3 on 29 December 2026. A task that says **Stop** still stops.

- [x] 1.1 Who trusted what, as a pure rule. Failing test first. File: new `crates/core/src/trust.rs`. Test: `cargo test -p factkeep-core trust` — 9 passed on 31 December 2026 (`--lib -- trust`)
- [x] 1.2 The policy of each version, and the address of the frame. Files: `crates/review/src/api.rs`, `crates/server/src/frame.rs` and `crates/server/src/routes.rs`. Test: `cargo test -p factkeep --test server trusted::` — 9 passed on 31 December 2026
- [x] 1.3 The line, the question, and stopping it. Test: `pnpm --dir web test trusted` — the web tests and the Vite build ran in `cargo xtask app` on 31 December 2026, and the end-to-end Chrome test `browser_stop_in_the_app_ends_an_endless_page` passed on 31 December 2026
- [ ] 1.4 **Stop.** Somebody who did not write it brings twenty pages that try to get out: the login, the app, other addresses, new windows, an endless loop, a false login. In Chrome, Firefox and Safari. A run in Chrome alone is not enough
  - 31 December 2026: Chrome ran the hostile pages (9 passed, 1 failed); two holes found in the joined tree were fixed (the injected base was blocked by `base-uri 'none'`, and an ended reader key's open bridge still served), and the in-app Stop test now passes. **Open:** the one failed page is a trusted frame that can still navigate itself to an unnamed address; the browser has no `navigate-to`. Firefox and Safari were not run. See `verification.md`.
  - 31 December 2026: **the owner accepted the navigation finding as a documented limit for 0.4** (the question and the guides now say that `may_reach` limits calls and loads, not the frame's own address, and that browsers do not stop it). The box stays open because Firefox and Safari were not run.
- [x] 1.5 `read` and `on` for views. Needs `make-views` — the web client calls both; the attack wire test and Chrome section 5 passed on 31 December 2026
- [ ] 1.6 `do`, with the question outside the frame. Needs `build-apps-in-a-space` — not in 0.4; the `factkeep` object in the frame has only `read` and `on`
- [x] 1.7 The guide for agents, with one good example that brings its library along — `docs/trusted-html.md` on 31 December 2026, with a self-contained HTML view whose library is local; validated with `factkeep artifact put`
- [x] 1.8 Everything. Test: `cargo xtask verify` — the owner accepted the navigation finding as a documented limit, with the question and guides corrected, on 31 December 2026; `cargo xtask verify` passes (5,422 passed, 0 failed, 1,259 ignored; specs 83/0). See `verification.md`

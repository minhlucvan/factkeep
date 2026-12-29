# Tasks

The owner asked for this in release 0.3 on 29 December 2026. A task that says **Stop** still stops.

- [ ] 1.1 Who trusted what, as a pure rule. Failing test first. File: new `crates/core/src/trust.rs`. Test: `cargo test -p factkeep-core trust`
- [ ] 1.2 The policy of each version, and the address of the frame. Files: `crates/review/src/api.rs`, `crates/server/src/routes.rs`. Test: `cargo test -p factkeep --test server trusted::`
- [ ] 1.3 The line, the question, and stopping it. Test: `pnpm --dir web test trusted`
- [ ] 1.4 **Stop.** Somebody who did not write it brings twenty pages that try to get out: the login, the app, other addresses, new windows, an endless loop, a false login. In Chrome, Firefox and Safari. A run in Chrome alone is not enough
- [ ] 1.5 `read` and `on` for views. Needs `make-views`
- [ ] 1.6 `do`, with the question outside the frame. Needs `build-apps-in-a-space`
- [ ] 1.7 The guide for agents, with one good example that brings its library along
- [ ] 1.8 Everything. Test: `cargo xtask verify`

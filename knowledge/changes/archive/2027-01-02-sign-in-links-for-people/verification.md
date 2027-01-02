# Verification

On 2 January 2027, in the `factkeep-0.5` worktree on the Apple silicon Mac of this session. The tree already held C1 and C5 work; C5 was still being edited in parallel while these runs were made. No commits were made.

## Red

The new web tests were written against the old key behaviour moved behind testable functions, before the screens changed: `pnpm --dir web exec vitest run app/settings/invite.test.tsx app/frame/account.test.ts app/logins/link.test.tsx`.

```text
 ❯ app/frame/account.test.ts (2 tests | 2 failed) 5ms
   × the space menu offers a manager Invite a person and New space, and no key 4ms
   × someone who may only read gets Settings and no Invite a person, New space or key 1ms
 ❯ app/settings/invite.test.tsx (1 test | 1 failed) 5ms
   × an invited person gets a sign-in link with Copy link, and never the key 4ms
 ❯ app/logins/link.test.tsx (2 tests | 1 failed) 8ms
   × a person's key from Logins and keys is a sign-in link, not the raw key 3ms
   ✓ an agent's key from Logins and keys is still shown once as a key 4ms

AssertionError: expected [ 'My space', …(4) ] to deeply equal [ 'My space', …(3) ]
+   "Add one with a key",
AssertionError: expected 'The key of Ana' to be 'The sign-in link for Ana'
AssertionError: expected 'Make a key for them' to be 'Make a sign-in link'
Test Files  3 failed (3)
      Tests  4 failed | 1 passed (5)
```

The agent-key test passed before and after because it guards existing machine-key behaviour, which must not change. The four failing tests are the new promises. The first run of the invite test also caught a wrong `readonly` casing expectation in the test, fixed to match React's `readOnly` output.

The fallback guard added to `crates/cli/tests/server/app.rs` (`team-app: Someone is not signed in`) passed at once because C1's fieldless fallback page is already in the tree; it is a guard for this change, not a red test.

## Green

**New web tests.** `pnpm --dir web exec vitest run app/settings/invite.test.tsx app/frame/account.test.ts app/logins/link.test.tsx`:

```text
 ✓ app/frame/account.test.ts (2 tests) 2ms
 ✓ app/settings/invite.test.tsx (1 test) 5ms
 ✓ app/logins/link.test.tsx (2 tests) 6ms

 Test Files  3 passed (3)
      Tests  5 passed (5)
```

**All web tests.** `pnpm --dir web test` right after the implementation: `Test Files  225 passed (225)`, `Tests  1359 passed (1359)`. A later run while C5 was being edited in parallel failed only in C5 files (`app/agents/new-agent.test.tsx`, `app/access/profiles.test.tsx`, `app/access/vault.test.tsx`, `app/access/lines.test.ts`); the three new test files passed then too.

**Web type-check.** `pnpm --dir web types` reports errors only in C5's files under `app/access/` and `app/agents/` and in `client/shapes.test.ts` (105 errors at the time of the run); none is in `web/app/settings/invite.tsx`, `web/app/frame/account.tsx`, `web/app/logins/`, or `web/design/sign-in-link.*`.

**Server guard.** `cargo test -p factkeep --test server app::`:

```text
running 28 tests
test app::a_stranger_sees_nothing ... ok
...
test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 1177 filtered out; finished in 9.93s
```

The whole server test binary compiled, including the changed ignored walks. `rustfmt --edition 2024 --check` passes on `crates/cli/tests/server/app.rs`, `walk/frame.rs` and `walk/agents.rs`; `node --check crates/cli/tests/server/walk/walk.js` passes.

**OpenSpec.** `pnpm exec openspec validate sign-in-links-for-people --strict`: `Change 'sign-in-links-for-people' is valid`.

**Repository checks.** `cargo xtask check` now reports `ok index` (after `cargo xtask index`, which added only the new change line to `knowledge/00 Index.md`). Its remaining findings are C5-only: the `web` check on `web/app/agents/front.tsx` and missing `agent-profiles`/`model-router` scenarios/tests for C5's profile removal. No finding names any of this change's scenarios (`team-app: Inviting a person shows a sign-in link`, `team-app: A person's key from Logins and keys is a sign-in link`, `team-app: A key for an agent stays a key`, `team-app: The space menu has no key for a person`), so the markers match the delta specs.

**What the web tests prove:** the invite wording says sign-in link, sent privately, signs them in at the origin and never shown again; the link is `origin + '/sign-in#' + secret` in a readonly field with **Copy link** and **Done**, and the secret is not in the visible text; the space menu has Invite a person and New space for a manager and no key entry or `/sign-in` address, and only Settings for a read-only person; Logins and keys shows a sign-in link for `people/ana`, and still shows the key for `agents/writer` with **Copy the key**.

## Not run

- **The full gate (`cargo xtask verify`)**: not run. C5 is in progress in the same tree, so its format/lint/tests, web check, web type-check and C1/C5-dependent checks could fail for reasons outside this change. The lead runs the gate when C5 lands.
- **The ignored browser walks**: `walk::agents::someone_new_comes_in`, `walk::frame::the_keyboard_never_gets_lost` and the space-menu steps of `walk.js` were updated and compiled, but need a browser and a rebuilt app; not run here.
- **The server sign-in tests in `people.rs` and `logins.rs`**: not edited or rerun here; they belong to C1 and already assert the fieldless fallback page and the agent-key refusal. The modified server scenarios keep those test markers.
- **Docs and release notes**: not edited (the lead owns them). Lines to update are below.

## Doc lines for the lead

- `docs/people.md:11` — “The key is shown once. Give it to that person in a private way... They sign in with it.” should say a sign-in link is shown once, sent privately, and opening it signs them in; the button is **Make a sign-in link**.
- `docs/people.md:84` — “Copy it now...” is now only an agent's key; a person's window says “Nobody can see it again, also not here.” and **Copy link**.
- `docs/settings.md:10` — “Then you need your key again.” → a sign-in link from whoever looks after the space.
- `docs/settings.md:36` — “...or to add one with a key.” The space menu no longer has that item; it has Invite a person and New space, and a person enters by a sign-in link.
- `docs/settings.md:50` — Logins and keys: a key for a person (`people/…`) shows a sign-in link with **Copy link**; an agent or computer key stays a key.
- `docs/settings.md:72` — “Sign in with your key.” → open a sign-in link from whoever looks after the space.
- `docs/server.md:15`, `:36`, `:57`, `:234` — the self-hosted first-day/sign-in wording still says to sign in with your key; the browser entry is now the first link or a sign-in link from the owner (C1/C7).
- `docs/server.md:61` — “A person gets a key in the same way.” → a person gets a sign-in link; opening it signs them in.
- `docs/server.md:250` — “It lists your spaces, and "Add one with a key" adds one.” → the menu lists your spaces, Settings, Invite a person and New space; there is no key entry.
- `docs/start.md:93` — “sign in with your key.” → open the sign-in link the owner sent (if not already covered by C1's docs pass).
- `docs/agent-team.md:33` — “sign in with your key. This shows it...” is a technical self-hosted step; decide whether C8 changes it too.
- `docs/plans/onboarding-ux.md:178`, `docs/plans/onboarding-ux.html:291` and the mockup's “Before” notes describe the old menu; left untouched as plan/walk history.

## Final gate (lead)

On 2 January 2027 the lead ran the full gate on the integrated tree (`cargo xtask verify` with `CARGO_INCREMENTAL=0` and no debug info in the test profile):

```text
== format
== lint
== checks
== app types
== app types of the views
== app tests
== app
== tests
== desktop format
== desktop lint
== desktop tests
== specs
Totals: 98 passed, 0 failed (98 items)
not run: the walks of the packed desktop app, see desktop/tests/packed.rs
verify passed
```

The server test binary: 1019 passed, 0 failed, 221 ignored. Web: 230 files, 1390 tests passed. Desktop unit tests: 35 passed, 21 ignored. The two prerequisite changes `add-a-three-minute-tour` and `create-a-space-with-an-assistant` were archived after this gate (their post-archive checks found only plan links to the moved folders, which were fixed); this change's delta is re-validated against the new main specs before its own archive.

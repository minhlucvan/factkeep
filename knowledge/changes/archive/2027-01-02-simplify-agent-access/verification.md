# Verification — simplify agent access

All runs were made from the worktree `factkeep-0.5` on `release/0.5` on 2 January 2027. Nothing is committed.

## Red

The new tests were copied into a detached worktree at the base of this worktree (`383fdf45`, the C1 commit, where
profiles still exist) and run there, so the failures show the tests against the old code, not a compile error.

- `cargo test -p factkeep --test server -- access::` — **FAILED: 1 passed; 12 failed**. The first failure is
  `POST /v1/do/agent.access.set`: `{"code":"unknown_name","kind":"action","message":"there is no action
  `agent.access.set` ..."}` (404 against 200); the old `/v1/profiles` and `profile.*` answers also differ.
- `cargo test -p factkeep --test server -- launch::` — **FAILED: 1 passed; 5 failed** (`seed_access` fails on
  `agent.access.set`, so every window launch and preview test stops there).
- `cargo test -p factkeep --test server -- router::` — **FAILED: 0 passed; 14 failed** (the helper sets access at
  `/v1/do/agent.access.set`, and old `profile.add` is gone from the test).
- `cargo test -p factkeep --test server -- set_up::` — **FAILED: 7 passed; 1 failed**
  (`three_answers_with_a_model_route_ask_no_key` panics in `seed_access`).
- `cargo test -p factkeep --test server -- shapes::` — **FAILED: 0 passed; 1 failed**
  (`GET /v1/agent/access?agent=agents/analyst` is 404 on the old server; the sample shape in
  `web/client/shapes.test.ts` differs).
- `cargo test -p factkeep --test server -- boxed::an_agent_in_a_box` — **FAILED: 2 passed; 1 failed**
  (`an_agent_in_a_box_runs_with_its_access` panics at `/v1/do/agent.access.set`).
- `pnpm --dir web test -- app/access/launch.test.tsx app/access/models.test.tsx app/agents/its-settings.test.tsx`
  (new tests, old sources) — **FAILED: 8 files failed (22 tests failed) of 222 files; 214 passed; 1332 tests passed,
  22 failed of 1354** (plus the old `app/access/profiles.test.tsx` still present in that worktree).

## Green

In the working tree after the implementation:

- `cargo test -p factkeep --test server -- access::` — **ok: 13 passed; 0 failed** (includes the old-settings
  migration and "no named profile remains").
- `cargo test -p factkeep --test server -- launch::` — **ok: 6 passed; 0 failed**.
- `cargo test -p factkeep --test server -- router::` — **ok: 14 passed; 0 failed**.
- `cargo test -p factkeep --test server -- set_up::` — **ok: 8 passed; 0 failed**.
- `cargo test -p factkeep --test server -- shapes::` — **ok: 1 passed; 0 failed**.
- `cargo test -p factkeep --test server -- boxed::an_agent_in_a_box` — **ok: 3 passed; 0 failed**.
- `cargo test -p factkeep --bin factkeep` — **ok: 95 passed; 0 failed** (launch, runner rules, tokens/access unit
  tests in the CLI).
- `cargo test -p factkeep-server` — **ok: 189 passed; 0 failed; 1 ignored** (the router, access tokens, presets and
  router-door unit tests).
- `cargo xtask openapi` — ran; `docs/openapi.json` no longer lists `/v1/profiles` or the profile actions and lists
  `/v1/agent/access`, `/v1/do/agent.access.set` and `/v1/do/model.default.set`.
- `pnpm --dir web types` — **passes** (`tsc --noEmit`, no output).
- `pnpm --dir web test` — **Test Files 224 passed (224); Tests 1351 passed (1351)**.
- `pnpm exec openspec validate simplify-agent-access --strict` — **Change 'simplify-agent-access' is valid**.
- `cargo xtask check` — every check passes (`desktop`, `update key`, `boundaries`, `purity`, `routes`,
  `page links`, `web`, `web words`, `web keys`, `web hands`, `packages`, `scenarios`, `notes`, `evidence`,
  `links`, `index`, `constitution`) except **`private`**, which names
  `knowledge/changes/sign-in-links-for-people/verification.md:3` — a file of the C1 change that this work does not
  own; reported to the lead. The `index` was refreshed with `cargo xtask index`.

## Not run

- **`cargo xtask verify`** (the full suite, the app build and the first-load budget): the lead runs it at
  integration, as asked.
- `cargo xtask app` / the first-load byte budget: not run here.
- The whole server test binary beyond the targeted modules above (`access`, `launch`, `router`, `set_up`,
  `shapes`, the boxed access test) and the browser walks: left to the lead's integration run.
- The real npm/Node/launchctl setup and any call to a real model: the tests use stand-ins, as before.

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

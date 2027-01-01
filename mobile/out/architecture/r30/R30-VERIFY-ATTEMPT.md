# Round 30 — `cargo xtask verify` attempt: environment-blocked, with exact diagnosis (1 Jan 2027)

**Status: the repository's `cargo xtask verify` was attempted for real on the current tree (R28 build / R29 docs; no source changes) and did NOT pass inside this session — but every step that does not depend on blocked host facilities passed, and every failing test is a root-project macOS agent-runner/sandbox test requiring `/bin/ps`, `/usr/bin/sandbox-exec` or `openpty`, all refused by the session sandbox (`Operation not permitted`). No mobile test failed. This refines the long-standing “`cargo xtask verify` NOT COMPLETED” caveat to: “attempted; environment-blocked; run on a normal macOS host before release”. Goal active 25/28; owner sign-off pending; 1.0 NOT claimed.**

## Why / what changed to make the attempt possible

Earlier attempts (round 16) failed at the start of `cargo test` with a rustc-LLVM IO failure and disk exhaustion. This round freed **~5.4 GB** by removing the mobile debug targets (`mobile/core/target/debug`, `mobile/live/target/debug`, `mobile/uniffi/target/debug`; the release staticlib `mobile/uniffi/target/release/libfactkeep_mobile_uniffi.a` and `mobile/core/target/mvp/factkeep-mvp` were kept; the debug targets rebuild in ~2 min). Disk went from 13 GB to **18 GB free** before the attempt.

## What `cargo xtask verify` runs, and the result of each step (evidence in `mobile/out/architecture/r30/`)

| Verify step | Result | Evidence |
| --- | --- | --- |
| `cargo fmt --all --check` | **PASS** (exit 0) | `fmt.log` |
| `cargo clippy --quiet --workspace --all-targets --locked -- -D warnings` | **PASS** (verify continued to `== checks`) | `verify.log` |
| repository checks (`run_checks`: 14 checks incl. links, private paths, web structure…) | **PASS 14/14** | `verify.log` |
| `cargo xtask app --check` (web built files match sources) | **PASS** (packed-file lines, exit 0) | `verify.log` |
| `cargo test --quiet --workspace --locked` | **FAILED** — `-p factkeep --bin factkeep`: **62 passed, 3 failed** in `runner::wall::tests` (`ps` failed: Operation not permitted; “its own folder must be open”) → verify stops, EXIT 1 | `verify.log` |
| `openspec validate --all --strict --no-interactive` (run directly; verify runs it after tests) | **PASS — 64 passed, 0 failed** | `openspec.log` |
| `cargo test --workspace --locked -- --skip runner::wall` | `-p factkeep --test review`: **2 passed, 5 failed** — the tests start `factkeep review` under `script(1)` and `script` reports `openpty: Operation not permitted` → stops | `wstests.log` |
| `cargo test --workspace --locked` with those 8 sandbox tests skipped | `-p factkeep --test server`: **703 passed, 42 failed, 189 ignored**; other targets pass (57, 46, 15, 52, 2, 1 passed; 0 failed). All 42 failures are `boxed` / `boxed_talk` / `boxed_work` / `agent_tools` / `bundles` / `left_over` — agent-runner/sandbox tests | `wstests2.log`, `failed-test-names.txt` |

**Direct diagnosis of the environment:** in this session's sandbox, `/bin/ps` → `Operation not permitted`; `/usr/bin/sandbox-exec` → `sandbox_apply: Operation not permitted`; `script` → `openpty: Operation not permitted`. The failing tests are precisely the ones that use those facilities (`runner::wall` runs programs behind `sandbox-exec` and inspects them with `ps`; `review` needs a pseudo-terminal; `boxed*`/`agent_tools`/`bundles`/`left_over` run agents in a wall/terminal). **None is a mobile test.** An attempt to run `cargo xtask verify` with wider execution permission (`danger-full-access`) did not get approval within the session and was cut at the tool cap (no log; nothing ran), so the un-sandboxed run could not be done here.

**Conclusion:** `cargo xtask verify` **did not pass inside this session**, for host-sandbox reasons only. Every step that does not need the blocked facilities passed: fmt, clippy `-D warnings`, the 14 repository checks, the web built-app compare, and openspec validate (64/64). The 50 failing tests (3 + 5 + 42) are root-project macOS agent-runner tests; a normal macOS host (or GitHub's macOS runner) should run them. **Run `cargo xtask verify` on a normal host before release.**

## State after the attempt

- No source changes; R28 artifacts unchanged (AAB 10,414,905 B `a6332df9…`, R8 `bd103aec…`, universal `52584c1b…`, debug `1d6858f0…`, mapping `2a03fd22…`).
- Mobile debug targets were removed to make room (kept: `mobile/uniffi/target/release` staticlib, `mobile/core/target/mvp` binary, `mobile/android/.../jniLibs`); they rebuild with `cargo test`/`scripts/build-rust.sh` (~2 min) — the R29 sweep results (Rust 52/113/18) stand for the same tree.
- `target/` grew with the workspace test artifacts (disk ~5 GB free after the run); `tmp` logs were copied sanitized into `mobile/out/architecture/r30/`.
- Records updated to say **“attempted R30; environment-blocked; run on a normal host”** instead of “NOT COMPLETED”: owner hand-off (C bar H, E, F8, H, I, J), roadmap, plan, mobile README, decision follow-ups, spec README, release notes.

## Next

R31–R33 (goal rounds 26–28): keep the goal active; final consistency checks; `cargo xtask verify` on a normal host (owner/environment), CI on GitHub, and the owner-blocked device/store/sign-off items remain. 1.0 NOT complete.

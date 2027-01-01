# R33 — `cargo xtask verify` PASSED on a normal (unsandboxed) host — 1 Jan 2027

**Result: `verify passed`.** Run by the owner on the host at 06:52 (Asia/Saigon), 1 Jan 2027, from the repo root:
`CARGO_HOME=${CARGO_HOME:-$HOME/.cargo} cargo xtask verify`.

## Steps reported by the passing run

- `== format` — passed.
- `== lint` — passed.
- `== checks` — 14/14 checks `ok` (boundaries, purity, routes, page links, web, web words, packages, scenarios, notes, evidence, links, index, constitution, private).
- `== app types` / `== app types of the views` — passed.
- `== app tests` — **153 test files / 903 tests passed**.
- `== app` — app packed sizes printed; the app compare passed.
- `== tests` — `cargo test --workspace --locked` all targets passed (the 934-test server target: **745 passed, 0 failed, 189 ignored**; all other targets passed; `pages_stay` 4/4).
- `== specs` — `openspec validate --all --strict` — **64 passed, 0 failed**.
- **`verify passed`**.

The owner's pasted tail of the run (the `== specs` section and the final line) is quoted in [VERIFY-TAIL.txt](VERIFY-TAIL.txt).

## Earlier attempts the same day — two environment/one real failure, all resolved

1. **Disk full (first run, 06:12):** everything up to `== tests` passed; `cargo test --workspace` then died with `rustc-LLVM ERROR: IO failure on output stream: No space left on device` (130 MiB free; `target/debug/incremental` was 22 GB). The lead deleted `target/debug/incremental` (rebuildable; dependency artifacts kept) and pre-compiled with `cargo test --workspace --locked --no-run` → EXIT 0.
2. **`pages_stay` failure (second run, 06:21):** the run got through format, lint, 14 checks, 153 files / 903 web tests, app compare, and every workspace test target — then `factkeep-review --test pages_stay` failed: `the_pages_of_this_repository_stay_as_they_are` reported `docs/research/mobile/full-app-roadmap.md: a part is unknown: | Result | Evidence | ...`. Cause: a round-6 table row (line 229) had raw `|` inside two code spans (`/v1/do/thread.begin|reply|resolve|open_again`, `thread KEY comment|reply|resolve|reopen`), splitting cells so the parser saw the `| Result | Evidence |` table as an unknown `AsIs` part (the test requires unknown parts to start with `<` or `[`). **Fixed in R33** by escaping the pipes (`\|`) inside those code spans — docs-only; confirmed locally with `cargo test -p factkeep-review --test pages_stay` → **4 passed, 0 failed** (it walks every `.md` under `docs/` and `knowledge/`, so no other page had this issue), and `cargo xtask check` → **14/14 ok**.
3. **Third run (06:52):** `verify passed`.

## What this closes

The long-standing caveat “`cargo xtask verify` attempted R30 — not passed in this sandbox” is now **resolved**: the repository verify passed on a normal host. The R30 in-sandbox diagnosis (only 50 macOS agent-runner tests fail there because the session sandbox blocks `/bin/ps`, `/usr/bin/sandbox-exec` and `openpty`) remains accurate for the sandbox and is kept in [../r30/VERIFY-NOTES.md](../r30/VERIFY-NOTES.md).

**Not established by verify:** store-readiness, real device/store evidence, owner sign-off. The goal is **blocked at round 28/28** on the owner-only completion gate; 1.0 is NOT claimed.

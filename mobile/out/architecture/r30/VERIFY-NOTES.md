R30 — cargo xtask verify attempt on the current tree (R28 build / R29 docs), 1 Jan 2027

> **R33 update (1 Jan 2027): `cargo xtask verify` PASSED on a normal (unsandboxed) host** — format, lint, 14 checks, 903 web tests, app compare, all workspace tests and openspec 64/64 → `verify passed`; see [../r33/HOST-VERIFY-PASS.md](../r33/HOST-VERIFY-PASS.md). The in-sandbox diagnosis below remains accurate for the session sandbox.


Context: running inside the session sandbox (workspace-write), which blocks /bin/ps, /usr/bin/sandbox-exec and openpty
(script: openpty: Operation not permitted; /bin/ps: Operation not permitted). Attempt to run with wider execution permission
(danger-full-access) did not get approval within the session and was cut at the tool cap.

== what ran ==
1. cargo fmt --all --check -> exit 0 (fmt.log)
2. cargo xtask verify (first attempt) -> format ok, lint (clippy --workspace --all-targets -D warnings) ok, 14 checks ok, cargo xtask app --check ok, then tests: -p factkeep --bin factkeep 62 passed / 3 failed in runner::wall::tests (ps failed: Operation not permitted; its own folder must be open) -> verify stops EXIT 1 (verify.log)
3. node_modules/.bin/openspec validate --all --strict --no-interactive -> 64 passed, 0 failed (EXIT 0) (openspec.log)
4. cargo test --quiet --workspace --locked -- --skip runner::wall -> -p factkeep --test review: 2 passed / 5 failed (the tests start factkeep review under script(1): openpty: Operation not permitted) -> stops (wstests.log)
5. cargo test --quiet --workspace --locked with those 8 env tests skipped -> -p factkeep --test server: 703 passed / 42 failed / 189 ignored; all 42 are boxed/boxed_talk/boxed_work/agent_tools/bundles/left_over (agent-runner tests needing sandbox-exec/openpty/ps); other targets pass (57, 46, 15, 52, 2 ...). failed-test-names.txt lists the failing names (wstests2.log).

== conclusion ==
cargo xtask verify did NOT pass inside this session, but every step that does not depend on the blocked host facilities passed:
fmt, clippy -D warnings, the 14 repository checks, the web built-app compare, and openspec validate (64/64).
The only failing tests are 50 macOS agent-runner/sandbox tests that require /bin/ps, /usr/bin/sandbox-exec and openpty,
which the session sandbox refuses (Operation not permitted). None of them touches the mobile code.
A normal macOS host (no nested sandbox) should run them; please run cargo xtask verify there before release.

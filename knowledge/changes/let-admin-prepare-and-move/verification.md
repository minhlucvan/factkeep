# Verification

## Red

30 December 2026, with the tests of this change and `bundle.rs`, `proxy.rs` and `places.rs` as they were at `59b9fa52`:

```text
cargo test -p factkeep --bin factkeep --test server -- a_file_goes_on_only an_admin_prepares an_admin_with_a_task another_agent_prepares an_agent_moves_nothing
test result: FAILED. 0 passed; 1 failed (the proxy)
test result: FAILED. 0 passed; 4 failed (the server)
`calls` names `file.keep`: a harness can ask only for me, page, waiting, tasks, agents, mandates, …
```

- Three of the five fail because the bundle is refused. So they show that the names are needed, and not that each of them
  fails without its own rule.
- The test in `places.rs` fails because the old server lets the move of an agent under another mandate through. That is the
  gap.
- The code was written before this run.

Two first runs with the code were red, and the tests were wrong: an admin with a task was held in the place of that task, which
is right and has its own scenario now, and one test compared how far the log was read.

## Green

```text
cargo test -p factkeep-core --lib bundles                       7 passed
cargo test -p factkeep --bin factkeep proxy                    39 passed
cargo test -p factkeep --test server -- places:: boxed         61 passed
```

## Not run

- `cargo xtask verify`: it comes when the branches are joined.
- 2.1 and 2.2: the admin of the owner with these three calls. Its bundle can name them only when a runner knows them.
- No test closes a page, because no page can be closed today.

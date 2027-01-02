---
name: factkeep-change
description: Use for any change to what Factkeep does, from idea to archived spec. Covers the proposal, the scenarios, the red and green test runs, and the evidence.
---

# Change what Factkeep does

Replace `<name>` with a short verb phrase, such as `add-vault-store`.

| Step | Command | Writes |
| --- | --- | --- |
| 1. Look for an existing promise | `pnpm exec openspec list --specs` | nothing |
| 2. Open the change | `pnpm exec openspec new change <name>` | `knowledge/changes/<name>/` |
| 3. Plan | `pnpm exec openspec instructions <artifact> --change <name>` | `proposal.md`, `specs/`, `design.md`, `tasks.md` |
| 4. Check the plan | `pnpm exec openspec validate <name> --strict` | nothing |
| **Stop.** | The owner reads the plan and says go. | |
| 5. Write the contract and the tests, then see them fail | `cargo test -p <crate>` | `verification.md`, `## Red` |
| 6. Implement | `cargo test -p <crate>` | `verification.md`, `## Green` |
| 7. Run everything | `cargo xtask verify` | `verification.md`, `## Not run` |
| 8. Make the promise permanent. This refuses if step 7 fails. `--fast` skips the two extra full gates and runs `cargo xtask check` instead — use it only after `cargo xtask verify` already passed on this tree | `cargo xtask archive <name> [--fast]` | `knowledge/specs/`, `knowledge/00 Index.md` |

## Rules

- Mark each test with its scenario: `/// Scenario: <capability>: <name>`. The `scenarios` check compares them.
- A test that passes in step 5 proves nothing yet. Find out why before going on.
- To retire a promise, list it under `## REMOVED Requirements` with a `**Reason**:`, and delete its test in the same change. Without the reason the check still asks for the test.
- A new store adds no tests of its own for shared behaviour. It calls `store_tests!`.
- If a choice in `design.md` will outlive the change, write a decision note from `knowledge/templates/decision.md`.
- If someone corrected you on the way, write a lesson or change the step that let it happen.

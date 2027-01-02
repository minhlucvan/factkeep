# Verification

## Tried by hand, 30 December 2026

With the program of 0.3.0 and the pages of this branch in front of it, in a throwaway home and space, with a stand-in for the start at login, a made-up key and a **stand-in for the model that always writes the same text**.

| What | What happened |
| --- | --- |
| `factkeep runner setup agents/admin` with the real download of `dsh` from npm | 743 MB, 98 seconds, "All walls hold" |
| First round, started by the yes in the app | `dsh` answered behind the wall. The page stood in Today |
| "Look again now" on the page of admin | It said "It looks now", and the new answer came without a reload |
| A message | Answered |
| A task for admin that needs a yes | Taken and handed in within seconds, read in Today, approved, and in its place at `notes/rye-loaf`. The task is done |

**This says nothing about how good the work is.** The words of each answer came from the stand-in.

## Not run

- A round or a task with the real model. It costs money, so the owner names the limit first.
- The start at login by the real `launchd` of a Mac.

## Stage 2 — one click (C4 + C6), presets and admin

Through [one-agent-page-one-click-setup](../archive/2027-01-02-one-agent-page-one-click-setup/proposal.md).

### Red and Green

`one_click::presets_come_builtin_and_admin_is_not_added_again` first failed on the missing `builtin` field; it passes now: taking `admin` again answers 409 `exists` and the history of admin still has one version, while researcher, writer and builder each read `runs:true, builtin:true, approved:null` with a handbook and nothing beside it. 13 of 13 in `one_click::` pass. `pnpm exec openspec validate add-from-a-marketplace --strict` is valid.

### Not run

- `cargo xtask verify` as a whole (the lead runs it at the end), and the browser walks of the add form (WS-C).

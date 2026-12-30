# Verification

The first two parts were looked at before the plan, on 30 December 2026 on one Mac, without a paid run and without a download.

## Which program gives a window a name

| Program | What its commands get | How it was looked at |
| --- | --- | --- |
| Claude Code 2.1.358, in the desktop app | `CLAUDE_CODE_SESSION_ID`, so each session has a name | Read in a running session |
| Claude Code 2.1.318, in a terminal | A conversation that is taken up again keeps its name, unless `--fork-session` is given. **So one conversation in two windows has one name** | Its help text only |
| Claude Code after `/clear` | A new name | The comment in our own hook, `crates/cli/src/hook.rs`. Not tried here |
| Zed | No name of a session found | Searched in the words of the program. No agent was started |
| Visual Studio Code with Copilot | `AI_AGENT` is in its code, and no name of a session that we could tell as one | Searched in its code. No agent was started |
| A bare terminal | None. All windows of a person share one name, kept in the settings folder | Tried, see below |

**Not checked, because they are not on this Mac:** Codex, Cursor, Gemini CLI, OpenCode, Windsurf and others. Not checked either: `factkeep serve --mcp`, which gets its surroundings from the program that starts it.

## Two copies of one name, tried

With the program of 0.3.0, a throwaway server and the login of an invented person. No agent ran.

| # | What | Result |
| --- | --- | --- |
| 1 | An old window without a name pulls a task | It holds it as `cli-…` |
| 2 | A window with `FACTKEEP_INSTANCE=back-7f3a` elsewhere pulls the same task | Refused: claimed by the first one. **So a name tells them apart** |
| 3 | The same window renews in the folder that the first one pulled | It works, as `cli-…`. **The folder wins over the name** |
| 4 | A third window without a name elsewhere pulls the same task | It gets the task too, with a second folder. **Two windows without a name work on one task, and neither hears of the other** |

Number 4 is so in 0.3.0. Since then `factkeep start agent` gives each window without a name one of its own, also if nobody is replaced. The test for it is `returning::two_windows_without_names_do_not_share_a_task`. **It was written before the code, and neither is compiled yet, so nobody saw it fail.**

## What task 1.3 would take

Whether an agent keeps the name in its commands, in a program without names of its own: one run with 50 commands, and one shortened conversation in it. What a run costs is not measured, so there is no number of tokens here. The owner names an amount first, and the run stops at it.

## Red

`cargo test -p factkeep-team --test returning`, with the functions there and empty: 4 passed, **12 failed**, 8 ignored.

The tests of the server, the command and the page were written beside their code. **Nobody saw them fail first.**

## Green

On 30 December 2026:

- `cargo test -p factkeep-team --test returning`: 16 passed, 0 failed, 8 ignored
- `cargo test -p factkeep-team --test fixed`: 6 passed, 0 failed, 3 ignored
- `cargo test -p factkeep-core --lib fixed`: 5 passed, 0 failed
- `pnpm exec vitest run` in `web`: 1,113 passed. `tsc --noEmit` says nothing
- `cargo check -p factkeep --test server`: no error and no warning

## Not run

- **All tests of the server and of the command,** with `returning::` and `shapes::` among them. They compile, and no one ran them yet. A large build waits for its turn and for room on the disk
- **The walks in a browser.** So nobody has looked at the page yet, at 390 or in the dark either
- `docs/openapi.json` and `crates/review/built` are built at the join, so the test that compares the description fails until then
- `cargo xtask verify`
- Task 1.3, which costs money, and task 3.1 with two real windows
- The program of 0.3.0 against a server with this. No stored shape changed, and it shows the sentence of each refusal, but this was read and not tried

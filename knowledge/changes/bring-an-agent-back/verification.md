# Verification

Nothing is built. This is what was looked at before the plan, on 30 December 2026 on one Mac, without a paid run and without a download.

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

Number 4 is so today, also without this change.

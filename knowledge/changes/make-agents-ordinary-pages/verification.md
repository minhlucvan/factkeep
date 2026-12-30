# Verification

## Part 1: the look

| What | Result |
| --- | --- |
| `cargo test -p factkeep-contract --lib collection` | 20 passed. Red first: the test for a newer format named 5, which this program now knows. It names 6 |
| `pnpm --dir web exec vitest run` | 1,103 passed |
| By hand: icon, mark in the corner, cover, side list, Members, at 390 and wide, light and dark | As in the drawing. A stand-in kept the look, because the trial server is 0.3.0 |

**Not run yet:** `cargo test -p factkeep --test server looks::` with the new test. It compiles, and waits for the turn to build.

## Part 2: a new agent

| What | Result |
| --- | --- |
| `pnpm --dir web exec vitest run` | 1,109 passed |
| By hand against the server of 0.3.0: a name, a text, Claude Code, **Bring it in** | Its page has the handbook with these words, and waits for a yes. A stand-in kept the program |
| At 390 and wide, light and dark | As in the drawing |

**Not run yet:** `looks::a_person_says_in_which_program_an_agent_works` and the walk `someone_new_comes_in`. Both compile.

## Part 3: its space

| What | Result |
| --- | --- |
| `pnpm --dir web exec vitest run` | 1,111 passed. The page below an agent had the robot of the agent at first, seen by hand, and a test holds it now |
| By hand against the server of 0.3.0: a new page in the space of an agent, its place at the side, the way back | Works, for an agent in a window and for one that DeepSeek Harness runs |
| At 390 and wide, light and dark | As in the drawing |

**Not run yet:** the walk `an_agent_has_pages_of_its_own`. It compiles.

## Tried before the plan, with the server of 0.3.0

- A page below `agents/admin` is an ordinary page: it opens in the editor, and a list has it.
- The width was changed on `agents/admin`. The approved version stayed 2, and nothing waited.

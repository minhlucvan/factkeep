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

## Part 4: the front page, the handbook and the skills

| What | Result |
| --- | --- |
| Red: `vitest run app/harness/places app/agents/next` with the places of before | 3 failed, 4 passed |
| `pnpm --dir web exec vitest run` | 1,122 passed |
| By hand against the server of 0.3.0, at 390 and wide, light and dark | The front page, its tabs and the handbook to read are as in the drawing. A stand-in gave what only the new server has: the program, the look, and the copies of an agent |

**Not run yet, and not compiled either:** `crates/server/src/inside.rs`, its tests `inside::`, the samples in `shapes::`, and all walks that look for the new page. Nobody has seen the editor in a handbook. By reading the code only: a program that keeps a folder in step passes over the views of a collection (`the_views_of_a_collection_are_no_file`), so format 5 should not stop it.

## Part 5: messages to an agent in a window

| What | Result |
| --- | --- |
| `pnpm --dir web exec vitest run` | 1,123 passed |
| By hand with stand-in messages, at 390 and wide, light and dark | Read, answered and waiting messages, the outbox, and sending one more look as in the drawing. Nothing scrolls sideways |

**Not run yet, and not compiled either:** all of the Rust code and its tests: `messaging`, `hooks::`, `returning::`, `inside::`, and the walk `a_person_writes_to_an_agent_in_a_window`. No test was seen to fail first, because building waits for its turn. The new tests must run against the code of before then.

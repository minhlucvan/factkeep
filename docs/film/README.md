# The GIFs of the guide

`film.mjs` plays eight small stories in the real program and makes a GIF and a still for each. After a change on a screen, run it again. The stories stand in [SCRIPT.md](SCRIPT.md), and in `story.mjs` as code.

You need Node 24, Google Chrome and `ffmpeg`. Nothing leaves this computer: the server and Chrome listen only on 127.0.0.1, ports 4721 to 4725, and each story begins with a new invented company.

```text
node docs/film/film.mjs --program target/debug/factkeep --example target/debug/factkeep-example --work target/film
```

| Option | What it does |
| --- | --- |
| `--flow stale,kind` | Only these |
| `--to docs/pictures` | Puts the GIFs and stills there. Without it they stay in the work folder |
| `--dark` | The dark look, as `stale-dark.gif` |
| `--stills` | No film: one picture of each step, in `stills` of the work folder |
| `--drawings FOLDER` | With `--stills`: a step that the program cannot do yet gets a picture of the design, marked in red |
| `--practice` | A story that the program cannot play yet is no error |
| `--web WORKTREE` | The screens built in another worktree, on this program. The files are called `-try`, because no program is like that. Never use them |

A GIF is at most 2 MB. The program tries fewer colours and fewer pictures a second until it fits, and ends with an error if it does not. Then the story needs less movement.

## The invented teams

`teams.mjs` has two: the seed company of the example, and Sam with five agents that write code. `companies/larkmoor` has two pages that are laid over the example: a tomato that is gone, and the tests that say why. `companies/fernhill` is all that Sam has, and `companies/fernhill-learned.md` is what one of the agents writes down.

## What is played

A script plays the agents: what they say and hand in stands in `story.mjs`. It may do nothing else with the login of an agent, and `world.mjs` refuses it. **What the program says comes from the program:** out of date, not taken, waits for you, stopped.

Two things on the picture are not the app: the words around it, and in the story stale the small window with the file. The film draws that window, and changes the real file at the same moment. In the story deepagent a real runner starts the agent, gives it the message and ends it at Stop, and "Stopped by you" is its word. The container, the harness and the model are played by the files in `box`. **No real container is stopped there.** The last picture of the GIF says so. Long waits are cut.

The work folder holds the keys of the invented company. Keep it out of Git.

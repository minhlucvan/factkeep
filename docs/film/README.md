# The GIFs of the guide

`film.mjs` plays the use cases of the README in the real program and makes a GIF and a still for each. After a change on a screen, run it again. They stand in [SCRIPT.md](SCRIPT.md), and in `story.mjs` as code.

You need Node 24, Google Chrome and `ffmpeg`. Nothing leaves this computer: the server and Chrome listen only on 127.0.0.1, and each film begins with a new invented company.

```text
node docs/film/film.mjs --program target/debug/factkeep --work target/film
```

| Option | What it does |
| --- | --- |
| `--flow main,process` | Only these |
| `--to docs/pictures` | Puts the GIFs and stills there. Without it they stay in the work folder |
| `--dark` | The dark look, as `main-dark.gif` |
| `--runner-allowed` | Needed for `deepagent-work`, which starts a real runner. Its Stop ends programs on this computer, so ask the owner of the computer first. Without a `--flow` that film is left out |
| `--stills` | No film: one picture of each step, in `stills` of the work folder |
| `--practice` | A film that the program cannot play yet is no error |
| `--web WORKTREE` | The screens built in another worktree, on this program. The files are called `-try`, because no program is like that. Never use them |

A GIF is at most 2 MB, and `main` 3 MB. The program tries fewer pictures a second and then fewer colours until it fits, and ends with an error if it does not. Then the film needs less movement.

Waits are cut out of a film, also the seconds in which the small message of the app would lie over text.

## The invented company

`companies/fernhill.mjs` holds a folder of 34 notes, as a small company would have it: an inbox, customers, suppliers, prices, meetings, processes and decisions, with links between them. Fernhill makes sensors that tell the owner of a boat when water comes in. All films happen there. `teams.mjs` names its agents.

## What is played

A script plays the agents: what they say and hand in stands in `story.mjs`. It may do nothing else with the login of an agent, and `world.mjs` refuses it. **What the program says comes from the program:** out of date, not taken, waits for you, stopped.

Three things on the picture are not the app: the words below it, the list of the folder at the left, and the window of the agent. The film draws them. The list is read from the real folder at that moment, and the text in the window is what the real program printed, with lines left out where it shows "…".

In the film `deepagent-work` a real runner starts the agent behind the wall of macOS, and ends it at Stop. Only the agent is a script, `box/stand-in`: it has no model, no key and no cost. `box.mjs` first lets the program try its walls, and there is no film if one does not hold. This film needs a Mac. Long waits are cut.

The work folder holds the keys of the invented company. Keep it out of Git.

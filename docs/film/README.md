# The GIFs and pictures of the guide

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

## The still pictures

`guide.mjs` takes all other pictures of the guide, also in Fernhill. One command makes them, in about a minute:

```text
node docs/film/guide.mjs --program target/debug/factkeep --work target/guide --to docs/pictures
```

`--only task,today` takes some, and a wrong name lists all of them. `--web WORKTREE` shows the screens built there on this program, for a try. Before a release, take them without it. If a step does not find its words, the command names the picture, ends with an error and leaves `NAME-failed.png` in the work folder. Then look at each picture: nothing may be cut, and what the page speaks of stands in the middle.

No runner starts for a picture. The page of the agent `buyer` shows a computer that is off, because its login was used once and nobody runs it.

## The tour's pictures

The six pictures of `/tour` are real captures of the screens the tour teaches, taken from the built program in a fresh Fernhill space. Run them after the app is built, and again after any screen they show changes:

```text
node docs/film/tour.mjs --program target/debug/factkeep --work target/tour --to web/app/tour/pictures
```

`--to` defaults to `web/app/tour/pictures`; `--work` keeps the invented space's keys and the temporary notes folder (`Seed notes`) out of Git. `--only 4,5` takes only those steps; step 2 needs the page that step 1 writes. The script needs Node 24 and Google Chrome (Chrome writes the WebP itself, so no `ffmpeg` is needed for these). It writes the page “Spring seed list” through the real editor, saves versions of Start here, opens Bring in notes on a folder with one risky name left unticked, asks a helper for a suggestion that waits in Today, and opens the one Create a space form. It saves each screen at 1200×750 as a WebP of at most 80 KB (quality 80, lowered only if one would be over) and stops with an error if a picture is missing, the wrong size, or the six are over 400 KB together. The source files stay flat beside the tour and are copied to the app outside the Vite manifest, so they load only with `/tour`, never on the first load.

## The invented company

`companies/fernhill.mjs` holds a folder of 34 notes, as a small company would have it: an inbox, customers, suppliers, prices, meetings, processes and decisions, with links between them. Fernhill makes sensors that tell the owner of a boat when water comes in. All films happen there. `teams.mjs` names its agents.

## What is played

A script plays the agents: what they say and hand in stands in `story.mjs`. It may do nothing else with the login of an agent, and `world.mjs` refuses it. **What the program says comes from the program:** out of date, not taken, waits for you, stopped.

Inside a film the app is framed by the stage, so the proxy gives a trusted frame's client its key and drops the same-origin rule for the built files; the program itself is unchanged.

Three things on the picture are not the app: the words below it, the list of the folder at the left, and the window of the agent. The film draws them. The list is read from the real folder at that moment, and the text in the window is what the real program printed, with lines left out where it shows "…".

In the film `deepagent-work` a real runner starts the agent behind the wall of macOS, and ends it at Stop. Only the agent is a script, `box/stand-in`: it has no model, no key and no cost. `box.mjs` first lets the program try its walls, and there is no film if one does not hold. This film needs a Mac. Long waits are cut.

The work folder holds the keys of the invented company. Keep it out of Git.

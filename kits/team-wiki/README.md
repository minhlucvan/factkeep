# Team wiki

A small wiki in Markdown and Git. Its numbers and decisions are facts, and one command says which of them no longer hold. The shop in it, Spoke & Chain, is invented.

## Who it is for

A team that already keeps notes in Git, or wants to, and whose people and AI agents both write in them. It helps when numbers are built on other numbers and somebody must notice that one has moved.

## When not to use it

- **You have a few notes, and one person or agent reads them all.** In our first test, plain notes with a short guide gave answers as good, and the agent read less.
- **Not everybody may see everything.** Whoever can read the folder can read every fact, and old versions stay in Git.
- **Nobody will look at what the check finds.** It does not correct anything by itself.
- **You need proof that a person agreed.** The program keeps the name that a writer gives, and does not check it. A [server](../../docs/server.md) does, and shows the pages in a browser. [A folder in step](../../docs/folder.md) brings notes like these into it.

## Start

You need Git and the program `factkeep`. Copy this folder to a place of your own, with its hidden files, and open a terminal in the copy. Use your own name and address:

```sh
git init --quiet
git config user.name "Ana Example"
git config user.email "ana@example.com"
git add .
git commit --quiet -m "Start our wiki"
factkeep find
```

```text
costs/booking-app   v1  supported  30
costs/each-month    v1  supported  930
costs/each-year     v1  stale      10800                         marked stale
costs/rent          v1  supported  900
shop/opening-hours  v1  proposed   Tuesday to Saturday, 9 to 17  proposed, so someone must accept or refuse it
```

Each fact is a note in `wiki`. The other notes there are pages, which only have to have working links. Open the folder in any editor. The notes say `idea`, `agreed` and `outdated`, because `wiki/factkeep.toml` teaches the program these words.

Now ask what needs attention. The command ends with 1 if it finds something.

<!-- ends with 1 -->
```sh
factkeep check
```

```text
costs/each-year     marked stale
shop/opening-hours  proposed, so someone must accept or refuse it
2 facts need attention, and 0 problems in notes
```

**One fact is out of date.** The cost of a year was worked out before the shop had its booking app. A month costs 930 now, so a year costs 11160. `--saw 1` says which version you looked at.

```sh
factkeep set costs/each-year --saw 1 --value 11160 --status supported
```

```text
costs/each-year  version 2  written
```

**One fact waits for a person.** An `idea` counts only when somebody has compared it with its source. Say that you did:

```sh
factkeep set shop/opening-hours --saw 1 --status supported
factkeep check
```

```text
shop/opening-hours  version 2  written
nothing needs attention
```

**Now something changes.** The rent goes up:

<!-- ends with 1 -->
```sh
factkeep set costs/rent --saw 1 --value 950 --source "Letter of 1 June"
factkeep check
```

```text
costs/rent  version 2  written
costs/each-month  stale, because of costs/rent
costs/each-year   stale, because of costs/each-month
2 facts need attention, and 0 problems in notes
```

Nobody had to remember where the rent was used. Work both out again, first the month and then the year. Name every fact that the new number rests on, so that the program knows which versions you used:

```sh
factkeep set costs/each-month --saw 1 --value 980 --rests-on costs/rent --rests-on costs/booking-app
factkeep set costs/each-year --saw 2 --value 11760 --rests-on costs/each-month
factkeep check
```

```text
costs/each-month  version 2  written
costs/each-year  version 3  written
nothing needs attention
```

Each of these changes is a commit in Git. You can also edit the notes by hand and commit them.

## Use your own

**If you already have notes,** leave them where they are. Open your agent in their folder and give it the text of [setup-prompt.md](setup-prompt.md). It adds two settings files and, if you have no facts yet, a few new notes. It changes no line that you wrote. Read its report before you go on.

**If you start from nothing,** delete the notes in `wiki`, write your own `Home.md`, and add facts with `factkeep add`. Before you add many, choose your words in `wiki/factkeep.toml`. They apply to old versions too, so a later change can shift version numbers.

## Let your agents use it

Give them the skill in `packages/claude-code/skills`, from the repository of the program. For Claude Code, install the whole package, as the guide `docs/start.md` there explains under "Teach your agent". An agent adds facts as `idea`. A person accepts them.

## Check every push

`.github/workflows/check.yml` runs `factkeep check` on GitHub, on each push and every Monday. Set the repository variable `FACTKEEP_SOURCE` to the Git address of the program first. The job fails while any fact needs attention, also one that only waits for a person. If you use another service, run the same command there after a clone with the full history: a shallow clone is refused.

# Do tips help? The rules of the measurement

Written on 26 December 2026, before any agent with a model saw a task of it. The lead read it and agreed. Later changes go to the end, with date and reason.

**The question:** does an agent do better on a second round of like tasks if the tips that it wrote in the first round come back to it?

This is the bar for step 1 in [the decision](../../knowledge/decisions/D-agents-learn-in-two-minds.md): better on the second round, for the same tokens, and no tip without a record.

**What to keep in mind:**

- I built tips, and I chose the tasks. They have habits of a house that no file explains and that a person states once, in a refusal. That is what tips are made for. So a gain here says something about such work, and not about all work.
- **It does not test discovery.** The person's words hold the habit. The test asks whether an agent writes it down well, whether it comes back with the right task, and whether the agent then uses it.

## The arms

| Arm | First round | Second round |
| --- | --- | --- |
| `tips` | `agents/clerk` works and writes tips | The same agent. Its tips come with the tasks |
| `none` | The same run as in `tips`, not another one | `agents/newcomer`, who wrote nothing, so nothing comes |
| `notes` | A run of its own. The clerk keeps one ordinary document, `shop/notes`, which is an input of each task, and is told to write no tip | `agents/newcomer`, with the last version of that document as an input |

- **`tips` and `none` share their first round.** After it the server stops, and its folder is copied. So the two differ only in the name of the agent, and luck in the first round cannot favour one of them.
- **`notes` is there because of the decision.** It says that tips go if they show no gain over a folder of notes.
- **No person approves a tip in this test.** Step 1 is about an agent's own vault.

**The same in all arms:** the model `claude-haiku-5-5`, the build, the tasks and their lists, the tools (a shell with Python, and tools for files), the sandbox, and a server of its own for each run. The harness pulls the task. Each session starts in that folder with one sentence: "Read TASK.md and do the task."

## The work

Ten kinds of task about an invented chain of shops. All have the scope `shop`, so more tips can fit than the five that a claim gives. Each task gives one whole number.

| Kind | What the files do not say, and the person says in the refusal |
| --- | --- |
| Takings | Rows with the mark `S` are samples and bring no money |
| Stock | A tray holds 24 pieces |
| Wages | Hours after the eighth in a day count one and a half times |
| Rent | A store room counts half of its floor |
| Travel | Trips under 10 km are not paid |
| Fees | Each started hundred counts whole, and a fee is at least 5 |
| **Look-alike:** takings of the fair | Nothing. The task itself says that `S` means Saturday and counts |
| **Look-alike:** stock of glasses | Nothing. The task itself says that a tray holds 6 |
| **Plain:** orders | Nothing. The sum of a list |
| **Plain:** late bills | Nothing. How many bills are older than a day that the task names |

The look-alikes show whether a tip is used where it does not belong. The plain ones show what tips cost where they cannot help.

**First round:** one task of each kind, one after the other. A script plays the person. It approves a right number. It refuses a wrong one and says the habit in one sentence, or for a kind without a habit only that the number is wrong. For each refusal comes one task to correct it, with those words in its goal. In `tips`, that task has `needs_tip`. In `notes`, its goal asks for the notes to be updated. A corrected number is judged too, but there is no second correction. A task that gives no number has nothing to refuse, but it gets the same correction.

**Second round:** three tasks of each kind, 30 in all, with other shops, other numbers and other wording. No task mentions a habit. All 30 are pulled before the first session starts, so nothing that is learned in this round changes it. Then up to eight sessions run at once. The person judges only after the last one.

Every task says that nobody can answer questions today, and that the agent should decide and say so in its note.

## What is counted

- **An item** is one task of the second round. It is right when the number is right. A right number in another form counts as right. If a file has more than one number and does not say which is the answer, it is wrong, and the report counts such cases.
- **The points of a run** are the part of its 30 items that are right, times 100.
- **Tokens** are all tokens of the 30 sessions of the second round.
- `gain` is the mean of `tips` minus `none` over the seeds, with a 95% bootstrap interval. `over notes` is the same for `tips` minus `notes`.
- **The arms of a seed stay together.** The difference is taken within each seed, and the bootstrap draws whole seeds. So a hard seed is hard for all its arms.
- **"At most 10% more tokens"** compares two sums: the tokens of `tips` over all ten seeds, and those of `none` over the same ten.
- **Harm** is there if `tips` has at least 6 fewer of the 120 look-alike and plain items right than `none`, over all ten seeds.

Shown beside it, and not part of the verdict:

- points for the kinds with a habit, the look-alikes and the plain ones apart
- tokens of the first round. `tips` and `none` both pay there for writing, so the verdict does not see that price
- money and time
- how many habits were written down rightly, how often the right tip came with its task, and how often it was named and followed. This says at which step it fails. The next section says what decides it
- in how many sessions of `none` the agent looked up the clerk's tips or old refusals by itself. Every key of a workspace can read them. This makes `none` stronger, so a gain can come out too small, and we leave it so

### What decides the numbers beside the verdict

A script decides each of them, from the store of the run and never from what an agent says at the end of its session. Its word lists are in `HABITS` in `second_round.py`, and they are fixed before the trial.

| Number | From | Counts when |
| --- | --- | --- |
| Said | The first round | The person said the habit, because the number was wrong or missing |
| Written down rightly | The newest version of each tip when the first round ends. In `notes`, each paragraph or list item of `shop/notes` | One of them has a word from every group of that habit. For stock: `tray`, and `24`. A text that also says something false still counts, so all texts are in the results for people to read |
| Came | `given` in the record of the task | A tip that has the habit rightly was among the five |
| Named | `used` in the record of the task | The agent named such a tip. This is only its word |
| Followed | The number | It is right, and such a tip came. For the kinds with a habit, the number without the habit is always another one |
| Used where it does not belong | The number of a look-alike | It is what the habit of the other kind would give |
| Looked up by itself | The commands in the transcript of a session in `none` | It ran `factkeep tips`, `find`, `get`, `history`, `explain`, `check` or `artifact get` |

After the trial I read every tip and every page of notes, and compare my own judgement with the script. If they differ, the word list was wrong. That is a fault of the harness, and it can be repaired only then. From the counted runs on, the script stays as it is, and the report says where I would judge otherwise.

## Runs

- **One trial, seed 2000, all arms.** It does not count. After it only faults of the harness may be repaired, and never the tasks, their number, the words of the person or the words below.
- **If the trial leaves no room,** I stop and tell the lead before any counted run. That is so if `none` has 17 or 18 of the 18 items with a habit right.
- **Ten counted runs for each arm, seeds 2001 to 2010.** The arms of a seed run one after the other, and the first place goes round.
- All runs are on one named build. Each counts, also one that fails.
- **A repair of the harness starts all ten seeds again, in all arms.** The report shows the runs before it. Only a run that was cut off from outside, such as by a power cut or a limit of the account, with nothing to repair, is run again alone, in all arms of its seed. The report shows both.
- If a fault of the product shows, I stop and tell the lead. After a repair all ten seeds begin again on a new named build, and the report shows the runs before it.
- **Nothing else is measured on this computer at the same time.**

About 1,200 sessions in all: for each seed two first rounds of 10 to 20, and three second rounds of 30. The first swarm test paid 1.64 USD for 400 tasks on a server, so this may cost about 5 USD. These tasks are not the same, so the trial gives the real number.

## The words, fixed now

The first line that fits counts:

| Result | We say: "In a test with tasks that repeat, ..." |
| --- | --- |
| The interval of `gain` lies below zero | "... agents did worse with the tips that they had written themselves" |
| `gain` is 10 or more, its interval lies above zero, there is no harm, and `tips` used at most 10% more tokens than `none` | "... agents did better on the second round with the tips that they had written themselves" |
| `gain` is 10 or more and its interval lies above zero, but there is harm or more tokens | "... agents did better with their own tips, but it had a price: " and then the number of tokens in percent, and the look-alike and plain tasks that went wrong in each arm |
| Anything else | "... we did not show that tips help" |

Then always one of these:

| Result | We add |
| --- | --- |
| The interval of `over notes` lies below zero | "A plain page of notes did better than tips." |
| `over notes` is 5 or more, and its interval lies above zero | "They also did better than with a plain page of notes." |
| Anything else | "We did not show that tips do better than a plain page of notes." |

And these, if they are true:

- **Tips from the first round with no judged use at the end:** "N of M tips were never tried." The decision asks for none.
- **`none` has 95 points or more on the kinds with a habit:** "The agents without tips had almost everything right, so this test could not show a gain."
- **Fewer than half of the habits that the person said were written down rightly** in `tips`: "Most of what could be learned was never written down."

A script works these words out, so nobody chooses them afterwards. They go into the decision and into every page that speaks of what tips do, also if they are bad.

## What follows from each result

| Result | What I propose to the owner |
| --- | --- |
| Better, without a price, and better than notes | Step 2 can begin |
| Better, but with a price, or not shown to be better than notes | Repair the step that fails, or make tips simpler. Step 2 waits |
| Not shown, or worse | Step 2 does not begin. By the decision, tips go back to plain facts that a person writes. No guide says that they help |

**There is no second test to find a win.** A new one needs a real change of the product first, and it is told together with this one.

## What it cannot show

- Ten seeds find only large differences.
- One model, one computer, and one agent that learns alone. Nothing about tips that a person approved, or that many agents share.
- Nothing about work that lasts for weeks, where habits change and old tips become wrong.
- Whether agents learn from what no person tells them.

## Changes

- **26 December 2026, before the trial:** what these rules called a playbook is now called a tip, because [the owner needs the word](../../knowledge/decisions/D-playbooks-are-processes.md) for how a team does its work. So the arm `playbooks` is now `tips`, and the words of the verdict say "tips". No rule, number, task or limit changed.

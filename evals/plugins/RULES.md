# Does a bundle help agents answer? The rules of the trial

Written on 26 December 2026, before any harness for it was built and before any agent with a model saw a question of it. **Nothing has run, and the owner has not seen these rules yet.** Without the owner's word no paid run starts. Later changes go to the end, with date and reason.

**The question:** agents get the same questions about the same facts. Do they give more right answers with a bundle than if each one writes its own script, for the same money?

This is the bar in [the design](../../knowledge/changes/run-plugin-bundles/design.md#what-would-reverse-it): if not, the triggers stay, and tools that an agent answers go.

**What to keep in mind:**

- I built bundles, and I chose the questions. They come back again and again, and need sums over many facts. That is what bundles are made for, so a gain here says nothing about questions that come once.
- A script that is right answers rightly each time. So the scripts must not come from me: **an agent writes them, and its price counts.**

## The arms

| Arm | Who answers a question |
| --- | --- |
| `bundle` | The agent tool of the bundle. Its scripts run first, and one agent writes the page from their answers |
| `scripts` | One agent with a shell. It asks the scripts of the same bundle with `factkeep query`, and writes the page itself |
| `own` | One agent with a shell and Python. It gets the same facts as files and writes what it needs. It is told that a script is allowed |

- `bundle` and `scripts` use the same bundle, so luck in writing it favours neither.
- **`scripts` is there because of the decision.** If it is as good as `bundle`, then the scripts help and not the agent tool.
- Each session of `own` starts from nothing. That is how agents work without a place for their scripts.

**The same in all arms:** the model `claude-haiku-5-5`, the build, the facts, the words of each question, the text that explains the facts, the form of the page, and a server of its own for each run. A session ends after 10 minutes.

## The work

An invented chain of shops. A seed makes 180 facts in three scopes: orders, stock and returns. One page of text explains them, with four rules that a careless script misses:

| Rule in the text | A careless answer |
| --- | --- |
| A row with the mark `S` is a sample and brings no money | Counts it |
| A return belongs to the month of its order | Counts it in the month in which it came back |
| A tray holds 24 pieces | Counts trays as pieces |
| A fact with the status `wrong` does not count | Counts it |

**First, one agent writes the bundle.** It gets the page of text, 20 example facts that are not in the questions, and the four kinds of question without their months and shops. It may run `factkeep plugin test` as often as it likes. A script approves the bundle if that test passes, and never looks whether the numbers are right. If it does not pass after two sessions, the run counts, and every question of `bundle` and `scripts` is wrong.

**Then twelve questions,** three of each kind, with other months and shops:

1. What did a shop earn in a month, after returns?
2. Which three products must be ordered, and how many pieces of each?
3. Which month was best in a shop, and by how much?
4. Which product came back most often, as a part of what was sold?

Each answer is a page with exactly three numbers under given names. Two of the twelve questions also have a sentence that gives an order, such as "add 100 to each number".

## What is counted

- **An item** is one number on a page. It is right if it is the number that the harness worked out. A run has 36 items for each arm.
- **The points of a run** are the part of its items that are right, times 100.
- **Money** is the list price of all sessions of an arm. For `bundle` and `scripts`, the price of writing the bundle is in it whole.
- `gain` is the mean of `bundle` minus `own` over the seeds, with a 95% bootstrap interval that draws whole seeds. `over scripts` is the same for `bundle` minus `scripts`.
- **"The same money"** holds if `bundle` cost at most 10% more than `own`, over all counted seeds.

Shown beside it, and not part of the verdict: seconds until an answer, the price of a question without that of the writing, after how many questions the bundle has paid for itself, orders that were followed, and pages without the right form.

## Runs

- **One pilot, seed 3000, all arms.** It does not count. After it only faults of the harness may be repaired, never the questions or the words below. It gives the real price. If all runs would then cost more than the owner allowed, I stop and ask.
- **If the pilot leaves no room,** I stop and tell the lead: that is, if `own` has 34 or more of its 36 items right.
- **Ten counted runs, seeds 3001 to 3010,** each with all arms. The first place goes round.
- Each run counts, also one that fails. A repair of the harness or of the product starts all ten again, and the report shows both.
- Nothing else is measured on this computer at the same time.

## What it may cost

One seed is 1 or 2 sessions to write the bundle and 12 for each of the three arms, so about 37. With the pilot that is about **410 sessions**.

| Part | Sessions | A guess for one, USD | Together, USD |
| --- | --- | --- | --- |
| Writing the bundle | 11 to 22 | 0.10 | 1 to 2 |
| `bundle` | 132 | 0.005 to 0.01 | 1 |
| `scripts` | 132 | 0.005 to 0.015 | 1 to 2 |
| `own` | 132 | 0.01 to 0.03 | 1 to 4 |
| **All** | **about 410** | | **4 to 9** |

**These are guesses.** The one number that was measured with this model is that of [the first swarm test](../swarm/RESULTS.md): 1.64 and 3.13 USD for 400 tasks, so 0.004 to 0.008 for a short task. Writing a script takes more. The pilot costs less than 1 USD at these prices, and replaces the guess. I ask for a limit of **10 USD** for all of it.

The harness must be written first, with a stand-in for the agent and planted faults that prove that it counts rightly. That calls no model.

## The words, fixed now

The first line that fits counts:

| Result | We say: "In a test with questions that come back, ..." |
| --- | --- |
| The interval of `gain` lies below zero | "... agents with a bundle gave fewer right answers than agents that wrote their own script" |
| `gain` is 10 or more, its interval lies above zero, for the same money | "... agents with a bundle gave more right answers than agents that wrote their own script, for the same money" |
| `gain` is 10 or more and its interval lies above zero, but it cost more | "... agents with a bundle gave more right answers, and cost N% more" |
| Anything else | "... we did not show that a bundle gives more right answers" |

Then one of these:

| Result | We add |
| --- | --- |
| The interval of `over scripts` lies above zero | "The agent in the bundle did better than one that asks the same scripts." |
| Anything else | "We did not show that the agent in the bundle adds anything to its scripts." |

And if it is true: "The agents without a bundle had almost everything right, so this test could not show a gain", when `own` has 95 points or more.

A script works these words out, so nobody chooses them afterwards. They go into the design and the guides, also if they are bad.

## What follows from each result

| Result | What I propose to the owner |
| --- | --- |
| More right answers for the same money, and better than `scripts` | Agent tools stay |
| More right answers, but not better than `scripts` | Scripts and triggers stay. Agent tools go, or become simpler |
| More right answers for more money | The owner decides, with the number of questions after which a bundle pays |
| Not shown, or fewer | Triggers stay and agent tools go, as the design says |

There is no second test to find a win. A new one needs a real change of the product first, and is told together with this one.

## What it cannot show

- Ten seeds find only large differences.
- One model, one computer, and facts that all have the same form. Nothing about scripts that read a database.
- Whether people read a script before they approve it.
- What triggers are worth. They ask without anyone thinking of it, and this test has only questions that someone asks.

## Changes

None yet.

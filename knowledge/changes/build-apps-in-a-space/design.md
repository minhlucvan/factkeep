# Design

## The seed counter, whole

```toml
# views/seed-counter/view.toml
view = 1
title = "Seed counter"
opens_alone = true

[read.stock]
kind = "variety"
fields = ["title", "Stock", "Price"]
sort = { logic = "runs-out" }

[can.sell]                                  # what it can do
words = "Sell"
on = "stock"                                # one row of it
ask = { grams = { type = "number", unit = "g", min = 1 } }
only_if = "grams <= Stock"
else_say = "There are only {Stock} g left."
change = { Stock = "Stock - grams" }
begin = [{ kind = "sale", with = { Variety = "{this}", Grams = "{grams}" } }]

[[screen]]
title = "Stock"
  [[screen.show]]
  look = "cards"
  rows = "stock"
  buttons = ["sell"]
```

```js
// logic/runs-out.js: which runs out first?
export default function ({ rows }) {
  return rows
    .map((r) => ({ ...r, days: r.sold_per_day ? r.Stock / r.sold_per_day : Infinity }))
    .sort((a, b) => a.days - b.days);
}
```

```toml
# logic/runs-out.cases.toml
[[case]]
name = "What nobody buys comes last"
rows = [{ Stock = 5, sold_per_day = 0 }, { Stock = 100, sold_per_day = 10 }]
gives = [{ Stock = 100 }, { Stock = 5 }]
```

What a person reads before the yes:

> **Seed counter.** It reads Stock and Price of all Varieties.
> **It can do one thing:** Sell takes grams off Stock and begins a Sale. Only who may change that Variety can press it.
> It has one script, which sorts. It reaches nothing. 3 of 3 cases are right.

## Where each kind of logic runs

| What | Where | May touch | Needs |
| --- | --- | --- | --- |
| Condition, sum, formula | In Factkeep | What the reader may read | Nothing |
| A script that sorts or works out | The box, on the server | Only the rows it is given | A yes before others see it |
| A script that says yes or no to a value | The box | The change and the page | A yes, always |
| A rule with an action | Factkeep, by a runner's round as today | What its mandate names | The mandate |
| Something outside | A plugin on a runner | What its computer allows | Two yeses, as today |
| Judgement | An agent | Its own rights | Its task or mandate |

**A person never has to know which.** An agent takes the first line that is enough, and the check says so if a script does what a formula could.

## An action

- **It says all it may change, beforehand, as data.** A script can work out a value for it, and can never choose which page or property is changed.
- **It is an ordinary change by the person who pressed.** The same rights, limits, policies and history. The history says "with Seed counter".
- **It holds to what was on the screen.** If Stock was changed in between, the action works with the new value if the rule still fits, and else says what happened. Pressing twice does it once.
- **All or nothing:** Stock and the Sale are one commit.
- **Only a press by a person starts it.** A view that opens never does anything. An agent does the same action by its name through its own door, with its own rights and mandates.
- **Undo** for as long as nobody changed the same thing since. It is a new version.
- **At most 20 pages by one press.** More asks again with the number.

## Checks of a kind

```toml
[[check]]
words = "The end is not before the beginning."
holds = "Until >= When"
```

It is asked where a value is checked today, at every way in, and answers with its own words. Pages from before stay, with a hint. If a script is needed, `logic = "name"` stands instead of `holds`. **If a script fails or takes too long, the value is not refused.** It is taken with a hint, or a broken script would keep a team from working.

## A rule that does something

A rule may name an action of the space, if a mandate covers it: "Agents and rules may order again up to 200, twice a week." The limits, the stop with the giver and the line in Today are those of mandates. Without a mandate the same rule makes a task with the action ready to press.

**A rule still never sets off a rule,** and no more than 50 changes come from one cause.

## An app

An app is a view with screens. It adds an address of its own, a name on the phone, a way back, and nothing else: no login, no rights, no store. It keeps nothing for itself. What it needs to remember is a page of a kind, so everybody else can use it too.

## Rejected

| Instead | Why not |
| --- | --- |
| Scripts that read the store while they run | Nobody could say beforehand what an app reads. And the same input would not give the same answer |
| Scripts that write | See the actions: what can happen must be readable before the yes |
| HTML of the author in a frame, as [MCP Apps](https://modelcontextprotocol.io/extensions/apps/overview) and [Airtable](https://support.airtable.com/docs/ai-generated-interface-elements-in-airtable) do | It is the way to anything one can imagine, and to a screen that looks like our login. Nobody can read what they approve. It can still come later, as one more look, after an attack review |
| Running it with a service of somebody else | The data would leave the server of the company |

## What would reverse it

- Of five apps that people ask for, fewer than three can be made. Then we look at the frame for own looks earlier.
- Somebody presses a button and does not expect what follows. Then actions show what they will do before each press.
- A flaw passes the box. Then scripts move to the runner, as [D-scripts-in-a-box](../../decisions/D-scripts-in-a-box.md) says.

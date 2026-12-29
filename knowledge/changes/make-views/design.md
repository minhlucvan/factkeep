# Design

## Context

- **Kinds are there:** properties, both ends of a relation, limits, and one rule that checks values at every way in.
- **Views are there in three places that do not know each other:** the views beside a collection (`Collection`), the parts in a page (`part: table`), and Today. This change gives them one form and does not add a fourth.
- **The owner found the last design "too complex and not flexible as Notion".** So a person never sees the words read, bind or schema. They see a thing on a page, and can say what should be different.

## The words

| Word | Is | People see |
| --- | --- | --- |
| Look | One way to draw, made by us, such as `bars` | A choice of pictures |
| View | What is read, what is worked out, and a look. Has a name | A page under Views |
| Block | A view that stands on a page | "Add to this page" |
| Layout | A view that shows on top of every page of a kind | "How a Variety looks", on the page of the kind |
| Page of views | A view whose look is `columns` or `stack`, with others in it | A page like any other |
| App | Pages of views with buttons | In a later change |

**One shape for all.** Block, layout and page differ only in where they stand. Rejected: a shape for each, as Notion and Airtable have, because an agent would have to learn four, and something made as a block could not grow.

## A view is a folder with two files

As a mandate is: `README.md` says it in words for people, and `view.toml` decides.

```toml
# views/what-to-order/view.toml
view = 1
title = "What to order"

[can_set.below]                 # what a person can turn where it stands
type = "number"
unit = "g"
start = 100

[read.low]                      # what it reads. The name is free
kind = "variety"
only = [{ property = "Stock", test = "under", value = "{below}" }]
sort = { property = "Stock" }
fields = ["title", "Stock", "Supplier"]

[work.count]                    # what is worked out
of = "low"
how = "count"

[[show]]
look = "number"
value = "{count}"
label = "to order"

[[show]]
look = "table"
rows = "low"
```

On a page it is a link, so every other Markdown program shows something useful:

```markdown
[What to order](/views/what-to-order "part: view; below: 600")
```

On the page of a kind, `{this}` is the page that is open:

```toml
# views/variety-top/view.toml: three numbers on top of each Variety
view = 1
title = "Variety at a glance"
top_of = "variety"

[read.batches]
kind = "batch"
only = [{ property = "Variety", test = "is", value = "{this}" }]
fields = ["Weight"]

[work.kept]
of = "batches"
how = "sum"
field = "Weight"

[[show]]
look = "columns"
  [[show.in]]
  look = "number"
  value = "{this.Stock}"
  [[show.in]]
  look = "number"
  value = "{this.Germination}"
  [[show.in]]
  look = "number"
  value = "{kept}"
  label = "from all batches"
```

**In a file a property is called by its word,** as people see it. When it is stored, its id is put beside it. So a view goes on after a property gets another name, as kinds do today.

**Rejected:**

| Instead | Why not |
| --- | --- |
| One JSON tree sent by the agent, as [A2UI](https://docs.crewai.com/v1.15.52/en/learn/a2ui.md) does | Made for one answer in a chat. Ours is kept, read by people, compared line by line, and changed for years. We take its idea: a list of parts that we made, bound to data by name |
| A query language in text | Every part of it must be taught, checked and kept forever. Conditions exist already and are the same as in a table |
| Only HTML of the author, and no looks of ours | Nobody could read what they approve, and an agent would build each table anew. It is there beside our looks, for whoever trusts it: [run-html-you-trust](../run-html-you-trust/proposal.md) |
| A block of code in the page | Other programs show code to a person, and the same view on five pages would be five copies |

## What it can read

| From | Gives | Bound by |
| --- | --- | --- |
| Pages of a kind, or below a place | Rows with the named fields | Conditions as in a table |
| This page | One row | `{this}` |
| Pages that lead here | Rows | The other end of a relation |
| Tasks, and the journal | Rows with fixed fields | The same conditions |
| Facts below a place | Rows with value, date and status | The same conditions, and a day for past views |
| Another read of the same view | Its rows | Its name |

**At most eight reads in one view, 10,000 rows for each, and three views deep.** A view that would show itself is refused. If there are more rows, the view says how many it left out, and never shows a sum of a part as if it were the whole.

## What it can work out

`count`, `sum`, `average`, `smallest`, `largest`, `share`, each also `by` one property, or by day, week, month or year. That is all. Numbers are exact, with the code that adds up facts today. Different units are never added: the view says which ones it found.

## Values that are worked out, on the kind itself

What belongs to the thing should stand on the thing, so that every table, rule and view sees the same number. So it is a property and no view:

```toml
# types/variety: two properties more
[property.Kept]
from = { kind = "batch", through = "Variety", how = "sum", field = "Weight" }
unit = "g"

[property.Good]
formula = "Stock * Germination / 100"
unit = "g"
```

- A formula has names, numbers, `+ - * /`, brackets, `round`, `min`, `max` and `if … then … else`. No loops, no text magic. It always ends.
- **It is never written into the page.** It is worked out when it is asked for, and the index keeps a copy. So nothing old can be left standing, and no version is made by it.
- **An empty value is not zero.** If a part is missing, the result is empty and says what is missing.
- It may use another worked-out property, but never in a circle.
- A past view works it out from the values of that day.

Rejected: writing the result into every page, as a trigger would. A page would get a version that nobody wrote, and for a moment it would be wrong.

## Rights

- **The reader's rights, always.** Each read goes through the same gate as a page. The view has no rights, nor does whoever made it.
- **What is hidden is not counted.** The view says "of what you may see" if the reader has no right to a whole place that it names. It gives no number of what is hidden.
- **A worked-out value follows the same rule,** so Kept can differ between two people. A rule or a mandate that uses it takes the rights of whoever gave the yes.
- **An answer that is kept** is kept for one set of rights, and is dropped when a page in it or a right changes.

## Who can do what

| Who | Can |
| --- | --- |
| Anybody who may write in the space | Make a view, put it on their page, turn what can be turned |
| An agent | The same, as a draft |
| Whoever may approve there | Let others see it, put it on top of a kind, switch it off |

- **A draft is seen by who asked for it and by who may approve.** For others the block shows the last approved version, or nothing.
- **A yes is for exactly one version,** and reads: "It reads Stock and Supplier of all Varieties. It changes nothing."
- **A mandate may cover it:** "Agents may change how views look, as long as they read nothing more."

## How an agent makes one

1. It asks `view.guide`: the looks, the kinds of this space with their properties, and three examples. One answer, at most 6 kB.
2. It writes the file and asks `view.try`. That answers with faults in words and a line, the first rows, and a picture in words: "One number, 14, to order. A table of 14 rows."
3. It writes the draft. The person sees it where they asked for it.
4. The person says what should be different, or yes.

**The same is checked at every way in,** by one rule in `crates/core`, as with values of a kind: unknown kinds, fields and looks, a sum of words, two units, a circle, a field that is read and never used.

## For a person

- **"Add to this page"** lists the ready views with a small picture, then "Say what you want to see". No builder with forms at first.
- **On a block:** another look, what can be turned, "Say what to change", and open the view. Four things.
- **The page of a view** shows it live, then in words what it reads, where it stands, who made it and when. The file is behind "See the file".
- **On the page of a kind:** "How a Variety looks", with the layout on top. The text that people wrote always stays below, whole.

## If something is wrong

| Case | What people see |
| --- | --- |
| A property was taken off | "This needs Stock, which was taken off Variety." The page around it stands. Its owner gets one line in Today |
| Nothing fits | "Nothing here", in the words of the kind |
| It takes longer than 2 seconds | The last answer with its time, or a line that says it goes on |
| It is switched off | The link, as plain text |

## What would reverse these choices

- Of the ten screens in task 1.1, fewer than six can be made. Then we stop and look at reading and looks again.
- Agents make a right view in fewer than 8 of 10 tries. Then the shape is too hard, and we make it smaller before going on.

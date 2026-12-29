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
| The page that a property leads to | One value of it, such as `Who.Hours` | One step and no more, with the rights of the reader |
| Pages that lead here | Rows | The other end of a relation |
| Tasks, and the journal | Rows with fixed fields | The same conditions |
| Facts below a place | Rows with value, date and status | The same conditions, and a day for past views |
| Another read of the same view | Its rows | Its name |

**At most eight reads in one view, 24 with all views in it, 10,000 rows for each read, 50 looks with those of all views in it, and three views deep.** Beyond a limit only the limit is told, and nothing else is looked at. A view that would show itself is refused. If there are more rows, the view says how many it left out, and never shows a sum of a part as if it were the whole.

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

## How a value went over time

**A plan, agreed with the lead on 29 December 2026. Nothing of it is built.** We keep every version with its day, and no screen shows it. Screen 8 fails only for want of this. It is built after 3.3, and the index comes after 0.3.

### The file

```toml
view = 1
title = "How our stock went"

[can_set.months]
type = "number"
start = 12
label = "For how many months"

[read.stock]
kind = "variety"
over = { every = "month", last = "{months}" }
fields = ["page.day", "Stock"]

[work.all]
of = "stock"
how = "sum"
field = "Stock"
by = "page.day"

[[show]]
look = "line"
rows = "all"
label = "Stock of all Varieties"
```

- **`over` is one new word on a read.** `every` is `day`, `week` or `month`, and `last` says how many points. The last point is today, and each one before it is the end of a day, a week or a month, by the clock of the reader. So `last = 12` with months gives eleven ends of months and today.
- **A row is one page at one point,** and `page.day` is the day of the point.
- **A sum over the pages needs `by = "page.day"`.** Without it the stock of twelve months would be added up, and that is no amount of anything. Such a view is refused.
- **One page alone:** `only = [{ property = "page", test = "is", value = "{this}" }]`. The word `page`, for the page itself, is new too.
- **Two questions look alike, and both can be asked:**

| Question | How |
| --- | --- |
| How many jobs were open at the end of each month? | `only` in the read with `over`. It is asked at each point, with the values of that point |
| How did the stock go of those that are low now? | A read without `over` finds them, and a second one with `read = "low"` and `over` follows them |

### One rule decides all else

**A point shows what the same read would have shown on that day.** For a past view that is the past view of that day. This is also its test: each point is compared with the answer of a view of that day, for random stories of pages.

There is one exception, to keep it cheap: **the kind of a page and its place are those of the last point.** A page that became a Variety in May counts in March too, if it had a stock then.

### The cases

| Case | What it does |
| --- | --- |
| **Now** | A value counts from the day it was recorded, or from its yes if that came later |
| **As of a day** | The last point is that day. Only versions and yeses recorded by then are read at all, and each point is "as of" its own day |
| **Public by a day** | The last point is that day, and each point is "public by" its own day. A version without a public date counts from its recorded one. One that rests on something counts only when that is public too. **The rule in `past.rs` is asked for each point,** and no second one is written: to place a version at its own public date alone would show it too early |
| **When it was true** | `valid` moves nothing. A stock of March that somebody types in May stands in May, and the chart says "as it was recorded" below. If a company brings in old numbers, they all begin on that day |
| **Only proposed** | Not drawn. At each point the newest version counts that had a yes by then, from a person or a mandate. If nobody had said yes to any version of the page by then, the newest one counts that is not `proposed` |
| **Refused or taken back** | From that day the version before counts again, or nothing. The points before stay, because that is what stood there |
| **Something waits now** | Below the chart: "2 pages have a newer value that waits." So the last point can differ from a table, which shows the newest version. **Only the count is told, and no value** |
| **Hidden now** | Nothing of the page, at no point, also if this reader could read it in March. It is not counted either |
| **Open now, hidden then** | Its old versions are drawn, **if this reader can open them today in the history of the page.** Whoever takes down a wall is told already that everybody can then read the page "with its older versions" |
| **A version that the history hides** | The chart hides it too. There is a gap that says "cannot be seen", without a value and without its day. The value before does not go on through it, because it did not stand then |
| **A place that the view names is hidden** | "Of what you may see", as in every view |
| **No new value** | The last one goes on, because it still stood. The line goes in steps, and each point says since when its value stands |
| **No value yet, or emptied** | A gap, and never zero. A sum says at each point how many pages had none. A page that did not exist yet is no gap and is not counted |
| **In the trash** | It counts until that day and not after. A page that is in the trash now keeps its points, or the sum of March would change in May |
| **Another unit** | Nothing is turned into another one. Only the stretch with the unit of the last point is drawn, and below stands "Before 3 March it was in kg, and is not drawn." The kind keeps its versions too, so the day is known |
| **Another kind of value** | A word where a number is wanted is "unclear", and counted as such |
| **Another name** | Nothing changes, because the property is known by its id and its older words. A choice too |
| **Taken off** | The view says "This needs Stock, which was taken off Variety", as every view does. The values stay in the pages, and the whole line is back with the property |
| **Worked out** | Refused at first, with the reason. The value depends on the formula of that day and, for a sum, on every page that led there. **Most sums over time need none:** read the Batches with `over` and add up their Weight by `page.day` |
| **A step, as in `Who.Hours`** | Refused at first. It would need the story of the other page too |

### Never more than the history

**The chart and the history of a page ask one function, for each version, whether this reader may open it.** It is not written twice, so nobody can change the one and forget the other.

- Today the history hides no single version. A page is open with all of them or not at all, and `editor::history` in `crates/server` holds one rule beside the walls: the Today of another person is hidden. A chart that asked only the walls would miss that one.
- That rule lies in the server, and a view is read in `crates/app`. So the server passes the function in, as it does with the rights.
- **The test:** for random pages, rights and readers, each value in the chart stands in a version that the same reader can open in the history. It runs once with a rule that hides single versions, or it would show nothing about them.

### The limits

A version holds the whole text of its page, so 10,000 pages with 50 versions are 500,000 pages of text. **No request may read those.** So it comes in two steps.

**First, straight from the store:**

| | At most |
| --- | --- |
| Points | 60 |
| Reads with `over` | 2 in one view, with all views in it |
| Pages | 500 |
| Versions of all these pages, with those of their yeses | 5,000, read 100 pages at a time. It stops at the first one more |
| "Public by" | The same with 1,000 versions, because the rule runs once for each point and reads the sources too |
| Time | 2 seconds for all, then the last answer with its time, as elsewhere |

**Beyond a limit there is no line at all,** also none for the part that was read. The view says "These pages have more than 5,000 versions: ask for fewer with `only`, `below` or `last`." If `only` is asked at each point it saves no reading, so the message then names a read of its own that chooses first.

**Then, from the index, for 10,000 pages:** a table with one row for each value that began: page, word of the field, commit, value. Most versions change one or two fields, so I expect one or two rows for each. It is made from the versions and can always be made again. Three things about it are open, and none is measured:

- Today everything in the index follows from the newest record alone. This would be the first part that does not, so it needs its own test that it can be thrown away.
- Which version counted on which day needs the yeses as well. They come into the same table as events.
- The goal is 10,000 pages with 50 versions each and 12 points in 300 ms, as a test. **If it is not met, the limits of the first step stay.** "Public by" stays with the first step in any case.

A sum over 10,000 pages and 60 points is worked out as it is read, page by page, with one sum for each point. Rows are kept only if a look shows them, and then at most 10,000.

### What it needs and does not have

- **The end of a week and a month** comes from the code of "kinds" that also finds the month of a day.
- **Whether a page was in the trash on a day** is known by the tree, also if a page above it went there: `Then::trashed` in `crates/contract/src/tree.rs`. `crates/app` has no tree yet, so whoever asks passes that in, as with the rights.
- **The kind on a past day** comes with 3.3.

### Where it lies, and what is tested

- **Shape:** `over` in `crates/contract/src/view.rs`. **Rule:** `crates/core/src/views/over.rs`, which gets versions, yeses and points, and gives one value or its absence for each. It asks `approval`, `versions_public_by` and `value_story`, and writes none of them again. **Reading and rights:** `crates/app/src/views.rs`. No new crate.
- **Red first:** each row of the table of cases, the comparison with past views, the comparison with the history, two readers of whom one may not read a page, and one version more than the limit.
- **3.4 tries it too:** somebody else looks for a hidden value in a gap, in a count, in "since when" and in the time that an answer takes.

### Not in it

One line for each page or each choice in one picture, a change in percent, a comparison with last year, and hours. Each can come later without another file.

### What would reverse it

If the test shows that people read "as it was recorded" as "as it was", the chart needs the day on which something was true. Then `over` gets a word for it, and it never decides who may see what.

## Two wishes beside it

**A chart of a sum over a relation: it fits, and needs nothing new.** Such a sum is a property of the kind, with a type and a unit as every other one. So a chart of what each Variety has in its Batches is `look = "bars"`, `rows = "varieties"`, `fields = ["Kept"]`. It works as soon as kinds have worked-out values (2.2), and a test by that name belongs there. A sum over sums is the same. Over time it goes by the Batches, as said above.

**"Only for me": it fits, and the file stays as it is.** What is missing is a place and a sign:

- **Whoever may write says "Only for me" after a change.** The changed file is then a page on their own desk. It names the view and the version from which it came. Nobody else can read a desk, so no new right is needed.
- **It needs no yes,** because only its owner sees it and it reads with their rights. A draft works the same way today. An agent can make one for a person only as a draft, as everywhere.
- **Wherever the view stands, its owner sees their own,** with "Yours" beside the title and a way to look at the one for all. **This sign is a must:** else two people talk about one number and mean two.
- **It never follows by itself.** If the view for all changes, its owner reads "The view for all changed on 3 December", with "Take it" and "Keep mine".
- **"Suggest it to all"** makes a draft from it, and that needs the yes as usual.
- **Rules, mandates, what goes out as files, and views in other views** always take the one for all. If the view is switched off, theirs is off too.

The same holds for what is set on one page, such as "below 600", without a file: a small note on the desk with the page, the view and the values.

It belongs after 3.5, because it needs the doors and the desk. It is no part of 3.3.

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

## Ten screens on paper

Task 1.1, written on 29 December 2026 before any code. Larkmoor Seeds and all that it has here are invented. Each screen says first what a company would ask for, in its words. It counts as whole only if the file answers all of that.

| # | Screen | Is it whole? | Needs from the kind | Needs a script |
| --- | --- | --- | --- | --- |
| 1 | What to order | Yes | Two formulas | No |
| 2 | A morning screen | Yes | Nothing | No |
| 3 | A sales pipeline | Yes, if people type the chance of each deal | A formula | No |
| 4 | Open invoices by month | Yes | A sum over payments, and a formula | No |
| 5 | A content calendar | Yes | Nothing | No |
| 6 | The state of all policies | Yes | Nothing | No |
| 7 | Workload by person | Yes, since a view goes one step to another page. Before that it was so in part | Nothing | No |
| 8 | A stock chart | **No.** It shows today, and not how the stock went | Nothing | No, a script could not do it either |
| 9 | Three numbers on a page | Yes | Nothing | No |
| 10 | A project page | Yes | Nothing | No |

**Eight of ten were whole without a script, one was so in part, and one cannot be made.** So the shape stays, and 1.2 did not stop us. The lead then added the step to another page, and with it 7 is whole too: nine of ten. Two things keep this honest:

- **Three of the eight lean on formulas and sums of the kind** (1, 3 and 4). Without them five are whole. So views alone would not have passed, and the two pieces belong in one release.
- **Whoever wrote the screens also made the words for them.** The real test is 5.1, where agents build the same ten from the sentences alone.

### What the screens asked for that was not in this design

| New | Why | Screens |
| --- | --- | --- |
| `{today}`, also `{today+30}` and `{today-14}` | "Late" and "soon" are in most of them | 2, 3, 4, 6, 7, 10 |
| `{me}`, whoever looks | A morning screen is another one for each person | 2 |
| `page.state`, `page.changed`, `page.changed_by` and `page.place`, which every page has | What waits for a yes, and what went quiet | 2, 3, 5, 6 |
| `any`, one level of "or" | Tables have it already | 6 |
| A setting without `start` | Until somebody sets it, its condition does not count: "all channels" | 5 |
| `most` on a look, never on a read | The first eight, and "12 more" below. A sum still counts all | 2, 8 |
| `mark` on bars and lines | A limit that one can see | None since 7 has the hours of each person |

### What is still missing

- **The value of another page in a formula.** A view has it now, and a formula reads only its own page, by a decision of its own. So in 3 people still type the chance of each deal.
- **Former values of a property.** The versions hold them, and no read gives them. This is all that 8 needs. Until then a company can keep a page for each count. There is a plan now: "How a value went over time".
- **A look for time from left to right,** with a beginning and an end. Nobody here asked for it, and a project will.

### What the review of the first code decided

- **What every page has goes before what people call so.** If somebody calls a property `title`, a view names it by its field or its id. It is never swapped, and a word that means two things is refused.
- **The kept words say whether they belong to a kind or to a place,** because both can be called `variety`. A word with a step keeps both ids and the kind at its end.
- **`{this}` alone works on any page.** `{this.Stock}` needs to know the kind of that page: `top_of` for a view on each page of a kind, or `on` for a view that people put on some pages by hand.
- **Both numbers of one picture have one unit,** also a limit in `mark`. A number that is written into the file has the unit of the other one.
- **Drawing has a guard of its own** against views in a circle or too deep. Checking is not enough, because a view that stands in this one can change later.
- **A row that nobody can judge is counted and named.** If a condition asks for a value that is unclear or out of sight, the row is not in the rows, and every result says how many were left out so.
- **A page that is out of sight and one that is not there get the same words.** Else the answer would tell that a hidden page exists.
- **In a past view, `{today}` is the day of that view.** "Late" as of 1 March is what was late on 1 March.

### What the reading and the sums must do with it

For 3.3, 3.5 and the sums that "kinds" builds:

- **One way to add up.** It gets the values of one property with its unit, and `count`, `sum`, `average`, `smallest` or `largest`. It answers with the exact result and with how many values were empty. `share` is worked out from two of its answers.
- **A property that is worked out must say that it is a number,** as every other one does with its type. Then a view needs to know nothing about formulas.
- **Before anything is worked out, `part_problem` is asked.** A read that takes the rows of a cut read is cut too, however few rows it keeps.
- **The yes names all that is asked for,** also what stands only in a condition or in the order. `fields` alone would leave out "Amount" of a view that shows who earns more than 5,000.
- **`core` names the place of a fault, and `crates/app` its line,** because only `app` may read TOML.

### 1. What to order

"Every variety that is below its own least amount, how much to order, what it costs, and for which supplier." On the kind stand `To order = if Stock < Least then Least * 2 - Stock else 0` and `Costs = To order * Price`.

```toml
view = 1
title = "What to order"

[read.low]
kind = "variety"
only = [{ property = "To order", test = "over", value = 0 }]
sort = { property = "Supplier" }
fields = ["title", "Stock", "Least", "To order", "Supplier", "Costs"]

[work.count]
of = "low"
how = "count"

[work.costs]
of = "low"
how = "sum"
field = "Costs"

[work.by_supplier]
of = "low"
how = "sum"
field = "Costs"
by = "Supplier"

[[show]]
look = "columns"
  [[show.in]]
  look = "number"
  value = "{count}"
  label = "to order"
  [[show.in]]
  look = "number"
  value = "{costs}"
  label = "in all"

[[show]]
look = "bars"
rows = "by_supplier"
label = "For each supplier"

[[show]]
look = "table"
rows = "low"
```

### 2. A morning screen

"What I have to do today, what waits for a yes, whom I meet, what changed since yesterday, and what runs out."

```toml
view = 1
title = "Good morning"

[read.mine]
from = "tasks"
only = [
  { property = "who", test = "is", value = "{me}" },
  { property = "state", test = "is_not", value = "done" },
  { property = "state", test = "is_not", value = "dropped" },
  { property = "until", test = "under", value = "{today+1}" },
]
sort = { property = "until" }
fields = ["title", "until", "page"]

[read.waits]
below = "/"
only = [{ property = "page.state", test = "is", value = "waits" }]
sort = { property = "page.changed" }
fields = ["title", "page.changed_by", "page.changed"]

[read.meetings]
kind = "meeting"
only = [{ property = "When", test = "is", value = "{today}" }]
fields = ["title", "Who was there", "About"]

[read.news]
from = "journal"
only = [{ property = "when", test = "over", value = "{today-2}" }]
sort = { property = "when", down = true }
fields = ["when", "who", "what", "page"]

[[show]]
look = "columns"
  [[show.in]]
  look = "list"
  rows = "mine"
  label = "To do today"
  [[show.in]]
  look = "list"
  rows = "waits"
  label = "Waits for a yes"
  most = 8

[[show]]
look = "list"
rows = "meetings"
label = "Today you meet"

[[show]]
look = "list"
rows = "news"
label = "Since yesterday"
most = 8

[[show]]
look = "view"
view = "what-to-order"
```

### 3. A sales pipeline

"All open deals by stage, what each stage is worth, what we can expect, and which deals nobody touched for two weeks." On the kind stands `Likely = Value * Chance / 100`.

```toml
view = 1
title = "Deals"

[can_set.days]
type = "number"
start = 14
label = "Quiet for how many days"

[read.deals]
kind = "deal"
only = [
  { property = "Stage", test = "is_not", value = "Won" },
  { property = "Stage", test = "is_not", value = "Lost" },
]
sort = { property = "Value", down = true }
fields = ["title", "Customer", "Stage", "Value", "Likely", "Who"]

[read.quiet]
read = "deals"
only = [{ property = "page.changed", test = "under", value = "{today-days}" }]
fields = ["title", "Who", "page.changed"]

[work.worth]
of = "deals"
how = "sum"
field = "Value"
by = "Stage"

[work.expected]
of = "deals"
how = "sum"
field = "Likely"

[[show]]
look = "columns"
  [[show.in]]
  look = "number"
  value = "{expected}"
  label = "we can expect"
  [[show.in]]
  look = "bars"
  rows = "worth"
  label = "In each stage"

[[show]]
look = "board"
rows = "deals"
by = "Stage"
fields = ["title", "Customer", "Value", "Who"]

[[show]]
look = "table"
rows = "quiet"
label = "Nobody touched these for {days} days"
```

### 4. Open invoices by month

"What is still owed to us in each month, how much of it is late, and by whom." On the kind stand `Paid`, the sum of the payments that lead to it, and `Open = Amount - Paid`.

```toml
view = 1
title = "Open invoices"

[read.owed]
kind = "invoice"
only = [{ property = "Open", test = "over", value = 0 }]
sort = { property = "Due" }
fields = ["title", "Due", "Open"]

[read.late]
read = "owed"
only = [{ property = "Due", test = "under", value = "{today}" }]
fields = ["title", "Customer", "Due", "Open"]

[work.months]
of = "owed"
how = "sum"
field = "Open"
by = "Due"
each = "month"

[work.all]
of = "owed"
how = "sum"
field = "Open"

[work.late_sum]
of = "late"
how = "sum"
field = "Open"

[work.who_is_late]
of = "late"
how = "sum"
field = "Open"
by = "Customer"

[[show]]
look = "columns"
  [[show.in]]
  look = "number"
  value = "{all}"
  label = "open"
  [[show.in]]
  look = "number"
  value = "{late_sum}"
  label = "of it late"

[[show]]
look = "bars"
rows = "months"
label = "By the month in which they are due"

[[show]]
look = "bars"
rows = "who_is_late"
label = "Who is late"

[[show]]
look = "table"
rows = "late"
```

### 5. A content calendar

"What we publish on which day, for one channel or all, what has no day yet, and what still waits for a yes."

```toml
view = 1
title = "What we publish"

[can_set.channel]
type = "choice"
choices = ["Newsletter", "Shop", "Fair"]
label = "Channel"

[read.posts]
kind = "post"
only = [{ property = "Channel", test = "is", value = "{channel}" }]
sort = { property = "On" }
fields = ["title", "On", "Channel", "Who"]

[read.no_day]
read = "posts"
only = [{ property = "On", test = "empty" }]
fields = ["title", "Channel", "Who"]

[read.waits]
read = "posts"
only = [{ property = "page.state", test = "is", value = "waits" }]
fields = ["title"]

[work.waiting]
of = "waits"
how = "count"

[[show]]
look = "calendar"
rows = "posts"
by = "On"
fields = ["title", "Channel", "Who"]

[[show]]
look = "columns"
  [[show.in]]
  look = "list"
  rows = "no_day"
  label = "Without a day"
  [[show.in]]
  look = "number"
  value = "{waiting}"
  label = "wait for a yes"
```

### 6. The state of all policies

"How many of our policies hold, which wait for a yes, who looks after each, and which must be looked at again soon." The company gave the kind two properties: `Looks after it` and `Look again`.

```toml
view = 1
title = "Our policies"

[read.all]
kind = "policy"
sort = { property = "Look again" }
fields = ["title", "page.state", "Looks after it", "Look again", "page.changed"]

[read.good]
read = "all"
only = [{ property = "page.state", test = "is", value = "approved" }]
fields = ["title"]

[read.look]
read = "all"
only = [{ any = [
  { property = "Look again", test = "under", value = "{today+30}" },
  { property = "Look again", test = "empty" },
  { property = "Looks after it", test = "empty" },
] }]
fields = ["title", "Looks after it", "Look again"]

[work.count]
of = "all"
how = "count"

[work.hold]
of = "good"
how = "count"

[[show]]
look = "progress"
value = "{hold}"
of = "{count}"
label = "have a yes"

[[show]]
look = "table"
rows = "look"
label = "Look at these"

[[show]]
look = "table"
rows = "all"
label = "All"
```

### 7. Workload by person

"Who has more to do in the next week than they have hours for?" A Person has "Hours a week". The left picture shows what each has to do, and the right one what each has time for. They stand beside each other and not in one bar.

```toml
view = 1
title = "Who has how much to do"

[can_set.days]
type = "number"
start = 7
label = "For how many days"

[read.jobs]
kind = "job"
only = [
  { property = "State", test = "is_not", value = "Done" },
  { property = "Until", test = "under", value = "{today+days}" },
]
sort = { property = "Until" }
fields = ["title", "Who", "Hours", "Until", "Who.Hours a week"]

[read.nobody]
read = "jobs"
only = [{ property = "Who", test = "empty" }]
fields = ["title", "Hours", "Until"]

[work.load]
of = "jobs"
how = "sum"
field = "Hours"
by = "Who"

[work.time]
of = "jobs"
how = "largest"
field = "Who.Hours a week"
by = "Who"

[[show]]
look = "columns"

[[show.in]]
look = "bars"
rows = "load"
label = "Hours to do in the next {days} days"

[[show.in]]
look = "bars"
rows = "time"
label = "Hours that each has in a week"

[[show]]
look = "table"
rows = "nobody"
label = "Nobody does these"

[[show]]
look = "table"
rows = "jobs"
```

### 8. A stock chart

"How did our stock go this year?" **This cannot be made.** Stock is one value on each Variety, and no read gives what it was before. The file shows what we have now, which is another answer. The plan for such a read is in "How a value went over time".

```toml
view = 1
title = "What we have now"

[read.stock]
kind = "variety"
only = [{ property = "Stock", test = "filled" }]
sort = { property = "Stock", down = true }
fields = ["title", "Stock"]

[[show]]
look = "bars"
rows = "stock"
fields = ["Stock"]
most = 20
```

### 9. Three numbers on a page

"On each variety: what is left, how well it grows, and how much we got from all batches."

```toml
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

### 10. A project page

"How far it is, when it ends, what is late, who does what, and what we decided on the way."

```toml
view = 1
title = "Where it stands"
top_of = "project"

[read.jobs]
kind = "job"
only = [{ property = "Project", test = "is", value = "{this}" }]
sort = { property = "Until" }
fields = ["title", "State", "Who", "Until"]

[read.done]
read = "jobs"
only = [{ property = "State", test = "is", value = "Done" }]
fields = ["title"]

[read.late]
read = "jobs"
only = [
  { property = "State", test = "is_not", value = "Done" },
  { property = "Until", test = "under", value = "{today}" },
]
fields = ["title", "Who", "Until"]

[read.decided]
kind = "decision"
only = [{ property = "About", test = "is", value = "{this}" }]
sort = { property = "On", down = true }
fields = ["title", "On", "Who decided"]

[work.all]
of = "jobs"
how = "count"

[work.ready]
of = "done"
how = "count"

[[show]]
look = "columns"
  [[show.in]]
  look = "progress"
  value = "{ready}"
  of = "{all}"
  label = "done"
  [[show.in]]
  look = "number"
  value = "{this.Until}"
  label = "is the end"

[[show]]
look = "table"
rows = "late"
label = "Late"

[[show]]
look = "board"
rows = "jobs"
by = "State"

[[show]]
look = "list"
rows = "decided"
label = "What we decided"
```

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

- **A formula has** names, numbers, days, words in quotes, `yes` and `no`, `+ - * /`, brackets, `= != < <= > >=`, `and`, `or`, `not`, `if … then … else`, and `round`, `min`, `max`, `empty`, `hours`, `minutes`. No loops, no text magic. It always ends.
- **It is never written into the page.** It is worked out when it is asked for, and the index keeps a copy. So nothing old can be left standing, and no version is made by it.
- **An empty value is not zero.** If a part is missing, the result is empty and says what is missing.
- It may use another worked-out property, but never in a circle.
- A past view works it out from the values of that day.

The five companies below settled the rest.

### Five companies, written before the code

All are invented. The test `five_companies` in `crates/core/src/formula/tests.rs` works out each formula and each check here.

**1. A tea shop.** A Sale leads to a Product.

```toml
# types/product
[property.Sold]
from = { kind = "sale", through = "Product", how = "sum", field = "Count", only = [{ property = "State", test = "is", value = "Sent" }] }
[property.Left]
formula = "Delivered - Sold"
[property.Margin]
formula = "round((Price - Cost) / Price * 100, 1)"
unit = "%"

[[check]]
words = "The price is not below the cost."
holds = "Price >= Cost"
```

**2. An agency.** Hours and an Invoice lead to a Project.

```toml
# types/hours
[property.Amount]
formula = "Time * Rate"                 # h times EUR/h is EUR
# types/project
[property.Used]
from = { kind = "hours", through = "Project", how = "sum", field = "Amount" }
[property.Budget left]
formula = "Budget - Used"
# types/invoice
[property.Due]
formula = "Sent on + 30"

[[check]]                               # of an invoice
words = "Whoever asks for the money does not approve it."
holds = "Approved by != Asked by"
```

**3. A clinic desk.** A Visit leads to a Patient.

```toml
# types/visit
[property.Length]
formula = "minutes(Ends - Begins)"
# types/patient
[property.Last visit]
from = { kind = "visit", through = "Patient", how = "largest", field = "Begins", only = [{ property = "State", test = "is", value = "Took place" }] }
[property.Next check]
formula = "Last visit + Weeks between * 7"

[[check]]                               # of a visit
words = "A visit ends after it begins."
holds = "Ends > Begins"
[[check]]
words = "A visit that took place says who was the doctor."
holds = "State != \"Took place\" or not empty(Doctor)"
```

**4. A workshop for furniture.** A Part leads to an Order.

```toml
# types/part
[property.Cost]
formula = "Count * Price"
# types/order
[property.Parts]
from = { kind = "part", through = "Order", how = "sum", field = "Cost" }
[property.Total]
formula = "round((Parts + Work * Rate) * (100 + Tax) / 100, 2)"

[[check]]                               # of an order
words = "The day of delivery is not before the order."
holds = "Delivery >= Ordered"
```

**5. A small software team.** A Bug and an Outage lead to a Service.

```toml
# types/outage
[property.Lasted]
formula = "hours(Over - Began)"
# types/service
[property.Open bugs]
from = { kind = "bug", through = "Service", how = "count", only = [{ property = "State", test = "is_not", value = "Done" }] }
[property.Down]
from = { kind = "outage", through = "Service", how = "sum", field = "Lasted" }
[property.Health]
formula = "if Down > Promised or Open bugs > 10 then \"Look at it\" else \"Good\""

[[check]]                               # of a bug
words = "A bug that is done names the release."
holds = "State != \"Done\" or not empty(Release)"
```

### What changed because of them

| Needed by | The plan could not | Now |
| --- | --- | --- |
| Agency, clinic, workshop, software team | Reckon with days, though the first example of a check does | A day minus a day is a number of days, and a day plus a number is a day. With times it is exact to the minute, and `hours` and `minutes` turn it into a number of them |
| Shop, clinic, software team | Add up only some of the pages | `from` has `only`, with the conditions of a table |
| Clinic, software team | Say "if this, then that must be there" | Words in quotes, `=`, `and`, `or`, `not` and `empty(…)` |
| Agency | Ask that two people are not the same | `=` and `!=` also for people, see below |
| Agency, workshop | Say what a unit times a unit is | See below |

**No formula needs a script.** Each of the five has what it needs with these changes.

### What cannot be said, and what one does instead

| Cannot be said | Who would like it | Instead, and why |
| --- | --- | --- |
| A value of the page that this one leads to, such as `Product.Price` | Shop, agency, workshop | The price stands on the sale, as it was agreed. A price that is looked up would change every old invoice on the day of a new price list. If a team wants it for something that is no price, this is the first thing to add |
| Today, such as "late" | Agency, clinic, workshop | A view asks for the days before today, and a rule waits for a day. A value that changes at midnight, though nobody wrote, has no change that caused it, and the kept copy would be wrong |
| A check over other pages, such as "never sell more than there is" | Shop | A rule: "When Left falls below 0, make a task". Two people can sell at the same time, so a refusal would promise what it cannot hold |
| A sum over parts that have parts themselves | Workshop | A sum for each level. The property would use itself, and we refuse that as a circle |
| Holidays and working days, money of two countries | Clinic, agency | Not with a formula. A rate of exchange stands on the page, with its day |

### Numbers, units, and what is missing

- **Numbers are fractions of whole numbers,** so `1 / 3 * 3` is 1. Only what people read is rounded, to at most 10 places, and it says so. `round` goes away from zero at a half, as invoices do. A number with more than about 38 digits gives an empty value with the reason, and never a wrong one.
- **Before it is added to other pages, a value gets at most 18 places.** Thousands of fractions such as a margin have no common one that a program could hold. The sum says that it did so. Of 10,000 rows it can be wrong by at most 0.000000000000005, which is far behind the 10 places that people see. A value that ends within 18 places, such as every price, is added as it is.
- **`+`, `-`, comparing, `min`, `max` and the two sides of an `if` need the same unit.** A number written in the formula takes the unit of the other side. `*` and `/` work out the unit: h times EUR/h is EUR. `%` counts as no unit once it is multiplied or divided. Nothing is converted: g and kg are two units, and the answer names both.
- **The unit of the formula is the one that counts.** If the property has none, it takes that of the formula. If it has another, the formula is refused when it is written: a percent is no kg, and `Pieces * 12` is no weight before one of its properties is in g. Two exceptions, because nothing can be wrong there: a part of something, such as EUR by EUR, may be given in percent, and a formula of numbers alone may have any unit.
- **A sum over no pages is 0,** because nothing was sold. **A sum over pages of which none has a value is empty.** If some have none, the sum says how many have nothing and how many have something that cannot be read, and so does each value that is worked out from it. Smallest, largest and average of no pages are empty.
- **Times with a zone,** such as `2026-02-06T14:30:00Z`, are compared as moments. If only one of two says its zone, there is no answer, with this reason. The day of a time is the one that is written there.

### Two people on one side

| Approved by | Asked by | `=` | `!=` |
| --- | --- | --- | --- |
| Ana | Ben | no | yes |
| Ana | Ana | yes | no |
| Ana, Ben | Ben, Ana | yes | no |
| **Ana, Ben** | **Ana** | **no** | **no** |
| nobody | Ana | empty | empty |

- **`!=` means that nobody stands on both sides.** Else Ana could approve what she asked for, as long as Ben stands beside her.
- **`=` means exactly the same people.** So `not (Approved by = Asked by)` is something else than `!=`, and whoever wants two pairs of eyes writes `!=`.
- **With an empty side, or a word that is no person, there is no answer,** neither yes nor no. A check then refuses nothing, and never says that it holds. "Needed" on both properties closes that.

### Checks

- **A check with something missing refuses nothing.** Who wants the value to be there says so with "needed", or with `empty`.
- **A check names only what stands on its own page,** and no sum over other pages. Else a write to one page could break another.

### How it is stored

- **By ids.** A formula is written with the names that people see. Stored, each name is the id of its property in braces, as in `{p-1} * {p-2} / 100`, so it goes on after a new name. A name with a sign or a word of the formula in it stands in square brackets: `[Cost/h]`, `[Time and place]`.
- **With its kind and its unit.** A worked-out property says both, as every other one does. So a table, a view and a rule need to know nothing of formulas.
- **One function decides:** `settled` in `crates/core` gets the kind and all others as they will stand, and gives what to store, or one sentence that says what cannot be. It finds circles through other pages too, such as a Total that adds up the Total of the pages below it.
- **A change that another kind cannot follow is refused.** Whoever turns Weight from g into kg changes the sum of it in the same write.
- **In a format of its own.** A program of 0.2 would let people write such a value by hand, so it says "update" instead. Kinds without any stay readable for it.
- **What stood in a page before its property got a formula** stays there, and never counts.

### A yes for a check

- **An agent may add a check, and it waits for a yes,** as a rule does. Else an agent could keep a team from writing. Only a person changes one or takes it away.
- **The yes stands beside those of the rules,** in the marks of the kind under `check:` and the id. A sentence with such an id gets no yes, or a yes to a harmless sentence could count for a check.
- **It stays when that person may no longer approve.** That differs from a rule and a mandate, and here is why. Those two act: they make tasks, or let a change count, with the right of whoever said yes. Without that right nothing may happen in their name. A check does nothing and lets nobody do more. It only refuses, so it gives no right that could be lost. If it stopped, a kind would lose its order because somebody left the team, and nobody would see it. Another person who may approve can take it away.
- **A yes goes along when its kind gets another address,** for rules and for checks. A new kind at the old address has none.
- **Whoever writes a kind past the app** must write it as it is stored, with ids, type and unit. The answer says how. Nothing is rewritten in silence. The app does that for people.
- **A kind that was wrong before can still be changed,** for example if the kind that it adds up is gone. Only its formulas, sums and checks must then stay as they were.
- **Two people can each change one kind at the same moment** and so make a circle that neither write shows. So the reckoning itself must end in a circle too, and say so.
- **The yes ends** when the check says something else, or when a property that it asks does: another formula, unit, field or kind, also two steps away.
- **Whoever moves a visit to an earlier day** changes the beginning first, and to a later day the end first, or both in one write. The value of before stays if not, as the scenario wants it. The app can later save both at once.

Rejected: writing the result into every page, as a trigger would. A page would get a version that nobody wrote, and for a moment it would be wrong.

## Each only once

**Only on paper. No task builds this yet.** The number of an invoice should stand on one invoice only. Today `only_one` gives a hint and refuses nothing. In a folder it stays a hint. In a kind it would refuse, from a person's yes on, as a check does.

**Which page has a number.** A page that stands in its place has the one of its newest version, and until the next yes also the one of its approved version. Else somebody could take INV-7 while a change of it to INV-8 still waits, and a refusal of that change would give two pages with INV-7. Numbers are compared as numbers, so 7 and 7.0 are one, and words as they are. An empty value takes nothing.

| Case | What happens |
| --- | --- |
| **Two people write INV-7 at the same moment** | The first one that is stored has it. The second is refused, nothing of that write is stored, and what they wrote stays in the form. The answer names the other page |
| **One write brings the same number twice** | All of it is refused |
| **A draft or a suggestion waits** | It takes no number, or an agent could block them all. It gets a hint if the number is taken. The yes asks again and takes it in the same commit. Of two that wait with INV-7, the second yes is refused with the name of the first page, and the draft goes on waiting |
| **A page goes into the trash** | Its number is free |
| **It comes back, and the number is taken** | It stays in the trash. The answer names the other page. A person gives that one another number, or this one in the same step as it comes back |
| **An older version is put back** | It is asked like any other write |
| **Pages had the same number before the rule** | They stay, and the kind lists them. Only a write that brings or changes the number is refused |

### A page that the writer may not see

**A write is refused only because of a page that the writer may see.** If only a closed page has the number, the write is stored as if there were none. Any other answer tells of the page, also "choose another number" without a name: whoever tries INV-1 to INV-999 would then know each closed invoice.

- **So with closed places the promise is smaller:** nobody finds two pages with one number among those that they may see *and* could have seen when they wrote. Two pages can have one number across a wall.
- **Whoever may see both is told,** in Today and on both pages. If nobody may, nobody is told. The writer hears nothing, now or later, for that would tell them too.
- **The setting says this always,** not only if there are closed pages: "Pages in places that a writer cannot open are not compared." Who needs a number without a gap or a double keeps all invoices where everybody who writes one can read them.
- **The way there tells nothing either:** the same reads are done in both cases, the key of a conflict inside never goes out, and no log for the writer names it.
- **A yes goes by the same rule,** with the rights of whoever gives it. A mandate has those of whoever gave the mandate, and its answer to an agent names no page that the agent may not see.

### How two at one moment are kept apart

Two new pages have two addresses, so the versions that their authors saw do not clash. The index follows later, so it cannot decide.

- **Each number that is taken has a small fact of its own,** at an address made from the kind, the property and the value. It holds the ids of the pages that have it. The commit that writes the page writes this fact too, and says which version of it was seen. The store lets one of two such commits through, as it does for a page today. So this works over every storage, without a new call in the store.
- **On a conflict the server reads again and decides again.** Only then it refuses, or stores a second id there if the first page is closed to the writer.
- **A number that is given up** gets a version without that page. Nothing is deleted.
- **Only the server reads these facts.** Their addresses can be guessed from a number, so no list, search, export or error may have them.
- **They can be made again from the pages,** if a program wrote past them.

Rejected: a lock in the server, because two programs can use one store. Rejected: a rule in the store, because it knows no kinds. Rejected: one fact for all numbers of a kind, because then all writes of invoices wait for each other.

**Not decided, and for the owner:** whether a double across a wall is acceptable. The other way is to refuse and so tell that the number is taken, as most databases do. A number that Factkeep gives itself is another feature, and its gaps tell of closed pages too.

## Rights

- **The reader's rights, always.** Each read goes through the same gate as a page. The view has no rights, nor does whoever made it.
- **What is hidden is not counted.** The view says "of what you may see" if the reader has no right to a whole place that it names. It gives no number of what is hidden.
- **A worked-out value follows the same rule,** so Kept can differ between two people. A rule or a mandate that uses it takes the rights of whoever gave the yes.
- **An answer that is kept** is kept for one set of rights, and is dropped when a page in it or a right changes.
- **Views ask one function for the worked-out values of a kind:** it takes the reader, the kind and the pages, and gives each value by the id of its property, with its unit, what was left out and whether it was rounded. The pages below a sum are filtered for that reader first, and only then counted. That holds for each step of a sum of sums, so a sum never takes the kept answer of another reader.
- **This function alone can keep the counts clean.** `Worked` carries what was left out, whether it was rounded and why there is no value, and a view passes all of it on. The core sees only finished values, so it cannot notice that a hidden page is among them. For the same reason a link to a hidden page gives the same words as one that leads nowhere.
- **The index keeps only what stands on one page,** and sums in it only beside the set of rights that they were made for. The key of a kept answer has the whole set in it, so a reader with other rights cannot meet it. If the rights of a reader are not known, nothing kept is used.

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

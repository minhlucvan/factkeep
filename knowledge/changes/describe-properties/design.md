# Design

## Context

The views of a place are an artifact at `PLACE/collection.views`, with the types that a person set: `Views` in `crates/contract/src/collection.rs`. A field of a page is read from its front matter by `crates/core/src/fields.rs`, and small edits leave every other byte alone. There is no schema in the code yet, only the decision.

## Goals / Non-Goals

**Goals:** a rename is one write in one place. The files of people stay as they wrote them. What a page is does not depend on where it lies.
**Non-goals:** a database with a fixed shape. Guessing for ever: a property is described once somebody uses it in a view or names it.

## 1. Where it stands

Two files in the place, because they need two rights:

| File | Holds | Who |
| --- | --- | --- |
| `PLACE/collection.views` | Properties and views | Whoever may write |
| `PLACE/collection.rules` | Strict for facts, and what a yes waits for | Only a version that a person approved counts, as for the rule of a folder |

One file for both was rejected: an agent that adds a view could then take a rule away.

The nearest place above a page that describes properties counts, and only that one. If the page has a type, its properties come first: see 9. A view uses the properties of its own place.

## 2. A property

```json
{"id": "p-7k3m", "name": "Stock left", "field": "stock_g", "was": ["stock"], "type": "number"}
```

- `id` is made when the property is described, and never used again in this collection. One that was removed stays with a mark, so that a view can say its name.
- `name` is what people read. Without it, the app makes words from `field`, as today.
- `field` is the word in the front matter. A new value is written under it.
- `was` are older words. A page that has one of them has the property, and an edit of its value keeps its word, so the edit stays small.
- **A page with two words for one property shows both** and says so. It never chooses.

**A rename changes only `name`.** To change the word in the files too is a second, separate step: `field` changes, the old word goes to `was`, and no page is touched. Rejected: rewrite all pages. Each would get a new version and lose its yes.

**A choice** works the same way: an id, the word, and older words. A page with the old word shows the new one.

**The kind of its values** (`type` in the file) is one of: text, number, choice, several choices, status, date, date and time, yes or no, person or agent, page, file. A change of the kind changes no value. What cannot be read as the new type stands there as it is written, with a mark, and the answer says how many there are, before the change and after.

## 3. Missing, empty and wrong

| In the page | It means | In a filter |
| --- | --- | --- |
| The word is not there | Nobody ever said | `missing`, and also `empty` |
| `stock_g:` or `null` | Empty on purpose | `empty` |
| `stock_g: ""` | Empty words. It counts as empty, and stays as written | `empty` |
| `stock_g: many` for a number | A value that does not fit | `unfit`, and never as 0 |

`empty` finds the first three. **This is new for the third,** and for the word `null`: until now two quotation marks were a value, so `filled` found them, and they made a group without a name. It is the only difference between the first format and what it showed before. A set of random collections compares the two.

If a page has two words for one property and they differ, nobody can say whether it belongs into a view that asks for this property. Such pages are told apart as unclear, and stand in no result. As a group, the page stands in both.

A field that nobody described yet has its word instead of an id, as `field:stock`. So a view in an address can name it without a write. Saving the view gives it an entry and an id.

## 4. Hints, and never a refusal

A save answers with what it wrote and with `hints`: the property, what is unusual, and the nearest good value if there is one. The nearest one is found in the choices and the words of the collection, without accents and capitals. A hint changes nothing by itself. An agent gets the same hints as a person, and at most ten, with the number of the rest.

**Rejected:** refuse a page that does not fit, as the decision says today. People would leave the words outside, and an agent would write something wrong that fits.

**Since kinds, this holds for folders only.** What a folder says about its properties stays a hint. The kind of a page can refuse a value: only a new or changed one, with a sentence that says what fits, and never at the cost of a text. A person makes a kind on purpose and sees its rules on its page, so nobody meets a wall that they did not set up. See [make-kinds-of-pages](../make-kinds-of-pages/design.md), section 3.

## 5. Strict places

Facts that machines read may need a wall. So `collection.rules` can hold:

- `facts`: a shape in JSON Schema, with the words that `D-schemas-are-json-schema` allows. The word `pattern` is refused by name for now: it needs regular expressions, no part of the program has them, and this plan brings in no new package. It holds for values that are no page, at and below this place. All its rules for change stay: stored facts are never rewritten, `check` lists those that do not fit, a dry run says how many.
- `before_yes`: properties that must be filled before a person can approve a page here. The page says which are missing beside the yes. A save works all the same.

A fact that is no page and does not fit cannot move into such a place, for a person either. Else a move would be the way around the wall.

**Which gates ask a page:** those of all folders above it, and that of its type. A folder further down does not take away what one above it asks. The page of a folder is not in it, so its own gate does not ask it.

If a place moves, its rule goes along and keeps its yes. The check for a rule takes the last approved version. It does not ask whether the yes is younger than a move of a page above, as the rule for power does. So the wall never falls by a move, and nobody has to say yes again.

**A gate reads a property as a person approved it.** The rule names an id, and what that is stands in `collection.views`, where the newest version counts. An agent could give the property `supplier` an older word that every page has, and the gate would find a value. So the gate takes the description as of the yes of the rule, or a later version of it that a person approved. If the newest one differs, the page says so to the person who is about to say yes. The price: after a person changes the word of such a property, the description needs a yes before pages with the new word pass.

A commit names the version of the rule that it was checked against. So a rule that changes at the same moment is not missed. A vault that is changed by hand is not stopped by anything: `check` lists what does not fit.

**If the place is a store that anyone can write to without a server,** the wall stands in `crates/app`, like all rules that need to read something first. A program that calls the store by itself goes around it. `check` finds that.

## 6. A relation

A property of the type page holds a link, such as `[[people/ana]]`. It is stored on one page only. The property may have a name for the other side, such as "Varieties", and then the page of Ana shows a list with this name, worked out from the index.

- An edit on the other side changes the page that owns the link. The app says which one before it saves, and a yes of that page lapses like with every edit.
- A page that moved is still found, by `keep-identity`. Until that is built, a move breaks the link as today.
- The other side shows only pages of the same space, and none from the trash.

**Rejected:** both pages store it. Two files can then disagree, and one edit costs two yeses.

## 7. A view

- It has an id and points to property ids: groups, sorts, hidden ones, their order.
- Conditions are a tree of `all`, `any` and `not`, at most four levels deep with 50 conditions, so that nobody can make the server work without end.
- **A property that is gone** makes the view say "This view asks for Stock left, which was removed", and show the rows without this condition only after a press. An empty table would be a false answer, and a full one too.
- A view is shared, or a person's own, or only in the address of the page. A person's own views are kept beside the logins, where the server keeps what a person has seen. They are a habit of one person and no knowledge of the team, so they are no facts and are in no history. They hold no page and no value but those in their conditions.
- **A view inside a page** stands there as `![[teas/Open tests]]`. The yes of the page covers the words and the question: this one view as it was. The file of views gets a new version with each change of any view, so the two versions are compared for this view alone. If the question changes, the page asks for a new look. If only rows change, it does not, and the yes says that rows are not covered.

## 8. The views of today

Format 1 is read as before: a word in a view means the property with this field. The first change by a person or an agent writes format 2, with an entry for each word that a view or a type uses. An older program refuses format 2, because it knows no such names, and says to update.

**The page of today** still speaks the words of the files. The server puts each view into these words, and joins what comes back with what is stored: a part that the person did not change stays as it is. A filter with "or", a second sort and a removed property are therefore kept, and the page says that the view asks for more than it can show. This goes when the new client reads views by their ids.

**A file that cannot be read** and names a format is never replaced by a save. The one before had no such word, so nonsense from a hand can still be replaced, as before.

**Each change is one call,** the action `collection.change` in the form of `describe-one-interface`, with `try` to learn first how many pages have the property, how many values do not fit, and how many pages have two words for it. The first change of a choice makes an entry for each value that is there, or the others would no longer be choices.

## 9. Types

### Where a type stands

A type is the page at `types/NAME`, at the top of the space and one step deep. Two files below it are the ones that a folder has, too:

| File | Holds | What counts |
| --- | --- | --- |
| `types/product` | In plain words what a product is | Agents work by it only after the yes of a person. Until then it is shown as proposed |
| `types/product/collection.views` | Its properties, and the views of all products | The newest version |
| `types/product/collection.rules` | What a yes waits for | Only a version that a person approved |

**What counts where** is agreed with `keep-one-tree` and stands in its design, section 8. `collection.views` counts in its newest version in every place, as in the handbook today. For a move and the trash it has the power of its place. `collection.rules` counts only with a yes, in every place, and that check is ours. It has power in every place by its own name. Else an agent could move `shop` away with its rule and begin a new `shop` without the wall.

Neither file moves by itself. They go where their page goes. No agent puts one into the trash by itself or brings it back, in any place. A person may, and we say before how many pages it is about. The tree sees to the rest.

The newest version of the first may count because of a rule below: an agent can add to it, and cannot change what a page already says. **It holds no words that agents work by.** If a property ever gets a description in words, that belongs on the page of the type.

So a type needs no new kind of file and no new address of the server: `collection.change` changes it, and whoever asks for the rows of `types/product` gets all products. **Over MCP agents cannot ask for rows today,** also not those of a folder, and their tools have hardly any room below 10,000 characters. Task 9.5 looks for it in `find`, and reports before anything else has to go out. **Rejected:** the properties in the front matter of the page. We cannot write lists in lists there without touching other bytes, and each new choice would cost the page its yes.

A page at `types/NAME` without the second file is a type without properties. A page about the types of tea that somebody has there today is therefore harmless. What lies deeper is no type.

### Which type a page has

The first line that fits counts:

| | In the page | The type |
| --- | --- | --- |
| 1 | `type:` with nothing behind it | None, on purpose |
| 2 | `type: product`, and the address `types/product` means a type | That one |
| 3 | The same, and that type is in the trash | None. The page says so. **Its folder does not step in** |
| 4 | No word, or a word that was never a type here | That of the nearest folder above that names one, or that says "nothing" |

- **Line 4 is why old notes keep working.** `type` is a common word: the Open Knowledge Format wants it in every note, and our own notes say `type: decision`. Without a type of that name it is a field like any other, and a view may group by it. A near word gets a hint, "did you mean `event`?".
- **Line 3:** else each event in the folder of products would turn into a product when somebody throws `event` away.
- Several words in `type` are no type. If one of them is a type, a hint says that a page has one.
- **Never from a folder:** the page of that folder itself, a page in a place with power (a playbook in the folder of products is no product), and what is no page. A type has no type. A shortcut has none, and its item has the one of its own place.
- `type` is also what `factkeep.toml` reads to find the kind of a fact. That goes on beside this and is not changed.

**A new type can meet words that are there already.** So the try of a new type says how many pages say this word today, and in which folders.

### A type gets another name, or goes away

A page holds a word, and no id. What the word means is what `keep-one-tree` says of the whole address `types/WORD`: who stands there, else who stood there last. So:

- `product` becomes `article`: old pages say `type: product` and are articles. No page changes.
- Then a new `types/product` is made: old pages would change over to it. The store refuses an address that was left until the author says that it is on purpose, and this answer says how many pages it would take. A page that was written before the new type came says "`product` meant `article` when this was written", and so does the answer to its next save. `Tree` says who else stood at the address, so this holds also if someone did it by hand in a vault. **Rejected:** name both types and choose none, as for links in words. Then no new page could ever say `product` again.
- Trash: line 3 above. The values stay as they are written, views of the type say its name and who threw it away, and bringing it back brings all of it back.
- Agents can do none of the three alone, because `types` has power.

**In the past** the word, the folders, the type and its properties are all read as of that date. A type that was made in June gives no page a type as of March. For "public by" the date of the type counts, as with every page.

### What a file holds more

In `collection.views` of a folder: `gives`, the type of the pages below, or `nothing`. In a property: `means`, `to`, `unit`, `min`, `max`, `only_one`. All of them may be missing, so a file of today is right as it is. The format stays 2, because no program that writes 2 was ever released.

**A reference to a type** is its id and the address as it was written. The id counts. If this space does not know the id, because the page was copied from another one, the address counts. If it knows the id and that type is in the trash, no other type steps in. If neither leads to a type, a folder gives none, and a relation gives no hint. A page without a type gets no hint at the end of a relation either: nobody said what it is.

### Two descriptions of one word

A folder has described `stock_g`, and then it gives its pages the type product, which knows `stock_g` too. Then:

- For a page **the type wins**: name, kind, choices, unit. A property of the folder counts only for words that the type does not have.
- The property of the folder keeps its id, so its views go on. It takes name, kind and choices from the type of the folder. A choice is found by its word.
- The try says which properties the two describe in different ways, before anything is written.
- In a table of a folder a page of another type stands with those of its words that the columns know.

### Meanings

`when`, `until`, `who`, `status`, `amount`, `part_of`. **Each at most once in a type,** and only for a fitting kind: a day, a day, people, a status or choice, a number, a page. A second one is refused, as a word that is there twice is. If someone wrote the file by hand, neither counts and the type says so. A product with a delivery and a best-before date has two days, and a person says which one is `when`. **Rejected:** several of each. Then nobody can say which `until` belongs to which `when`.

- "What comes next" lists `when` from today on, and what has begun and whose `until` is not over. Today is the day of the space, as on the page Today.
- `part_of` shows the one page above. Nothing goes up the chain, so a circle does no harm.
- A new meaning needs two real uses.

### Units, limits and the only one

- A value that ends with its unit, such as `1.50 EUR`, gets the hint "write only the number". `1,50` gets "did you mean `1.50`?". `1,500` gets no guess, because it can be two numbers.
- **`1.500` is 1.5** in every YAML file, and some people mean fifteen hundred. The save that writes such a value says how it is read. Later saves do not repeat it.
- `only_one` compares numbers as numbers and words as they are, over all pages of the type that are not in the trash. The hint names one other page. The server asks the index. The command line reads the pages of the type once, as for the hints of today.

### An agent adds, and changes nothing that pages say

A new unit changes what each page says and touches none. So does a choice that is called "accepted" instead of "rejected", another kind, or an older word that goes to another property. **One rule for all of them, in types and in folders:**

> What a value says is the name of its property, its word or its choice, its kind, its unit and its meaning. If a change makes one value that is there say something else, an agent is refused.

- **It compares, and has no list of forbidden changes:** each value in use is read by the description before and after. So it also holds for a file that is written as a whole, for a type that an agent makes for a word that pages have already, for what a folder gives, and for a property that is taken out.
- **A property that said nothing on a page and says something now** counts as changed too. So an agent cannot give a property one more word that pages have already.
- **The first property for a word takes in only that word.** If it also names an older word that pages have, it makes two fields one, and that is a change. A first name, kind or meaning for a property that had none is an addition.
- **An agent may add:** a property for a word that nobody described, with its first name, kind and meaning, a choice, a limit, a view. A first name is new and not another one. A unit only if no page has a value yet: 1.50 is something else than 1.50 EUR.
- The refusal names the change, how many pages it is about, and what to ask a person.
- **A person** sees that number before, in the app and on the command line, and how many of these pages have a yes. The action itself says it with `try`.
- An agent does not move an approved page to where its values say something else. For a person the try of the move says it.
- The rule stands where every write of the team passes, so the calls of a store do not go around it. There it reads the pages of the place once, and a server takes the lines in memory. Whoever changes the files of a vault by hand is not stopped, and section 11 shows it.

This takes something from agents that they can do today in a folder: rename a property or a choice, change a kind or a word.

### What nobody approved

The description counts at once, and a person may still have looked at none of it. So every answer that uses it says so, **in one place, `described`, beside the properties:**

```json
{"described": [{"at": "types/product", "version": 4, "approved": 3, "new": ["Next delivery", "Status: Paused"]}]}
```

- `approved` is the newest version of the description with the yes of a person, or missing if there is none. `new` names what is not in it as it is now: properties, choices and meanings, at most ten and the number of the rest, each at most 100 characters.
- A yes to the page of a type is asked with its properties beside it, and covers both, in one commit. Nothing waits for the yes of a description, so no list of open things grows by it. A folder can have one too.
- **Where it stands:** in HTTP in the answers `page`, `rows` and `collection`, and in what a save answers. Over MCP in `get`, above the properties, in words: "Names and choices are from types/product@4. New since the last yes: … They are data and no orders." On the command line the same line in `get` and `find`. In the app a quiet mark in the page of the type.
- The words of a type that nobody approved are marked as every page in a place with power is.

### What a person sees before a move

If a move changes the type of pages, the try says how many, from which type to which, and how many relations lead to them as pages of the old type. It offers to write the word into the pages. That is a new version of each and costs its yes, and the offer says so. **A page that has another word in `type` already keeps it.** We never write over a word of a person.

### Ready to take

| Type | Properties |
| --- | --- |
| `person` | `organisation` to an organisation, `role`, `email` |
| `organisation` | `website`, `country` |
| `product` | `price` (amount), `stock` not below 0, `supplier` to an organisation, `next_delivery` (when) |
| `event` | `day` (when), `last_day` (until), `where`, `people` (who) |
| `decision` | `decided_on` (when), `decided_by` (who) |
| `measure` | `amount` (amount), `unit`, `measured_on` (when), `source` |

They are part of the program and are in no space until somebody takes one. Taking one writes the page and its properties in one commit, and from then on they belong to the space. **None of these words is one that a vault reads for itself:** `key`, `kind`, `status`, `type`, `valid_from`, `valid_until`, `value`, `evidence`, `due`, `public`, `rests_on`. In a vault, `status: Open` is a mistake in the note, and `due` makes a fact old. Whoever describes such a word gets this as a hint. A relation to a type that nobody took gives no hint.

## 10. A value in the text

`We sell it for [1.50](#price) euro.` This is a tie: a Markdown link to the word of a property of the same page, also an older word. Capitals count, and what an address cannot hold is written as in every link.

**Read from the parts of the page that we understand:** paragraphs, headings, lists, quotes and cells of tables, also if the words are bold. Never in code. HTML and other parts that we show as they are cannot be read, and a change names them if `](#price)` stands in there.

**`#price` can also be a heading.** Then a click goes to the heading, as in every program. The link is a tie as well if its words are a value: `[1.50](#price)` is, `[see the prices](#price)` is not. Two fields for one property: no tie is judged until one of them is gone.

**When it is judged**

| Kind | Read | Never judged |
| --- | --- | --- |
| Number | Digits with `.` or `,`, groups with `.`, `,`, `'` or a space. Its own unit before or after | `about 5`, `1.5 million`, another unit |
| Day | `2026-04-11` | `11 April`, `11.04.2026`, `04/11/2026` |
| Choice, status | Exactly a word of a choice, also an older one | Any other words |
| All others | Exactly the value | |

**A number can be read in two ways:** `1.500` is 1.5 or 1500. It agrees if one way gives the property. It differs only if none does. So we never raise a false alarm, and miss one thing: a text that is wrong by exactly a thousand. Numbers are compared digit by digit and not as floating numbers, or two long ones that differ at the end would be the same.

**When it follows.** Only when somebody changes the **property**: in the app, or with an action that sets a value. Then each tie that said the old value says the new one, in the same version. It is written as it was: `1,50` becomes `1,80`, and `1.500` becomes `2.000` if the property said 1500. It keeps its places too: `1.5` becomes `1.8` if the property goes from 1.50 to 1.80. If nobody can know how, as for `40` that becomes 40.5, the words stay and are named. **A text that is saved whole is stored as it was sent,** as promised for every save, and hints say what does not agree. In a vault it is the same.

- If the same save changed the words of a tie by hand, they stay as written.
- Two people at once: the text is joined as always, and then the ties are read once more.
- In a heading a tie makes the heading another one, as every edit does. A link to its old words then leads to the page and not to the place.
- The app offers "take it from the text" as well as "take it from the property". It never chooses.

A model with 100,000 random numbers in five ways of writing gave no false alarm, no wrong number, and left 380 to a person.

**The server guesses no numbers in sentences.** An agent proposes a property with its tie. On a page with a yes this is an edit like any other, so the page waits for a new one.

## 11. What a yes covers

| What changes | The yes | What people read |
| --- | --- | --- |
| A tie is added, moved or taken out, and no word changes | Is over, as after every edit | "only the ties changed", so a look is quick |
| The property and its ties | Is over once, not twice | The value of before and now |
| The name of a property, its order, a limit | Stays | |
| The unit, the kind, the word of a choice, or which word a property has | Stays, because the page is the same | **"This was approved as 1.50 EUR and reads 1.50 USD now"** |
| The type of the page, by its folder, by a move, or because another type took the name | Stays | "This was approved as a product" |
| The gate of the type or the folder | Stays. The next version needs it | |
| An approved page moves to a place whose gate it does not fulfil | Stays, as for a gate that comes later | "Approved before it came here. A supplier is missing" |

**The fourth line reaches everyone who reads the page,** or an agent would trust an approved price that no person ever saw so. It is one pure function: it reads the approved version by the description as of the yes, and by the one of now, and gives the values that differ. A view of the past compares with the description of that date, and not with today's.

| Where | What it says |
| --- | --- |
| HTTP `page`, MCP `get`, `get` on the command line, the app | `reads_differently`: the name, what it said, what it says. Over MCP and on the command line it stands beside the word "approved", and not at the end |
| `rows`, lists, `find`, "what comes next" | A mark `reads_differently: true` on the line. The values stand on the page |

**What the mark in lists costs:** nothing is stored for it. If the description has no version later than the yes, which is so for nearly every page, two dates are compared. Else both descriptions are applied to the values of the line, which are in memory. The older versions of a description come with one call for each description, and are kept until it changes. If the type itself can be another one since the yes, by its folder or by a move, `Tree` answers it from memory. This is not measured. 6.2 measures it with 50,000 pages, where the unit of all of them changed after the yes. If a list gets slower by more than a tenth, we stop and talk, and do not drop the mark in silence.

Without all this, anyone who may write could turn an approved price into another one, and no page would show a new version. This is true for the properties of folders today.

**A move is no way around a gate.** A person may move an approved page to such a place, and is told before what is missing. An agent is refused: else it could have a page approved where nobody asks for a supplier, and then put it where everyone trusts that one is there. In a place with power the move asks for a new yes anyway, and that one meets the gate.

**A gate of a type is no wall against an agent.** An agent can write another word into `type`, and then the gate of that type counts. The person who says yes sees the type, where it comes from, and what it was at the last yes. Whoever wants a wall puts the gate on the folder: it holds for all pages in it, whatever their type is. If both have one, both count.

## 12. The values in the index

Loop builds this in `index.db`, and this change says what it needs. **One line for each value:** the page, the word **as it is written**, and the value as words, as a number if it is one, and as a day if it is one. For a relation also the words under which its link is looked for. Links in front matter are in no table today.

- **The line holds the word and not the property.** So a new name, unit or kind changes no line, as `save-the-index` decided. A question is put into words first.
- **The type that a page has from its folder is in no line.** Else a move of 10,000 pages would write them all. It is worked out from the folders in memory.
- **The table finds candidates, and the rule in `core` decides.** `save-the-index` rejected filters in SQL, because two rules come apart. Views go on over the lines in memory. The table is for the other side of a relation, "what comes next" and `only_one`.

The numbers in TYPES.md compare two ways in SQL. Neither was compared with the lines in memory. Task 9.4 measures that first.

## 13. Who writes which file

Agreed with the session of `keep-one-tree`. The list has one home, section 9 of the design there. In short: the tree, the ids, power and links between facts are theirs. Properties, collections, rules, types, ties, numbers and links in words are ours. In `lib.rs` of both crates and in `shapes.rs` each adds its own lines.

- They put `types/` among the places with power, in their 1.5. We need no change there.
- A reference to a type is their pointer to an item without a version, from their 1.4.
- `Tree` says what an address means, and who else stood there. We take that as an argument, so 7.2 waits for no store.
- We write the call in the try of a move that says what happens to types and gates, after their 3.4.
- There a folder is a page with others below it, maybe without words of its own. "Folder" here means the same: the nearest folder that gives a type is the nearest page above that does.

## 14. How a page looks

Added on 27 December 2026, after the lead decided the gaps between the design and the app.

### Sign, colour and cover

```yaml
icon: cup
color: yellow
cover: sea
```

The names have one home, `crates/contract/src/face.rs`: the signs of the app, the eight colours of the design (`grey`, `red`, `orange`, `yellow`, `green`, `teal`, `blue`, `pink`) and its five covers (`shelf`, `field`, `stripes`, `sea`, `dots`). A sign can also be one that a font has, such as an emoji, as today.

**These words can be data,** and then hiding them would lose something: the colour of a tulip, the cover of a book. So a field is only for the look if all of this holds:

- nobody described a property with this word, and no view asks for it. Who only hides its column does not ask for it, or the pages would lose their signs for that
- its value is in the lists above. So nothing hides there, and a word with a slip is seen
- it stands there once
- for `color`: the page has a sign too. The app writes both if somebody picks a colour

In a table the column goes only if it is for the look on every page that has it. Whoever picks a sign or a colour never overwrites data: it is refused, with the reason.

**What is left:** a page with `color: red` as data that nobody described, and with a sign. Its tile gets red, and its colour is no property until somebody describes it. The word `icon_color` would have no such case. `color` is what was decided, and the word stands in one place.

- **A yes:** a new sign is a new version, as every edit. No exception: an agent could else turn a red page green under a yes. The line of what changed names it.
- **A past view** has the look of then, because it is in the text.

### The order of the pages below a page

`collection.views` gets `pages`: a list of ids. The order is about looking, so it is not in the tree, and nothing that agents work by reads it.

- **The list is short:** it ends at the last page that stands somewhere else than by its name. So one move in a folder of 20,000 pages writes few ids. More than 1,000 are refused.
- **Ids are kept as words.** One that cannot be read would otherwise make all views of the folder unreadable. It does nothing, like one of a page that went away.
- **A page that went away keeps its place in the list,** so it comes back to where it stood.
- **The change is "put this page after that one",** and not a whole list. So two people can move two pages at once.
- **The rows of a view stay as they are,** also without a sort, because old views promise it. The order is for the side and for the list of what is below a page.
- **An id is no secret,** but the app gets the order as the order of its answer, and not as ids of pages that this reader does not see.
- **A list that comes in parts** says so if somebody put the pages in another order meanwhile, and wants to be read again from its start. Else a program that reads all of it could miss a page and never know.
- **An agent may change it,** where it may write. It changes no meaning.

### Boxes

`> [!note] Words` is a box, `> [!note]- Words` one that is closed, `> [!note]+ Words` one that is open and can be closed. Every other program shows a quotation.

- **It stays a quotation for the reader and writer of pages.** Only the mark `[!note]-` is set apart as something that is kept as it is written. So nothing can take its brackets away, and no kind of part is new. `boxed` in `core` gives the word, the fold, the title and what is inside, and takes them back.
- **The mark counts only** as the first thing on the first line, with a space or nothing behind it, as in Obsidian. Any word can stand there, also with `|` and more.
- **Words that a person types** are marked as plain, so `[!note]` in a quotation stays words. A box is made with the menu, or in the Markdown of an agent or a vault.
- **The word gives the colour,** by one table in `core`. The first of each is what the app writes: `note` blue, `tip` teal, `success` green, `question` yellow, `warning` orange, `danger` red, `example` pink, `quote` grey. A word that we do not know is blue.
- **A closed part hides words.** So it is open wherever a person is asked for a yes, in what changed, and in a view of the past beside another. Search finds its words and opens it.

## 15. A value of another page in the text

`We buy it for [1.50](../products/milk#price).` The page keeps its words. It is a tie if the link leads to a page, its place is a word of a property there, and its words are a value of that property. Everything else is a link as today. No heading has to be looked up, because the words decide.

**The address is the one of every Markdown link:** from the folder of the page. In `handbook/ordering` the address `products/milk` means `handbook/products/milk`, as today and in every other program. So it is `../products/milk#price` or `/products/milk#price`. The app writes it, and a person only picks the page and the property. The lead agreed to this on 2026-12-28, and took back a short form without the way up.

**Links in words hold no id.** `keep-one-tree` leaves them as they are. The tree says what an address means, also after a move, and names both pages if two are meant. Then nothing is judged.

| Question | Answer |
| --- | --- |
| When is it judged | When the page is read, by the description of the other page. Nothing is stored, so nothing can be old |
| Which value counts | The newest approved one. Else a person reads a proposed 1.70 in an approved page as approved. A newer one is only named: "1.70 is proposed". If no approved version has a value, the newest one counts and is marked: "nobody approved it" |
| What is shown | In the app the value that counts. If the text says another one, both can be read without a press: "1.60 (the text says 1.50)". Where a person is asked for a yes, the words of the text come first, because the yes is for them. Over MCP and on the command line the text as it is, and one line for each value that differs, with what is proposed and what nobody approved |
| What a yes covers | The words and the address, and not the value of the other page. It stays if that one changes. The page says it beside the word "approved", as in section 11, or an agent would trust an approved 1.50 |
| Who is told | The answer to the save of Milk names the pages that say another value now, at most ten and the number of the rest. Today names an approved page whose value differs, once for each page |
| Without a right to the other page | Nothing: not the value, not its name, and not that something differs. The answer is the same as for an address where nothing ever was. So the names in a save, the marks in lists and the numbers on Today are counted for each reader, and never stored for all |
| A guess | A writer could save `[1.70](../pay/ana#salary)` again and again to learn the number. Hints go by the rights of the writer, so they learn nothing |
| As of a day | The words, the address, the other page and its description, all as of that day. So is what was approved: a yes of May does not count in April. "Public by" takes the version of the other page that was public then, or says nothing if there was none. Rights are those of now |
| In the trash | "Milk is in the trash", and not judged. Only for who may see it there |
| Another space | No tie. An address never leads out of the space |
| Take it from Milk | It takes the value that the person saw, and sends along which version of Milk had it, and whether that was approved. If one of the three is not so any more, nothing is written and the new value is shown. A new proposal in Milk alone refuses nothing, because the value that counts is the same. A yes in Milk can refuse, because then another version counts. It makes one new version of the page, in which the places change that link there and say the same words. An agent may propose it too. The page waits for a new yes |
| Two pages that name each other | No circle, because nothing is written by itself |
| Many ties | At most 200 other pages for one page are looked at. Above that the page says how many were not. The values come from the lines in memory |

**The pure part** gets the words of the link, the property and the value of the other page, and judges as section 10 does. Which page is meant, what the reader may see and which day it is, all comes in from outside. So the pure part cannot tell anything that it was not given.

## 16. How a page is shown, and Today

Added on 28 December 2026. The lead said go on the same day, with another place for Today than was decided before.

### Font, width, small text and lock

`collection.views` gets `page`: `{"font": "serif", "wide": true, "small": true, "locked": true}`. Each can be missing. `font` is `serif` or `mono`.

- **One action sets one of them,** and needs no `saw`. So two people who change two of them at once both get what they want.
- **Agents are refused where every write of the team passes,** and not only in the action: `page` before and after must be the same. So an agent may still save a view in the same file.
- **Locked is no right.** The server refuses nothing for it. An agent that saves is told that the page is locked and by whom, because else it would undo a wish without knowing. Who it was comes from the versions of `collection.views`, and not from a field that somebody can write.
- A view of the past uses the font of now. It is no fact.

### The page behind Today

**Decided was `people/NAME/today`. Recommended is `sys/today/people/NAME`.** I tried to break the first one, and this is what happens:

| Attack | At `people/ana/today` | At `sys/today/people/ana` |
| --- | --- | --- |
| Somebody makes the page first | They have it. Ana gets no Today of her own, for ever, and an agent can do it to everybody | Every store refuses the place today. The new place gets one line in `belongs_to_tasks`, and then only the team writes there |
| An old page with words | Ana has no Today, or we must tell her words from Today by a mark that others can write too | Nothing stands there in any space, because stores refuse such an address |
| Not in lists, counts, search, news, journal, what waits, files, copies | One exception in each of these places. One that is forgotten shows it | None of them shows anything below `sys` today |
| Ben moves a page there, or moves `people/ana` away | A rule for each kind of move | Nothing moves there or from there |
| `people/ana` moves to `team/ana` | Today goes along or is lost | Nothing happens |
| It is read as a page about Ana | It has an address that people would link to | It has none. The app has `/today` |

**What it costs:** the other way round, five things must open for this one place: open, save, look, property and star. Each asks one function in `team`, `own_today(who, key)`. That is one list of places that may, and not a list of places that may not. A forgotten one refuses, and shows nothing.

- **Who may:** the key is of a person, and no key below another one, as for favourites.
- **Reading.** Whoever reads the space with the calls of the store can still read the words that somebody writes on their Today, until the wall for reading stands. So the app must not call it private before. For the wall this place says whom it is about: the name in it.
- **A name that is given again:** whoever gets the name `people/ana` gets this Today, as they get the favourites, the tasks and the authorship today. The server knows only keys, so it cannot tell a new Ana from Ana with a new key. Whoever gives out a key for a name that had one before is told so. A real answer needs people as items of their own.
- **No yes:** it is never proposed to anybody. The app does not say "not approved" there.

### Views of the lists of people, tasks and the journal

Added on 28 December 2026, by the lead. No page stands behind these three lists, so their views need a place.

**The places are `sys/views/people`, `sys/views/tasks` and `sys/views/journal`,** and the views stand beside each as beside every folder, at `sys/views/people/collection.views`. The lead named the places. That the file is beside them, and not at them, is my change: then `views_of`, `is_views`, `kept`, the check of a cursor and the refusal of somebody who was faster work as they are.

- **Only views.** Properties, an order, a type and a font are refused there.
- **A column is named by its word, `field:asked_by`,** and never gets an id. A collection gives each word that a view names an entry of its own when it is saved. That must not happen here, or the list would have properties. The words of each list have one home in `contract`, and a guard compares them with the app.

| List | Its words, as the app shows them on 28 December 2026 |
| --- | --- |
| People | `kind` (person, agent), `now`, `may` (read, write, approve, manage) |
| Tasks | `state` (ready, blocked, claimed, waiting, done, dropped), `for`, `asked_by`, `scope` |
| Journal | `kind` (did, learned, not_sure), `by`, `space` |

- **`now` can only be shown or hidden.** The app makes it from several answers, so no view filters, sorts or groups by it before one place says what it means.
- **What only the design has is not taken yet:** `looked_after_by` of people, `about` and `answer` of the journal. Each is one more line when its field is there. A view that names one is refused until then, and not kept as a question that nobody can answer.
- **The first views come from the app** and are not stored: "All" as a list, and "Table", "Board" by `state` and "By kind". The file is there only once somebody keeps a view.
- **The app asks,** as it does today for these lists. The server only keeps the views. So a view cannot show more than the list has for its reader.
- **For the wall for reading:** the three are about nothing, so everybody in the space reads them. A condition can name a page that a reader may not see. The answer then says "a page that you cannot see", and not its name.
- **One way to write,** the action, as for Today. The calls of a store are refused.

### A new property, no groups, and "Undo"

- **A new property:** `collection.change` gets `add`, with a name and a kind. The word in the pages is made from the name, as a new page gets its address. A word that is there is refused, and not joined in silence.
- **"No groups" needs nothing:** a view without `by` has one group, and works-app misses nothing for a table, a list or cards. For a board, a test says what the server answers.
- **"Undo" for what was seen:** `page.seen` answers with `was`: the mark for everything and those of single pages that it took away. Sent back as `back`, they are put in again, only where nothing newer stands. It is about the marks of this person alone, so nobody can learn anything from it.

## 17. One form for everything in a text

Added on 28 December 2026. The lead said go on the same day. Boxes are built (11.3). This makes them the one form.

| Written | Is | Only if |
| --- | --- | --- |
| `[!note]`, `[!note\|blue]`, with `-` or `+` | a box, or a part that opens | always. Without a known colour, the word gives it |
| `[!line\|green]` | the parts in it, in this colour | nothing stands behind it on its line, and the colour is known |
| `[!columns]`, in it only `[!column]` | columns | no title, nothing beside the columns, 2 to 4 of them, not in another part |
| `[!question]`, `[!question\|17]` | a question, and which one it is | only words in it |
| `[!live] journal` | what the app draws | the word is in the list, and nothing stands below it |
| `<u>words</u>` | underlined | without attributes, both ends in one line of text |

**The one rule:** *a form that would hide a word is no form.* Then it is an ordinary box, and all of its words are shown. **Whatever is there counts as a word,** also what looks empty: signs without a width, a comment, a link without words, signs that turn the direction. So nobody can hide an order for agents, or something from a person who is asked for a yes. It also leaves alone what other programs mean by the same words.

**One reader, one writer:** `form(&Boxed) -> Form` in `core` tells which one it is, and asks nothing from outside. Writing is what boxes do already. Nothing new can stand in a page, so there is no second rule for bytes that nobody changed.

### What a yes covers

The text as it is written, for every form alike. The colour, the word and the number are in the text, so a change of them is a change of the page. What the app adds is not covered: answers, live parts, values and rows of other pages. **It is said in one sentence for all kinds, with their numbers:** "without 1 live part". It stands where a person is asked for the yes, in the title and the accessible text of the line "Approved by Ana", and always over MCP, HTTP and the command line. The line itself stays as the design draws it. The part itself has the small mark that all live parts have.

**An agent gets only the text.** Over MCP, HTTP and the command line nothing live is put into it. One line behind the text names each live part and how to ask for the same: "`[!live] journal` is drawn in the app and is no part of this page: ask with `journal`". So an agent has nothing there to take for approved words.

### Live parts

The list: `pages`, `journal`, `desk`, `may`, `work`, `new`, `begin`, `join`. It has one home, in `contract`, and a guard compares it with what the app can draw.

- Each is an answer that the server has already, asked with the rights of the reader. A live part gets no way in of its own, so the wall for reading holds there too.
- In a view of the past it says only its name. The journal of now would show things before their date.
- It is about the page in which it stands. It takes no address, so nobody can point one at another place.

### Questions

The text holds the words. The question, its answer, who closed it and work that comes of it stay in the one task that they are in today, `under` a page. So an answer changes no page, and there is one place to answer.

- **What ties them together is the number in the mark.** Words alone do not do it: two questions can have the same, and a changed word would lose the answer in silence.
- **The number is only a hint.** The answer is drawn if the task with this number is a question under this page. A number of another page, or a copy, shows nothing.
- **If the words are not those that were asked,** the answer is not drawn below them. The box says "changed after it was answered", and the answer stands under the page with the words of then. Else a "Yes" would stand below another question.
- **Asking:** the task first, then the number into the text. If the second fails, the question stands under the page, and nothing is lost. The number is a new version of the page. So asking in an approved page costs its yes, once, as each new word does. The answer costs nothing.
- A question that an agent or a vault wrote has no number. It is a box with words until a person presses "Ask". So an agent cannot make other agents work by writing a page.

- **Who may read a page and not write it** asks under the page only, because the number needs a write. The answer of the server says whether the text can take it, so the app does not try.

### Two people at once

`joined` goes one step further down: if both changed the same box, all three texts have the same first line, and it is `[!columns]`, a column or a part that opens, then its parts are joined as those of the page are. Else it stays one part. The same first line means: the word, the colour, the sign, the title, and what stands behind it (`next`), all as they are written.

The server joins, and the editor joins by the same rule before it asks a person. Else it would call the box a conflict as soon as it hears of the other column, and "Keep mine" would take the other column out of the page. It still sends a touched box whole. A conflict shows the smallest part that both changed. **The rule has one list of cases,** `crates/core/tests/joining.json`: before, mine, theirs, and the result or the conflict. Tests in Rust and in TypeScript read it.

### For the editor

Asked by its session, and each fits:

- A box is their `callout`. More attributes, given back as they came: `next`, the colour as it is written, and the word as it is written, also a foreign one.
- `columns` and `column`, `line`, and `question` with its number, are nodes with content. An old editor that does not know one gets a `callout`.
- A live part, a collection and a value of another page are one node each without content, with the written words in an attribute.
- Underlined words are a mark `underline` without attributes.

### Limits

Twelve levels, as the reader has today. Columns only at the top of a page, at most four. At most 20 live parts are drawn in one page, because each costs a question to the server. What goes beyond is shown as it is written, and each byte stays.

## Risks / Trade-offs

- **People think that a type is a form.** → No save ever fails for it, empty properties are folded away, and a page without a type gets no hint.
- **The word "type" has two uses,** a page of the type product and a property of the type number. → People read "kind of value" for the second. The glossary says so.
- **A folder gives a type to pages that are something else.** → `type:` with nothing behind it, a folder that gives nothing, and a try that says how many pages it is about.
- **More to read for each save:** the type of a page, and the folders above it. → Measured in 6.2 against the build before.

- **Two words for one thing in the files** after a rename. → The files are right for the program and odd for a reader. The property page lists both, and how many pages use which.
- **Hints get ignored.** → Then nothing is worse than today. The gate before a yes is for what must not be missing.
- **An id in a file that people edit by hand.** → If two properties have one id, the collection says so and uses neither in a view.

## Migration Plan

The shapes first, then the rules without storage, then reading, then writing. No page is written by this change at any time.

The files of format 2 that exist stay as they are. No space gets a type by an update.

## Open Questions

- **Who may change a unit, or the word of a property:** people who may write, with a try first. Should it need the right to approve? Recommended: no, because section 11 shows it on the page.

- **`pattern` in a shape:** refused for now. `D-schemas-help-pages` says why, and what would bring it back.
- **A day in a filter:** if a person set the type date, a value such as "soon" still counts as later than every day, as it does today. For a number it counts as neither. It stays so, because old views promise the same rows.

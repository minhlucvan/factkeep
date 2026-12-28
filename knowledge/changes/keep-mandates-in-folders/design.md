# Design

## The folder

```text
mandates/
  prices/                 a mandate, or only a page that groups others
    mandate.toml
    README.md
    tea/                  a mandate inside it, with its own version and yes
      mandate.toml
      README.md
money/mandates/invoices/  works only in the space `money`
```

```toml
covers = { scope = "shop/market", from = ["agents/reader"] }
until = 2027-06-30
per_day = 100
over_people = false

[[check]]
rule = "moves-at-most"
percent = 20
```

| Part | Holds | Decides something |
| --- | --- | --- |
| `mandate.toml` | What the fact holds today, without `name`: that is the last part of the address | Yes |
| `README.md` | The sentence of the person, why, examples, what an agent should know before it writes there | **Never** |
| `scripts/` | Refused in this change. Later `check.js` with its rules in words and its cases | Later, by an entry point that `mandate.toml` names |
| Other files | Refused, with the names that are allowed | No |

The page shows the properties at the top and the words below. Changing either makes a new version of the file set. If words and properties disagree, the properties count, and the sentence that is made from them stands above the words.

**The mandates inside are pages of their own,** not files of the outer one. So a yes to `prices` says nothing about `prices/tea`.

## Where the properties are read

The files of a file set lie outside the store. A mandate is asked at each save, so that must not mean reading a file each time. The team reads `mandate.toml` once for each approved version, checks it against its hash, and keeps it in the index, which already learns a mandate only when it is new. If the file is missing, damaged or not to be read, the mandate accepts nothing and its page says why.

The store can no longer refuse a wrong mandate, because it does not see the file. The team refuses it when it is handed in. One that was written past the team accepts nothing.

**What a save costs.** One look into the index for the mandates that are given, as now. A file is read only after a new yes, or after the server started. It is measured with 1,000 saves, with no mandate and with 100, before and after this change. At a save no file is read, and the store is asked as often with 100 as with one.

**Rejected:** a copy of the properties in the fact beside the files. Two homes for one truth, and a yes could cover two that differ.

## What is not a version

Pause, counts and what it accepted stay with the ledger below `sys/`. They are kept by the id of the page, not by its name, so they follow a move, and a new mandate with an old name begins at zero.

## Nesting

For one change, go through the mandates that a person approved:

1. In each tree of mandates, take the innermost ones that cover the change.
2. Such a one accepts only if it and **every mandate around it** cover the change and say yes. Each counts it for its day.
3. If the innermost one says no, is paused or is over, the change waits. The one around it does not step in.
4. Trees beside each other stay independent, as mandates are today: one yes is enough.

So `prices` may allow 20 percent, and `prices/tea` 5 percent for tea. Pausing `prices` pauses all inside it.

| Case | What happens |
| --- | --- |
| The inner one was never approved, or its yes was taken back | It is as if it were not there, and the page of the outer one says so |
| The last day of the inner one is over, or its file is missing, damaged or too new | **The change waits.** It never falls back to the outer one, else a damaged file would allow more. If nobody can read what the inner one covers, everything waits that the outer one covers, and both pages say so |
| An inner one is moved out or put into the trash | The outer one alone decides about that place, so more may count. Only a person who may approve can do it, and the question before says this |
| A mandate is moved into another | It needs a new yes there, by the rule for places with power |
| A page without `mandate.toml` | It groups others and limits nothing |
| More than 4 levels | Refused, with the reason |
| Two inner ones beside each other both cover a change | Both must say yes. If one yes were enough, a second inner one could let through what the first holds |
| The outer one loses its yes, is moved away or goes into the trash | The inner ones that it held together are now trees of their own, and one yes is enough where both cover a change. The page of the outer one says so before |
| A page above a mandate goes into the trash | The trash takes one page and nothing below it, so the mandate stays with its yes |

What several accepted together counts for each of them, and each can take it back.

**Rejected:** inner ones that inherit and may widen. Nobody could tell from one page what it allows. **Rejected:** only grouping. Then a stricter rule for tea would do nothing, because the wider one beside it still says yes.

## Who contributes

| Who | How | What stays true |
| --- | --- | --- |
| A person | On the page or with a folder. Who may approve sees the sentence and what it would have done, and says yes there | Without that look there is no yes |
| An agent | It gives the folder as the result of its task, or with `mandate suggest FOLDER` | It waits |
| A plugin | It carries `mandates/NAME/` in its bundle. With the yes to the plugin they are handed in, each resting on that version of the plugin | **The yes to the plugin is no yes to them** |

- **The sentence stays:** a mandate that is the result of a task names that task. Nobody has to guess any more.
- **A name that is taken is refused,** also if the one there still waits. A new version needs the version that its author saw. The refusal has a code of its own, `name_taken`, and names the mandate and its version in fields, so an agent can go on: with another name, or with a new version of that one. Whoever may not see the one that is there gets an address with a random ending, as `accept-by-mandate` says. Every answer to a mandate that was handed in has its address in the field `mandate`, so an agent never guesses it.
- **A new version of a plugin** hands in new versions of its mandates. The approved ones go on until a person says yes.
- **If the plugin goes,** its mandates stay, because their yes was their own. A check that needs a tool of it is then a doubt, and the page says why.
- **A plugin cannot nest its mandate** in one of the space. A person can move it there.
- **A plugin leaves alone what did not change.** If a mandate is as the plugin brought it last, a new yes to the plugin hands in nothing, also if a person changed or refused that mandate since.
- **One that a person moved** to another `mandates` gets its new version there. One that a person put away, out of every `mandates`, gets none.
- **One taken name refuses the whole yes** to the plugin, and nothing is written.
- **Only a version that no agent wrote** can say that it came with a plugin.
- **A mandate is never a draft,** also from an agent on trial or for a task that needs a yes. It waits where it stands, so one yes is enough.
- **A write without the version that its author saw** is refused at a taken name, as a push is.

## Walls

A mandate works at most below the place where its `mandates` stands, as a plugin does. So one for a closed space stands in that space, at `money/mandates/NAME`, behind its wall.

- **The page and the scope must both be open to the reader.** Whoever may not read one of them gets the answer for a page that never was: for the page, its older versions, its history, its task, the list and a taken name. For an older version, the scope that it named counts too. This is the rule of `accept-by-mandate`, and it stays. The wall around the page alone is not enough, because a page at the top can name a place that was closed later.
- **One at the top cannot name a closed space or a desk.** Who may see the place is told where such a mandate belongs. Everybody else gets the answer for a place that never was.
- **If its scope is closed later, it stops at once,** by the same rule by which it could not be handed in. Nothing is moved by itself. Who closes the place is told before which mandates stop. A person can move one into the space and say yes there.

**Rejected:** moving such mandates in the commit that sets the members. It is more to build, and no safer.

## Places with power

`mandates` joins `plugins` and `playbooks` as a place with power. Who may write may suggest there. Only a person who may approve says yes, and only to a version of which they were shown all files. Saving is no yes: if such a person saves, the page shows the sentence and what it would have done, and asks. In the app the yes carries `shown`, as every yes there does, and without it the server refuses it. The command `factkeep approve` has no `shown`: it names the version with `--saw`, as for all else, and without `--saw` it decides nothing. Today it then only names the newest version. For a mandate it also prints the sentence, the properties and the files, and then asks for `--saw`, so a person can see all of it before the yes. `factkeep artifact put --approve`, which saves and says yes in one step, is refused for a mandate.

**No mandate accepts anything at `mandates`, by any way in.** Each has a test:

| Way | What holds it |
| --- | --- |
| A write, a push, a batch, a store over HTTP | The rule for places that always need a person, asked of the address after the commit |
| A mandate for a wider place, or for the whole space | The same rule, before any mandate is asked |
| A move or a rename into it, also of a page above | Only for who may approve. A yes or an acceptance from before does not count there |
| Back from the trash | As a move: the yes from before does not count |
| An older version is made the newest again | It is a new version and waits, also if the same content had a yes before |
| A folder in step | It brings a version that waits, whatever the text of the file says about a yes |
| An edge | A copy keeps the ids and the yeses of its origin, and accepts nothing itself |
| A plugin | It hands in versions that wait |

**Out of `mandates` it stops at once,** also in the trash. It counts only below a `mandates`, directly or inside another mandate, with a yes that was given there.

## Old ones

Nobody has a real mandate at `sys/mandates`, and none was in a release. Nothing is moved. One that is there from a trial counts no more, and `mandate list` says once that there are old ones that do not count, and how to hand one in again. Their history stays readable, and so does what they accepted: a ruling goes on naming the version that said it.

## The words

`README.md` is text of whoever wrote it. An agent gets it marked as text about the place, with the name of the writer, apart from its orders. No program reads a permission out of it.

## The page

Properties stand at the top as on any page, one line each, and are changed in place. There is no form. Several changes make one version, which then asks for its yes.

**What was typed belongs to the version that the person saw.** It is kept above the versions, so no newer one takes it away. While a box is open the page stays at that version. If another one stands there afterwards, the page shows both values and goes on only when the person says so.

- **A change goes on from the version that stands:** the one that waits, or else the approved one. After a no that is the approved one again, so nothing of the refused version comes back with the next change. The commit expects the decision too, so this also holds for a no that comes at that moment.
- **After a no a version does not wait any more.** The list and the page tell the approved one, and its origin.
- **A version that a person changed does not say that a plugin brought it.** So the next yes to the plugin leaves it alone.
- **Who may not read the words that wait cannot replace them.**

**Its title is its name for people.** The app shows it wherever it names a mandate, and the address stays as it is. Whoever hands one in from a folder gives it with the first heading of `README.md`, and without one the title is made from the address: "Tea prices" for `tea-prices`. A person changes the title where it stands. That makes a new version, which waits for its yes like the words.

- **Until that yes the app shows the approved title.** Else an agent could give an approved mandate a harmless name. The page of the mandate shows both.
- **A new version from a folder with the same `README.md` keeps the title,** so it does not undo what a person wrote.
- **Each link to a mandate in the app leads to its page under `/trust`,** also from the side, from a search and from the address of a page.

## Risks

- [An agent follows words that nobody approved] → an agent gets the words of the approved version only. The waiting one is for who decides.
- [Words promise more than the properties allow] → the sentence made from the properties stands first, and the page says that the words decide nothing.
- [Many levels are hard to understand] → the page of an inner mandate shows the limits around it, and the reason of a change names the mandate that said no.
- [The yes to a plugin with ten mandates makes ten questions] → they stand together under the plugin. One button for all is not in this change.

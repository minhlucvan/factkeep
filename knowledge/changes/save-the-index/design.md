# Design

Read from the code of 1c6f9e1. Nothing here is built. The trials are small Python scripts over SQLite 3.53.1 with invented words, on a Mac that was busy with other work. Our own build has 3.55.0 with FTS5.

## What is there today

| In memory | Where | Read again after a start |
| --- | --- | --- |
| Pages with properties, yes, names and all words | `crates/server/src/listing.rs` | Everything |
| The trash | `crates/server/src/trash.rs` | Everything |
| Tasks, locks, runs, decisions, tips | `crates/team/src/index.rs` | Everything |

All readers of a list share one lock, so the first list after a start keeps the others waiting. This may be the cause of the slow tables that `measure-every-step` looks for. It is a guess until part `first` has run there.

**A fault that we found on the way.** `Listing::read` stops once it has read as far as the store reached when it began. If a page changes during that time, its older version is not told any more, and the newer one lies behind the stop. Then the page is missing from the list until the next look. It needs more than 500 changes at once, so mostly the first look. Rule 2 below ends this. **Mended on 27 December,** before the index: `read_news` follows that rule for the lists of today.

## What goes into the file, and what stays in memory

| | Where | Why |
| --- | --- | --- |
| Words of all pages | File | By far the largest part, and only search needs them |
| Links and exact sources | File | New. Asked from the other end |
| Small lines: title, properties, address, version, writer, yes, trash | **File and memory** | Lists and tables read them all. From the file they are there after a start without reading one page |
| Tasks, locks, runs | Memory, as today | They depend on the time of day, such as when a claim ends. The command line uses the same code over any store |

The rule that filters, sorts and groups stays one pure function in `crates/core`. **Rejected: filters in SQL.** It would be a second rule beside the first, and two rules come apart. What would reverse it: with 100,000 pages the small lines alone take more than 300 MB, or a table takes longer than today.

## The tables

`workspaces/SPACE/index.db`, for its owner only, with an `application_id` of its own. `id` is a small number inside the file, and `page` the id from `keep-identity`.

| Table | Holds |
| --- | --- |
| `about` | One line: `upto`, whether it is whole, and the witness: the address of one record, and a SHA-256 of all that the store says about it. The format is the `user_version` of the file |
| `things` | The newest state of every fact: `id`, `page`, `key`, `version`, `commit`, `heard` (the commit up to which the index had read when it learned of this state), and for pages the small line and the yes as JSON |
| `addresses` | Earlier addresses: `key` and the last version there, to a thing. Not the key alone, because a new page may stand there now |
| `rests` | From a thing to a source: `to`, or its address if there is none, the version that was seen, and `moved`. The address stays as it was written, also if there is a source |
| `links` | From a page: how the link is written, and under which words it is looked for |
| `words` | FTS5 with title, address and text, without a copy of the text |
| `terms`, `inside` | Every word once, and an FTS5 table of their groups of three letters |
| `unreadable` | Address and what is wrong |

A property stays under the word that is written in the page, with its value as written, also if a page has two words for one property. Its id, its older words and its type stand in the file of the collection, and the rule in `core` puts them together while reading. So a renamed property or another type changes no line here except that of this file.

## How it follows

One worker for each open space. It wakes with each commit, and every 15 seconds, because another program may have written.

1. It asks `changed(upto, 500)` and derives everything for these records. A fact that cannot be read loses its lines, and what rests on it needs a look. It stops nothing else. What needs a history, such as the yes, it reads as of `last` of that answer, never as "newest".
2. It saves lines and `upto` in **one transaction**. The index is whole only when `upto` and `last` of the same answer are equal. Only then may it answer.
3. It changes the lines in memory, and then rings for the news. So whoever hears of a change finds it.

A reader asks the store for its last commit, wakes the worker if the index is behind, and waits for at most 2 seconds. After that it is refused as `behind`. Each answer comes from one reading transaction and names its `upto`. There is one connection that writes. Of those that read, four stay open, and more are opened while more ask at once.

**Lines and words of one moment.** A table with words needs both: the lines from memory and the words from the file. The file is ahead for the moment in which a change is on its way into memory. So whoever needs both takes the lines, opens a reading transaction, and compares the two commits. If they differ, it looks again a millisecond later, for at most 2 seconds.

**Many searches of agents at once.** A search uses one core, and 64 at once took all of them, so that saving went from 4.6 to 25 ms. As many work at once as there are cores, less two, for all spaces together. The two are a guess from one table of the checker: on 10 cores, 8 at once hardly touched a person, and 16 did. Each space has a line of its own, and brings at most as many to the shared places as there are, and never more than 16. The shared place is taken last, right before the work. Taken first, as it was at the beginning, a space full of slow requests held all of them without working, and nobody else could search. Whoever waits in the line has no other place yet, so the other requests of agents go on. A program waits for the index before all this, and with its place only half a second more. A list of a place is not counted, and neither is what a person asks for.

**A page that moved.** The line of a page keeps the addresses that it left. So a link finds it by the names that it had there, and the links on it are read from where its words were written. If an address was given away since, both pages are meant, and none is chosen. An address that nobody could read is forgotten once its page left it after that. Whoever moves a folder does not wait for the index: whether something is left at the old address is asked of the store.

**Without the index.** Opening a page needs the lines only for where its links lead and which values are usual. If they are not there, the page opens and says `links_unknown`. Titles in the journal and on Today are left out, so the address stands there. If the first building took longer than 2 seconds for one asker, the next ones who can do without do not wait at all.

**So every read sees what was saved before it, without asking for it.** That is so today, and programs count on it. The header `X-Factkeep-Min-Commit` from `describe-one-interface` therefore never makes an answer newer on one server. It is checked all the same: a commit that the store never had is refused at once as `unknown_commit`. **Rejected: answer from a slightly older index, unless the header is there.** An agent that saves and searches would miss its own page now and then. What would reverse it: readers wait more than 50 ms for the worker in half of the cases at 40 saves a second.

A move comes in `changed` as the newest record with a new address and the same id. The line is found by id and never by the old address. **The record's own `commit` can be older than the move,** because a move adds no version. So the place in the log is always `upto` of the answer, never the commit of a record. `heard` is the later one of two: the commit of the record, and the commit of its last move, which stands in its addresses. If both are known to the index already, it is `upto` of the answer. The commit of the record alone would be wrong: a page that was saved and then moved would be told at the save, and whoever heard of that would miss the move. It can be too late and never too early: a line of news may name a page once more, but misses none.

## How it proves where it stands

The store has no number of its own that says "I am this one", and we want no sixth call. So `about` keeps a witness: the last record that the index took. At opening:

1. `get_many` for the address of the witness, as of `upto`. Id, version, commit, date, writer, content and earlier addresses must have the same SHA-256.
2. `upto` must not be after the last commit.

Else the index is removed and built anew. Two histories with the same record, in the same commit, in the same millisecond, pass this test although they differ earlier. That can only be made by hand. A backup leaves `index.db` out, so an ordinary restore never gets there.

## When something is wrong

| What | What happens |
| --- | --- |
| Stopped or killed | The last transaction counts. The file may lag behind, never ahead: `synchronous = NORMAL` is enough, because the store has the truth |
| File gone, other format, no index, wrong witness | Remove, build, one line in the log |
| Damaged | The same. SQLite often does not notice by itself: with 4 KB of noise in 60 copies, 55 gave the usual answer to our two questions. `quick_check` found all 60. It takes about 7 ms for each MB, so it runs **beside the work after each start** |
| The disk is full | Reads that need the index are refused, the rest works, and a new try comes every 15 seconds |
| A link instead of a file | The link is removed and never followed |
| A mistake of ours in one page | The log says it, reads that need the index are refused, and a new try comes every 15 seconds or when someone asks |

**The limit:** between the start and the end of `quick_check`, an answer can come from a damaged file. For 100 MB that is under a second. **Rejected: check first and answer later.** Every start would be slower for something rare. What would reverse it: we see damage in real use.

**The format number** goes up whenever the derived content changes, also if only a rule in `core` does. A test holds the derived lines of a fixed example and fails with "raise the format" if they differ.

## Same answers

`crates/server/src/index/same.rs` is the test that everything hangs on. It has invented pages in 12 scripts, links, chains and refused pages. Random steps add, change, move, throw away, bring back, approve and refuse. After each round it builds a second index from nothing and compares every kind of answer: lists, tables, trash, search, links, sources, stale chains. The seed is printed when it fails. A second form kills a real server at random moments.

This test already decided one thing. In the trial an index with 4,000 changes and a new one found **the same pages for all 294 questions, and SQLite's own ranking `bm25` put 146 of them in another order.** So the order is ours: where the words stand, whether the approval holds, title, address. That is today's order with the approval added. **Rejected: `bm25`.** What would reverse it: people don't find what they look for among many pages. Then we count words ourselves.

## Words

SQLite's own cutting is not enough: it misses `duong`, two signs of Japanese, and cuts Hindi words into pieces. So we prepare the text and SQLite only stores it:

1. Accents of every script are taken off, and wide and narrow letters become one. Then comes our function `plain`, which knows "đ" and is the one that `factkeep find` uses. Signs that belong to a letter, as in Hindi and Thai, stay. So do the two small strokes of Japanese, which make another letter.
2. A space around each Chinese or Japanese sign. A row of signs is then looked for as a phrase.
3. Whatever is no letter, digit or mark becomes a space. So FTS5 needs only its simplest cutting, `ascii`, which takes everything beyond ASCII as part of a word. Then our function alone says what a word is, and the tables of SQLite, which are from an older Unicode, have no say.

| 20,000 pages, 43 MB of text | Groups of three letters | **Whole words** |
| --- | --- | --- |
| Size | 119 MB | 48 MB |
| Two Chinese signs, or a word of two letters | Not possible | 0.1 to 0.4 ms |
| A very common word | 30 ms | 2.6 ms |
| A part inside a word | Yes | Not by itself |
| One save | 0.6 ms | 0.5 ms |

**Parts inside a word** must stay, since "kosten" finds "Reisekosten" today. So `inside` holds the groups of three letters of the **words**, not of the pages. The words that contain the part are looked up there and then searched for: 4.6 ms for a part that stood in 1,758 of 5,000 pages. At most 200 different words are taken, short ones first, and only words that a page has now. More than that makes the answer incomplete, and it says so.

What gets worse: signs no longer count, so "C++" looks for words that begin with "c", and one or two letters inside a word are not found.

## Facts that agents find over MCP

**Built in 2.6 to 2.8.** Asked by the lead on 28 December, because agents mostly come over MCP. The checker measured `21314fd` with 5,000 pages, once and on a busy computer: one `find` takes about 0.2 seconds, and with 8 agents at it a person waits 156 ms for a page instead of 3.

**Why it is slow.** `find` reads every fact of the space from the store with all that it rests on, does so a second time to see that nothing changed meanwhile, judges all of them, and then shows 20.

**What it promises today, and who answers it then:**

| Promise | From |
| --- | --- |
| Every word stands somewhere in the address, text, value (with the names of its fields), or evidence. Any part of a word counts, also one letter, and signs count: `20%`, `c++` | Index, new |
| Every fact, also those that are no pages. Nothing that Factkeep keeps for itself, no views, nothing in the trash | Index, new |
| Only this scope, only after this address, only writers with this in a name | Index, new |
| In the order of the addresses, and how many there are | Index, new |
| What nobody can read is named with its mistake | Index, there already |
| Each row: value, version, status, writer, decision, every reason why it needs attention | **Store, as today**, for the rows shown and what they rest on |
| All of it from one moment | Index and store at one commit |

`status` and `kind` are no part of `find` over MCP. A server shows only the present there, so past views never come to this point. The command line reads its store by itself and stays as it is.

**The page search cannot answer it.** It knows only pages, takes signs as spaces, finds one or two letters only at the start of a word, and stops at 200 different words. So `find` would lose hits. It stays the search of `/v1/find`, and both keep their answers.

**How:**

1. A new table `says` in `index.db`, one line for each fact that a list may show: text, value and evidence, prepared by `plain`, and the names of the writer. **The address is not in it**, so a move changes nothing in it. It is compared beside, from `things`.
2. A question goes through these lines and asks for each the function that `factkeep find` uses. It gives the addresses of the rows to show, and how many fit. So there is one rule and not two.
3. The rows are read from the store **as of the commit of the index**. Such a reading is of one moment by itself, so nothing is read twice.
4. If the index is behind, damaged or being built, `find` reads the whole space as before. It never says `behind`, because it never did. A program waits for the index before it takes a place, as in 2.5. After that, and for a person at once, `find` gives it only 0.1 seconds more, because the facts can always answer.
5. A scope inside `sys` goes the way of today too. That is rare, and these facts need no line.
6. The question takes a function that says whether this reader may see an address. It says yes to all until `keep-one-tree` brings rights for a place. It is asked **before** anything is counted, so the rows, how many there are, `next` and what nobody can read all leave out the same. It is no setting.
7. What goes into the trash loses its line in the transaction that takes in that commit, and gets it again when it comes back.

`crates/app` gets two things for this: the function that says what of a fact is searched, and one that gives the rows for some addresses at a commit, like a list and not like `get` (which adds the words of an approval, and refuses if one cannot be read). `crates/mcp` is given who answers `find`, as it is given the problems of a vault today. The rule stays there, and only the server knows an index.

**A trial** in Python and plain SQLite, invented words, busy computer. It is the search for the addresses alone, without the rows:

| | Reading each line | With groups of three letters | One save more | Size of `says` |
| --- | --- | --- | --- | --- |
| 5,000 facts of 2,900 letters | 7 to 19 ms | 0 to 16 ms | 0.03 ms | 21 MB |
| 20,000 facts of 2,900 letters | 19 to 68 ms | 0 to 53 ms | 0.03 ms | 83 MB |
| 20,000 facts of 9,600 letters | 36 to 227 ms | 0 to 226 ms | 0.06 ms | 204 MB |

The groups help only if hardly anything has the word, and never with one or two letters. So we begin **without** them. What would change that: in our own build, one `find` in 20,000 facts takes more than 50 ms.

The file gets larger by about the text of the space. That is the price, and 5.1 measures it with the first building. **Rejected: these texts in memory**, 83 MB for one space, and a server has many. **Rejected: only the places of 2.5 for the search of today.** Then a person waits no longer, but 64 agents share the same 15 answers a second.

**Measured on 28 December**, release build, 8 agents with 64 connections, invented facts of 2,900 letters, half of them pages. The Mac was busy with other work (load 11 to 30), so only the size of a difference says something. 2.9 measures again when it is quiet.

| | 5,000 facts, two runs | 20,000 facts |
| --- | --- | --- |
| One `find`, a common word | 12 and 10 ms, before 161 and 149 | **55 ms**, before 981 |
| One `find`, a rare part or none | 8 to 15 ms, before 140 to 272 | 37 to 41 ms, before 969 |
| 64 agents find: a person opens a page in | 6 and 8 ms, 95 % under 36 and 48. Before 123 and 83, under 336 and 526 | 5 ms, 95 % under 59. Before 219, under 996 |
| 64 agents find: answers a second | 239 and 202, before 12 and 13 | 52, before 1 |
| `index.db`, of it `says` | 29 MB, 16 MB, for 25 MB of facts | 111 MB, 65 MB, for 88 MB of facts |
| First building, alone | 3.5 and 6.0 s | 28 s |
| **While it is built, 64 agents find:** a person opens a page in | 61 and 117 ms, 95 % under 257 and 439 | **273 ms, 95 % under 1,553** |
| The building then takes | 6.7 and 16.5 s | **Not done after 77 s** |

- **55 ms is over the 50 ms above.** Groups of three letters would not help here, since a common word is in every fact. So nothing is added before the number is measured on a quiet computer.
- **Building beside many agents is bad in a large space.** Each `find` reads every fact then, and takes from the building what it needs. It happens at the first start and after each new format. What would help: fewer of these long reads at once while an index is built. That is not done, and it is the lead's choice whether it is needed for 0.1.

**What still reads the whole space:** `check`, because a reason can depend on the time of day and on every source, and `explain`, because it asks who rests on this fact, over all versions. Both take the line and the places of 2.5 now. Later 3.2 can answer who rests on a fact, and 3.3 most of `check`. Reading as of one commit, as in 3 above, was tried in 2.8, with 5,000 facts: `check` took 40 to 45 ms and not 66 to 69, `explain` 41 to 44 and not 69 to 76. It is not built, because a store has to be asked first which commit is its last.

**Can a row look different if fewer facts were read beside it?** The comparison in 2.7 found one case in 28,047 rows of 600 random stores, and there the old way was wrong. If `notes` was refused, `find` also read what was said about `notes/e`, and showed the words of its approval, which a list leaves out. It takes only the words of the fact itself now. Links to an address where several facts stood made no difference.

## Links and sources

- **By name.** We store under which words a link is looked for, not where it leads. For "who links here" we take the links with one of the names of this page, and ask the rule that readers use (`Link::leads`) for each. So nothing must be repaired when a page comes, goes or gets another title. **Rejected: store where it leads.** One new title could change thousands of lines.
- **By version.** `rests` leads to the id. Which page an address and a version mean is said by the one function that `keep-identity` puts into the contract. `addresses` only finds the candidates for it, and we compare no keys ourselves. The answer never changes for a version that exists. If the source is missing, the address stays, and the line is looked at again when something appears there.
- **Stale.** `moved` is set when a source gets another version. The chain is followed by a question that goes up or down in `rests`, and stops at circles by itself. With 100,000 lines, everything stale took 9 ms, and one page less than 1 ms. Nothing is stored about chains, so nothing about them can be old. `crates/core/src/staleness.rs` stays the rule, and the test compares both.
- What is not shown, such as a draft, is in `things` for the versions, and never leaves the module with its name.

## Past views

No function of the index takes a date. The reads with a date go to the store, as today. A test looks for rare words of a later version in every answer with a date. The numbers count too: "3 pages" as of June must be the number of June.

## Rights

The index can be reached only through a `Caller`, whose key was checked for this request, and each space has its own file. There are no rights for single pages today. If they come, this module is the one place to add them, because lists, search, links and counts all leave through it.

## News

Two addresses in the table of `describe-one-interface`:

- **`GET /v1/news`**: the open line, server-sent events, for all spaces that the browser is signed in to. A program with a key gets its one space.
- **`POST /v1/ask/news`** with `from` and `wait`: the way back. It gives the same events, with the same marks, in one answer.

Who changed what, for a list on the page, is the read `changes` of that plan. The news only say that it is time to read.

| Event | Holds | When |
| --- | --- | --- |
| `hello` | For each space where it stands | At once, so that the browser sees that the line works |
| `changed` | `space`, `upto`, `pages` with `id` and `key`, or `more: true` | After the index has it |
| `access` | `space`, `role` | The role changed |
| `ended` | `space` | Access is over |
| `again` | `space`, `upto` | The mark does not fit this store: forget and read again |
| `beat` | Nothing | Every 8 seconds. An event and not a comment, because a page cannot see comments |

- **The mark** (`id:` of an event, sent back as `Last-Event-ID`) holds each space with its commit and the role, and a word for the run of the server. The number of a commit alone is not enough: a store that was put back can go on past it. So after each start of the server the answer is `again`. A browser loses nothing by that, because it must sign in again anyway. A program reads everything once more. The role is in it so that a change is told although the line was broken.
- **Only the last event of a message has the mark.** With the mark on each event, a line that broke after the first one went on behind the others, and they were never told. An event without `id` leaves a browser the mark of before, so it hears the whole message again. `hello` therefore has no mark if something follows it at once.
- **A new cookie.** A browser that signs in to one more space gets a new cookie. Its open line ends without a word about access, and it comes back with the new cookie and its mark.
- **Joining.** A line keeps one number for each space: up to where it told. When it can write and 100 ms have passed, it asks what is newer. So nothing waits in a queue, and a slow reader costs nothing. The last 1,000 changes of a space are in a ring that all lines read. Who is further behind asks the store with `changed`, which knows moves too. The news do not need `heard` in the index.
- **A slow reader** is cut after 30 seconds by what we have today in `crates/server/src/line.rs`.
- **Access.** Each line looks each second whether its key and its login are still good, one look for all lines of a key, and once more before each message. `keys.db` is also changed by the command line, so a bell inside the server is not enough.
- **Places.** A line gives its place to work back as soon as it is open, like a request that waits today. At most 8 for each login.
- **Stopping.** The line ends at once, with a random `retry` between 1 and 5 seconds.
- **Held back by a network.** `X-Accel-Buffering: no` and no compression. If no `hello` came after 5 seconds, or nothing for 20, the client asks and waits instead, with the same marks.

**Rejected: WebSocket.** We send in one direction only, and it needs a dependency. **Rejected: the content in the news.** Then the right to read would have to be checked for each line and page, and an old message could show what was taken away. **Rejected: a queue for each line.** What would reverse the 100 ms: people say that others' changes come late.

After a restore the server was stopped, so every browser has to sign in again and holds nothing. `again` is for programs with a key.

**Built before the saved index.** The news need one thing of it: whoever hears of a change finds it. Today every read takes in what was saved before it, so that holds already. The ring asks the store by itself. Now the news are told only as far as the index is, and the ring itself may be ahead. The worker rings for them, and not the commit. The price: if the index cannot be written, for example because the disk is full, no news are told until it can. Nothing is lost by that, because the mark stays where it was.

## Cache on the server

The marks for reads belong to `describe-one-interface`. Its idea that the same commit means the same hash is **not** taken up here: an answer can also depend on the role and on the time, such as a day to look again. Keeping drawn pages by version, as in the proposal, waits until `measure-every-step` shows that drawing costs something.

## Risks

- [Index and rule differ] → the comparison with a fresh build and with `core`, in each run of the gate.
- [The first building takes long] → 20,000 pages took 13 seconds in Python with one thread. The Rust number is not known. It happens after a change of the format too, so task 5.1 measures it, and more than 20 seconds for 100,000 pages goes back to the lead.
- [A second file that can be full or broken] → it never stops a save, and removing it is always right.
- [Two ways for news] → both read the same function with the same marks, and one test changes between them at random.

## Order with the other plans

- After 1.1, 2.1 and 3.2 of `keep-identity` (`id` in `Record`: contract, shared suite, SQLite), and after 3.2 and 3.3 of `describe-one-interface`, which change `listing.rs` and `trash.rs` too.
- 7.2 of `keep-identity` also changes `listing.rs` and `editor.rs`. Whoever comes second does the part about the list. If that is this plan, its test for a moved page moves here.
- `describe-one-interface` writes `workspace.rs` in its 4.1 and 6.1, and we in 2.1. The three run one after the other, in any order.
- `describe-properties` changes `collections.rs` and `fields.rs` in `crates/core`. This plan never touches them. Its 5.1, the other side of a relation, waits for our part 2.
- The tools `explain` and `check` over MCP go on reading the store. If they use the index later, they need no commit from the model, because every read sees what was saved before it.
- The old app stays on its old addresses until it goes. They call the same functions.

## Decided for now

The owner said go on 27 December 2026. Both points stand as proposed, and they may still change them.

1. **Search:** signs do not count, and one or two letters are found only at the start of a word. The answer names the signs that it left out, so that "C++" does not look like a complete answer.
2. **After an update,** lists in a very large space say "is being prepared, 40%", while pages open and can be saved.

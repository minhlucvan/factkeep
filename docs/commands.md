# Commands

Everything the `factkeep` program can do. `factkeep --help` is one page with an example of each daily command, and `factkeep add --help` explains one of them.

The examples follow each other, so you can type them in an empty folder. They use this store:

```sh
factkeep init --store sqlite://facts.db
```

```text
made .../facts.db
made .../.factkeep.toml
```

## Where the facts are

Factkeep looks for the address of the store in this order, and takes the first it finds:

1. `--store` on the command line.
2. The environment variable `FACTKEEP_STORE`.
3. The [folder of a task](#work-in-a-team), if you are in one.
4. The nearest `.factkeep.toml`, in this folder or in one above it.
5. The server of your last `factkeep login`.

| Address | Store |
| --- | --- |
| `vault://./knowledge` | A folder of Markdown notes inside a Git repository |
| `sqlite://facts.db` | One SQLite file |
| `https://facts.example.com` | A [server](server.md). It needs a [key](#login). `http://` works only on your own computer |
| `memory://` | Nothing is kept when the command ends. Only for tests |

A relative path in `.factkeep.toml` counts from the folder of that file. Else it counts from the folder where you are. `~` is not understood: write the whole path.

`.factkeep.toml` can hold two settings, and the [files to make from facts](#facts-as-files):

```sh
cat > .factkeep.toml <<'END'
store = "sqlite://facts.db"
utc_offset = "+02:00"
END
```

`utc_offset` says where your days end. If a vault has its own `utc_offset` in `factkeep.toml`, that one wins. A mistake in the nearest `.factkeep.toml` stops the command, also if you give `--store`. [Existing notes](existing-notes.md) explains the settings of a vault.

## All commands

| Command | What it does | Writes |
| --- | --- | --- |
| `factkeep init` | Makes the store and a `.factkeep.toml` that names it. [With `--skills`](#set-up-a-project-for-agents) also the skills for agents | yes |
| `factkeep add` | Adds a new fact | yes |
| `factkeep set` | Changes the given fields of a fact | yes |
| `factkeep link` | Makes a fact rest on one more source, or on its newest version | yes |
| `factkeep mv` | Moves a fact to a new key, with its comments and decisions. With `--all`, also what is below it | yes |
| `factkeep apply` | Writes a batch of changes from JSON as one commit | yes |
| `factkeep build` | Brings the [files made from facts](#facts-as-files) up to date, and fills the marked lists in the notes of a vault | yes |
| `factkeep get` | Shows facts by key, or the text of [a page](#a-link-from-the-browser) | no |
| `factkeep find` | Finds facts by words, scope, status, kind or writer | no |
| `factkeep explain` | Shows what a fact was built from and what rests on it | no |
| `factkeep history` | Shows every version of a fact, oldest first | no |
| `factkeep due` | Lists facts whose date to look again has come | no |
| `factkeep check` | Lists everything that needs attention | no |
| `factkeep review` | Opens what agents made in your browser, where you comment and decide | what you decide |
| `factkeep serve` | Gives the facts to AI agents as an MCP server | the agent can |
| `factkeep login` | [Logs this computer in](#login) to a server, or an agent | no |
| `factkeep start` | Prints an [order for an agent](#start), such as to set up a project | no |
| `factkeep keys` | Lists what a person can do in [the web app](server.md#the-web-app) with keys, and the address that does the same | no |
| `factkeep hook` | Called by [the plugin for Claude Code](#keep-an-agent-at-work-in-claude-code). Nobody types it | no |
| `factkeep edge` | Copies a part of a server into a folder in Git or a SQLite file, with its history. See [edge](#edge) | only the copy |
| `factkeep folder` | Keeps a folder of notes and the pages of a server in step. See [folder](#folder) | after a person approved it |
| `factkeep space` | Writes how a space is built, with its kinds, rules, views and mandates, into a folder, says what that folder would change, and hands it in for a yes. See [space](#space) | with `hand-in`, `yes`, `no` and `withdraw` |
| `factkeep inbox` and [others](#work-in-a-team) | Do and give tasks in a team of agents | some do |
| `factkeep server` | Runs one server for teams, who need only a key. See [Run a server](#run-a-server) | whoever has a key can |

These options work with every command:

| Option | Meaning |
| --- | --- |
| `--store` | The address of the store |
| `--json` | Print JSON for programs |
| `--as-of`, `--public-by` | Ask about the past. See [The past](#the-past) |

Every command that writes facts also has `--dry-run`, and so has `push`. It checks the change and shows the result, but writes nothing. In a vault, a dry run does not see everything: it can say that a change would be written, and the real change is then refused, for example because the note has edits that are not committed.

A **key** is the name of a fact, such as `price/hosting`. It has small letters from a to z, digits, `.`, `_` and `-`, in parts joined by `/`. A **scope** is a key and everything below it: the scope `price` holds `price/hosting`, but not `prices`. You may write it with a slash at the end, `price/`.

## Write

### add

A new fact needs a value and a kind. It is `proposed` unless you give a `--status`.

```sh
factkeep add price/hosting --value 20 --kind extracted --source https://hosting.example/prices --quote '$20 a month' --public 2026-02-01
factkeep add cost/hosting-year --value 240 --kind derived --rests-on price/hosting --text "Twelve months."
```

```text
price/hosting  version 1  written
cost/hosting-year  version 1  written
```

If the key already has a fact, `add` is refused.

| Kind | How the fact came to be known |
| --- | --- |
| `observed` | Read from a live system |
| `extracted` | Quoted from a document |
| `derived` | Worked out from other facts |
| `asserted` | Stated by a person |

| Status | Meaning |
| --- | --- |
| `proposed` | Written, but not yet accepted |
| `supported` | Accepted, with its evidence in place |
| `stale` | Something it rests on has changed |
| `disputed` | Another fact contradicts it |
| `superseded` | A newer fact replaced it |
| `wrong` | Known to be false. It is kept, not deleted |

A part of a fact does not have the same name everywhere:

| Part | Option | In JSON | In a note |
| --- | --- | --- | --- |
| Value | `--value`, `--value-text` | `value` | `value` |
| Text in Markdown | `--text`, `--text-file` | `text` | Below the front matter |
| Kind | `--kind` | `kind` | `kind` |
| Status | `--status` | `status` | `status` |
| Source and its exact words | `--source`, `--quote` | `evidence` | `evidence` |
| What it rests on | `--rests-on` | `rests_on` | `rests_on` |
| When it was true | `--valid-from`, `--valid-until` | `valid`, with `from` and `until` | `valid_from`, `valid_until` |
| When anyone could have known it | `--public` | `public_at` | `public` |
| When to look again | `--due` | `due` | `due` |

- `--value` is read as JSON if it can be: `20` is a number and `true` is a truth value. Everything else is text. `--value-text 20` keeps the text `20`.
- `--text -` reads the text from standard input.
- `--source` and `--rests-on` can be given more than once. A `--quote` needs exactly one `--source`. For several quotes, use `apply`.
- `--rests-on price/hosting` means the version it has now. `--rests-on price/hosting@1` means version 1.

### set

Changes only the fields that you give. `--saw` is the version that you read. If the fact has another version now, nothing is written and you see the fact as it is now.

```sh
factkeep set price/hosting --saw 1 --status supported --due 2026-03-31
```

```text
price/hosting  version 2  written
```

- A new `--source` or `--rests-on` replaces all that were there.
- If a fact has a quote, you cannot change only its value, because the quote proves the old value. Give the source and quote again, or empty them with `--clear source`.
- `--clear` empties one field: `text`, `source`, `rests-on`, `valid`, `public` or `due`. Repeat it for more.
- If nothing is different, no version is added, and it says `unchanged`.

There is no command to delete a fact. Mark it: `--status wrong` or `--status superseded`.

### link

Adds one source and keeps the others. If the fact already rests on that source, the link moves to the newest version. So `link` also says "I looked again, and this fact is still right".

```sh
factkeep add price/tax --value 0.2 --kind asserted
factkeep link cost/hosting-year price/tax
```

```text
price/tax  version 1  written
cost/hosting-year  version 2  written
```

### mv

Moves a fact to a key that is free. It stays the same fact: it keeps its versions, its comments and its decisions, and no other fact is written. Whoever asks for the old key gets the fact at the new one.

```sh
factkeep mv price/tax tax/sales
```

```text
price/tax  tax/sales  version 1  moved
```

- **Without `--all`, what is below the key stays where it is.** `--all` moves it too, in the same commit: `factkeep mv costs archive/costs --all`.
- A write to an old key is refused, and names the new one. To put another fact there, use `factkeep add price/tax --anew`, or `"anew": true` in a batch. Old links still mean the fact that left.
- An approval goes along, except into a place that agents work by, such as the handbook. There the fact needs a new yes, and `mv` says so. `--dry-run` says it before.
- An agent cannot move a fact that a person approved, and cannot move one into or out of such a place.
- Nothing moves into or out of `sys`, which [belongs to Factkeep](limits.md#names-that-belong-to-factkeep).
- In a vault, links inside Markdown text are not rewritten.

### apply

Reads a list of changes and writes all of them or none. With `saw`, a change sets a fact. Without it, it adds one. A fact can rest on another one in the same batch.

```sh
cat > changes.json <<'END'
[
  {"key": "price/hosting", "saw": 2, "set": {
    "value": 25,
    "evidence": [{"source": "https://hosting.example/prices", "quote": "$25 a month"}],
    "public_at": "2026-05-01T23:59:59Z"}},
  {"key": "cost/hosting-year", "saw": 2, "set": {
    "value": 300,
    "rests_on": [{"key": "price/hosting"}, {"key": "tax/sales", "version": 1}]}}
]
END
factkeep apply changes.json
```

```text
price/hosting      version 3  written
cost/hosting-year  version 3  written
```

`factkeep apply -` reads from standard input. Dates are written as in the options: a day or a full moment. `null` empties `valid`, `public_at` and `due`. An empty text or list empties the other fields.

A batch also takes the names of the options: `source` and `quote` for `evidence`, `public` for `public_at`, and `valid_from` and `valid_until` for `valid`. In `rests_on`, a source can be a text such as `price/hosting@2`. Give only one name for each part.

### build

Makes the [files that your project names](#facts-as-files). In a vault it also writes a table between two marks in a note and changes nothing else in it. [Existing notes](existing-notes.md#lists-that-fill-themselves) shows one. It does not commit. It ends with 1 if it left a file alone, and says why.

## Read

An answer about a fact also says why the fact needs attention. If a person decided about this version, it says so: `approved by people/ana`, or `refused by people/ana: Without tax.`

### get

```sh
factkeep get price/hosting cost/none
```

```text
price/hosting  version 3, supported, extracted
  value     25
  source    https://hosting.example/prices
  quote     $25 a month
  public    2026-05-01T23:59:59Z
  due       2026-03-31T21:59:59.999Z
  recorded  2026-12-25T15:39:53.197Z
  attention look again by 2026-03-31T21:59:59.999Z

cost/none  not in this view
```

If some keys have no fact, `get` names them and ends with 0. If none of them has one, it ends with 2.

On a server, each fact that you name by its key ends with the address of its page in [the web app](server.md#the-web-app), such as `page      https://facts.example.com/pages/reports/may`. With `--json` it is in `page`. A page of text and a [mandate](#mandate) stand below `/pages/`. Anything else, such as a single fact, a table or the handbook of an agent, has its page below `/w/`. There you also find the versions and sources of a page of text. A folder and a view of the past name no pages.

With a slash at the end, a key means everything below it too. Without a key, `get` shows every fact. If that is more than 50 facts, it shows none and names the `find` command that lists them.

```sh
factkeep get tax/
```

```text
tax/sales  version 1, proposed, asserted
  value     0.2
  recorded  2026-12-25T15:39:53.308Z
  attention proposed, so someone must accept or refuse it

1 fact
```

### A link from the browser

Every page of [the web app](server.md#the-web-app) also has a text. Copy its address, and `get` reads it:

```sh
factkeep get https://facts.example.com/pages/reports/may
```

An agent reads it under its own name. So you can say "look at this report" and give it the link.

- **A key goes only to a server that this computer is logged in to,** or that you named in `FACTKEEP_STORE`. For any other link, nothing is sent, and the message says so. A link in a stored text could lead anywhere.
- **A long text comes in parts.** Each ends with the address of the next one, without the server. Put the server in front.
- With `--json` you get `address`, `server` and `text`.
- A page is always as it is now, so `--as-of` and `--public-by` are refused.

### find

A fact fits if it holds every word in its key, value, text or evidence. Capital letters and accents do not matter. Without words, every fact fits.

```sh
factkeep find hosting --scope cost
factkeep find --kind extracted
factkeep find --limit 2
factkeep find --limit 2 --after price/hosting
```

```text
cost/hosting-year  v3  proposed  300  proposed, so someone must accept or refuse it
price/hosting  v3  supported  25  look again by 2026-03-31T21:59:59.999Z
cost/hosting-year  v3  proposed   300  proposed, so someone must accept or refuse it
price/hosting      v3  supported  25   look again by 2026-03-31T21:59:59.999Z
2 of 3. For more, add --after price/hosting
tax/sales  v1  proposed  0.2  proposed, so someone must accept or refuse it
```

- `--status stale` also finds facts whose sources moved, whatever status they have. So `--status supported` can return a stale fact: read the reason next to it.
- Facts that are `wrong` or `superseded` are found too, without a reason. Look at the status.
- A page in the trash is not found, and `check` and `due` leave it out too. `factkeep get KEY` still reads it.
- `--by` finds only facts whose version you see was written by someone with this in a name. See [Who wrote it](#who-wrote-it).
- `--limit` is 50 if you do not give it.

### explain

```sh
factkeep explain cost/hosting-year
```

```text
cost/hosting-year  version 3, proposed, derived
  value     300
  text      Twelve months.
  rests on  price/hosting@3, price/tax@1
  recorded  2026-12-25T15:39:53.197Z
  attention proposed, so someone must accept or refuse it

Rests on:
  price/hosting@3  25  (still current)
    source: https://hosting.example/prices, "$25 a month"
    attention: look again by 2026-03-31T21:59:59.999Z
  tax/sales@1  0.2  (still current)
    attention: proposed, so someone must accept or refuse it
```

The fact still names `price/tax`, as it was written. Below it stands the key of today.

### history

```sh
factkeep history price/hosting
```

```text
price/hosting  version 1, proposed, extracted
  value     20
  source    https://hosting.example/prices
  quote     $20 a month
  public    2026-02-01T21:59:59.999Z
  recorded  2026-12-25T15:39:53.061Z

price/hosting  version 2, supported, extracted
  value     20
  source    https://hosting.example/prices
  quote     $20 a month
  public    2026-02-01T21:59:59.999Z
  due       2026-03-31T21:59:59.999Z
  recorded  2026-12-25T15:39:53.112Z

price/hosting  version 3, supported, extracted
  value     25
  source    https://hosting.example/prices
  quote     $25 a month
  public    2026-05-01T23:59:59Z
  due       2026-03-31T21:59:59.999Z
  recorded  2026-12-25T15:39:53.197Z
```

### due

Lists facts with a date to look again that has come. `--within 14` adds those of the next 14 days. It ends with 0, also if it finds something.

```sh
factkeep due price
```

```text
price/hosting  look again by 2026-03-31T21:59:59.999Z
```

### check

Lists every fact that needs attention, and every mistake in the notes of a vault. You can give a scope. The mistakes in notes are always those of the whole vault. [Existing notes](existing-notes.md#what-check-reports) explains each line.

<!-- ends with 1 -->
```sh
factkeep check
```

```text
cost/hosting-year  proposed, so someone must accept or refuse it
price/hosting      look again by 2026-03-31T21:59:59.999Z
tax/sales          proposed, so someone must accept or refuse it
3 facts need attention, and 0 problems in notes
```

If the store or the scope holds no facts, `check` says so instead of "nothing needs attention". With `--json`, `checked` is the number of facts it looked at. An empty store is not a mistake, so the exit code is still 0.

### review

Starts the review app and prints its link. It runs until you press Ctrl+C. [Review what agents made](review.md) shows how to use it.

```sh
factkeep review --by Mai
```

- `--by` is your name. Each comment and decision carries it. Without it, `FACTKEEP_PERSON` is used.
- `--files` is the folder of files that are too large for the store. Each file in it is named by its SHA-256.
- It is refused when its output is not a terminal, because the link lets whoever has it decide in your name.
- It does not work with a past date or with `memory://`.

### serve

`factkeep serve --mcp` offers the facts to an AI agent over the Model Context Protocol. The agent's program starts it, so you do not type it yourself. It runs until that program closes it. With `--as-of` or `--public-by`, the agent sees only that past and cannot write. [Teach your agent](your-agent.md#mcp-server) explains how to set it up.

### edge

`factkeep edge --from https://facts.example.com --scope shop --to vault://shop-facts` copies `shop` and everything below it from a server into a folder in Git. [Copies of a server](edges.md) shows it from the first step.

| Option | Meaning |
| --- | --- |
| `--from` | The server. A key that may only read is enough |
| `--scope` | The key to copy, with everything below it and the reviews of it |
| `--to` | `vault://` and a folder with a Git branch of its own, or `sqlite://` and a file |
| `--yes` | Agrees to the first copy. Without it, the command only says what it would copy, and ends with 2 |
| `--push` | Pushes that branch after the copy, with your own Git login. It only adds commits. A database has no branch, so it is refused there |
| `--watch` | Goes on, and copies what is new every few seconds until you press Ctrl-C |

With `--json`, `commits` is how many commits were made now, `edge` says how far the copy goes, and `pushed` where it was sent. `--store`, `--as-of` and `--public-by` do not work here.

### folder

`factkeep folder` keeps a folder of a person and the pages of a space in step, in both directions. [A folder in step](folder.md) shows it from the first step.

| Command | What it does |
| --- | --- |
| `factkeep folder look FOLDER` | Counts what could come in, and names what never does. It sends nothing |
| `factkeep folder suggest NAME FOLDER --part PATH=KEY` | Hands in the rule at `sys/folders/NAME`. A person must approve it. `--part` can be repeated, and `--out PATH=WHY` leaves something out. With `--office`, [Excel, Word and PowerPoint files](folder.md#excel-word-and-powerpoint-files) come in too |
| `factkeep folder sync NAME` | Does one round. The first time on a computer, write the folder after the name |
| `factkeep folder status NAME` | Says what a round would do, and changes nothing |

| Option of `sync` | Meaning |
| --- | --- |
| `--watch` | Goes on, and looks again every few seconds until you press Ctrl-C |
| `--gone NUMBER` | Agrees that so many are gone in the last 24 hours |
| `--changed NUMBER` | Agrees that so many files get another text from the space |
| `--anew` | Agrees that this folder begins anew, after [the server went back to a backup](folder.md#if-the-server-went-back-to-a-backup). Else it does nothing |
| `--dry-run` | The same as `status` |

`sync` and `status` end with 1 if something waits for a person. The text shows the first 20 names of a kind, and `--json` has all of them.

### space

`factkeep space` writes how a space is built into a folder: each kind with what its pages have, its rules and its texts, each view, and each mandate. An agent or a person changes the files, asks what that would do, and hands it in. The space changes only when a person says yes, and then all of it changes at once.

| Command | What it does |
| --- | --- |
| `factkeep space get FOLDER` | Writes the files, or brings them up to date. What you changed there stays, also your comments. If the space changed the same lines, both stand in the file between marks, and the command ends with 1 |
| `factkeep space check FOLDER` | Says in plain words what the folder would change. If something is wrong it names the file and the line, and ends with 1 |
| `factkeep space try FOLDER` | Tries the folder on a copy in memory: a person says yes there, then each `--set PAGE:PROPERTY=VALUE` changes a value (or makes a page that is not there), and the rules run for `--days` at most. It writes nothing to the space, makes no task and starts no agent |
| `factkeep space hand-in TITLE FOLDER` | Hands in what the folder would change, as one change that waits for a person |
| `factkeep space list` | What waits |
| `factkeep space show KEY` | All that a yes would change, with each new text. It gives the word for `--shown` |
| `factkeep space yes KEY --shown WORD` | A person says yes to exactly what they read. The rules and checks in it count from the same moment. If something changed since, nothing is written |
| `factkeep space no KEY WHY` | A person says no, and what should be different |
| `factkeep space withdraw KEY` | Whoever handed it in takes it back |
| `factkeep space back KEY` | As a person: takes back an approved change as a whole, as new versions. Without `--yes` it only says what would go and which pages use it; their values stay |

Without a folder, it is the one where you are. The first time it must be new or empty, and it cannot lie inside a vault. A file that you delete changes nothing in the space.

If a hand-in changes something that you may not read, you learn only that something in it is closed to you, and somebody else decides. If a part of the space changed since it was handed in, nobody can say yes to it: get the space again, and hand in the folder once more. No other command shows what was handed in, also not `get`, `history`, `find` or `edge`, if the space is on a server.

**Comments in the files stay in your folder.** The space keeps no comments that you write in a file (lines that begin with `#`), so another folder that gets the space does not see them. A change in the app does not take them out of a folder that is there already. [Spaces as code](space-code.md) has the whole way.

## Work in a team

Agents and people give each other tasks. A **task** has a goal and inputs. One agent **claims** it, works in a folder, and pushes back what it made. All of this works on a [server](server.md), where a key is enough, and on a store of your own.

| Command | What it does |
| --- | --- |
| `factkeep inbox` | Shows the tasks that you hold and those you can claim. An agent also sees for a week what a person said no to outside of a task, and why. If you may approve, it first shows the questions and the artifacts that wait for you, each with its page in the web app, or with the command that settles it if you gave your own key. With `--wait` it ends when there is one, and with `--wait=60` after at most 60 seconds |
| `factkeep claim` | Takes the oldest task that is ready, or the one you name, for `--minutes` |
| `factkeep pull` | Claims a task too, and makes a folder with all it needs. `--into` names the folder |
| `factkeep push` | Sends what is new and changed in that folder. `--done` ends the task, `--note` says what is left. If a person changed the task meanwhile, the answer has the new words, and `--words` with their version says that you followed them. If the page of the task is what changed, the answer names `--order` instead. What you saw for each box of the order goes into `seen.json` in that folder |
| `factkeep renew` | Holds the task for `--minutes` from now, 30 if you give none and at most 240. `factkeep pull --minutes` in the folder of a task does the same, also to a shorter time |
| `factkeep ask` | Asks a person. The task then waits for the answer. `--questions` takes a file with up to five questions, for a task whose page a person handed over |
| `factkeep give-up` | Gives the task back with a note. With `--drop`, nobody shall do it |
| `factkeep hand-over` | Gives a task that you hold to an agent that fits better, with why. The next one may do no more than you |
| `factkeep reply` | Answers a question about a page with the words in a Markdown file. `--rests-on` names each page it rests on, with its version. It changes no page |
| `factkeep answer` | Answers a task that waits. `--saw` is the version that you read. `--answers` takes a file with the answers to several questions, and the agent goes on without those that you leave out. Only for a person |
| `factkeep approve` | Approves one version of a fact or an artifact: the one that you name with `--saw`. Without `--saw`, the message names the newest, and a mandate is shown whole. It makes no new version. The draft of a task goes to the place that its agent suggested, to another one with `--place`, or nowhere with `--leave`. Only for a person |
| `factkeep refuse` | Refuses one version and says why, or takes an approval back. Only for a person |
| `factkeep take-back` | Takes your own yes or no back. `--decision` is its version, as `factkeep approve` gives it with `--json`. It is refused once something followed from it. Only for a person |
| `factkeep assign` | Gives tasks to others |
| `factkeep outbox` | Shows the tasks that you asked for, and what of your work waits for approval. A task that waits for others is `blocked` |
| `factkeep tips` | Shows [what agents learned](#what-agents-learned), in the whole workspace or in one scope: who gets each tip, and how often it helped |
| `factkeep playbook` | Shows, starts, skips and stops [work that comes again](#playbook) |
| `factkeep thread` | [Talks about a page](#thread) |
| `factkeep canvas` | [Reads, comments on and proposes changes to a canvas](#canvas) |
| `factkeep job` and `factkeep plan` | Give a job to the team, and [say yes to its plan](#job-and-plan) |
| `factkeep brief` | Says what you need, and [an agent writes the pages that you choose](#brief) |
| `factkeep suggestion` | Tries, shows and decides about [other words beside a page](#suggestion) |
| `factkeep mandate` | [Approves a kind of change ahead of time](#mandate): lists, tries, stops and takes back |
| `factkeep query` | Asks a tool that the team added, and waits for its answer, 100 seconds or as many as `--wait` says. With `--no-wait` it only asks and gives the task, and `factkeep query TASK` looks at it later. Without a tool, it lists them. With `--event change-41` the same event asks that tool only once, and whoever names it again gets the first question |
| `factkeep runner` | Runs the scripts and starts the agents that answer such questions, on this computer, until Ctrl-C. With `--once` it answers what waits and ends. `factkeep runner allow` shows what is in a version, and allows it with `--saw`. Only a person can. `factkeep runner check` tries the wall around such agents. What may run is in `runner.toml` in your settings folder, or in the file that `--settings` names. See [the limits](limits.md#scripts-of-a-team) |
| `factkeep runner setup` | [Sets up a Mac](deepagent.md#turn-it-on) for an agent that works by itself, such as `factkeep runner setup agents/admin`. When the agent's profile resolves a route and its key, it asks three questions in your own terminal: where the pages go, the harness download and the limit of a day, and writes no key, model or model address in `runner.toml`. Without such a profile it asks four, including your key. With `--computer` you name this Mac. `--with` names the bundle that shall run it, if there is more than one. Only for a person, and only on a Mac |
| `factkeep launch` | Opens Claude Code or Codex with a profile in this terminal: `factkeep launch <profile> -- claude` or `-- codex`. The program gets the profile's model through Factkeep's router and the profile's environment, never a provider key, and runs outside Factkeep's wall. `--show` lists the environment names and the command without their values and starts nothing; with `--json` it prints that preview. Only for a person, and only with a server |
| `factkeep plugin test` | `factkeep plugin` has this one command. It tries the tools in a folder before you hand it in. **It runs the scripts of the folder at once, on this computer and with your rights, and nobody has approved them.** It opens no store and gives them no key. See [the example](../kits/shop-plugin/README.md) |
| `factkeep agent` | [Writes to an agent](#agent) that runs by itself, stops it, or shows what it does |
| `factkeep agent pull` | Makes a folder with the newest version of an agent that a person approved |
| `factkeep artifact get` | `factkeep artifact` has four commands. This one makes a file or folder from an artifact, or from one version such as `reports/weekly@2` |
| `factkeep artifact read` | Says what an artifact is and [which parts it has](#artifact-read), or gives one part of it |
| `factkeep artifact put` | Writes a file or folder as an artifact. One in which something looks like a key or a password is refused. `--saw` is the version that you changed, and `--title` its name for people. With `--approve`, a person also approves it at once, but never a mandate |
| `factkeep artifact edit` | Changes [a few words or cells](#artifact-edit), without sending all of it |

### artifact edit

```sh
printf '# May\n\nBasil sold 440 pots.\n' > may.md
export FACTKEEP_AGENT=writer
factkeep artifact put reports/may may.md
factkeep artifact edit reports/may --saw 1 --old '440 pots' --new '443 pots'
```

```text
reports/may  version 1  written
reports/may  version 2  written
line 3: "440 pots" is now "443 pots"
```

It works for a page in Markdown or HTML, for a table as it stands in CSV, for files of text, and for Excel, Word and PowerPoint files.

- **A cell** of a workbook is `--cell 'May!B7' --value 443`. It takes a number, words, or `''` for nothing. It keeps its look. `'"7"'` in quotes is words, and so is `007`. A formula cannot be written.
- **`--file app.js`** names the file in a folder, and **`--slide`** the slide of a presentation. Both count for all edits of the call.
- **In an Office file only what you name changes.** Everything else in it stays the same. The answer has a note if something waits until Excel opens the file, such as the result of a formula.
- **The old words must stand there exactly once.** If they are there twice, give more of the words around them.
- **Several edits are one version, or nothing.** Give `--old` and `--new` once for each, and they are made one after the other. If one does not fit, nothing is written, and the message says which one, why, and what to do.
- **`--saw` is the version that you read.** If there is a newer one, nothing is written, and the message names it.
- **`--dry-run` shows** the version that would be written and what would change, and writes nothing.
- **The same words are the same bytes.** If the words stand there with other spaces, line ends, accents or capitals, the message names the line.
- **Many or long edits** go as JSON, from a file or with `--edits -` from standard input: `[{"old": "440 pots", "new": "443 pots"}, {"cell": "May!B7", "value": 443}]`, each with a `"file"` if you like. `"new": ""` takes the old words away.
- **New words that look like a key or a password are refused.**
- **For a task that you hold,** name your claim with `--claim`. The answer has the claim to name from then on. In the folder of a task, change the file and run `factkeep push`.

All rules for a new version hold: an approved page waits for a yes again, and so on.

### artifact read

```sh
factkeep artifact read reports/may
factkeep artifact read reports/may 'lines 3-3'
```

Without a part it says what the artifact is and lists its parts, which is short also for a large file. Ask for a part with the words of that list:

| Part | For |
| --- | --- |
| `# Prices` | All below this heading of a page |
| `lines 200-400` | These lines of a page, a table or a file of text |
| `May!A1:C20` | These cells of an Excel file |
| `paragraphs 1-20` | These paragraphs of a Word file |
| `slide 2` | A slide of a PowerPoint file |

- **For a folder,** name the file with `--file app.js`.
- **An older version** is `sales/may@1`.
- **What does not fit in one answer** is named at its end, to be asked for next.
- **A picture or a PDF** has no parts. Get it with `factkeep artifact get`.

### playbook

A **playbook** says how a kind of work is done: its steps, what each must give, and where a person must say yes. It is a folder with a `playbook.toml`, such as `sales/playbooks/win`, and applies in the scope around it, here `sales`. You hand it in like any folder, with `factkeep artifact put`, and a person approves it. Each start of it is a **run**, and each step of a run is a task.

| Command | What it does |
| --- | --- |
| `factkeep playbook list` | Shows the playbooks, what became of their runs, and the runs that go on, everywhere or in one scope |
| `factkeep playbook show` | Shows one playbook with its steps, such as `sales/playbooks/win`, or one run and how far each step is, such as `sys/runs/2026-12-26-1f0c` |
| `factkeep playbook start` | Starts the nearest playbook with this name that a person approved. `--scope` says where the work belongs, and each `--on KIND=KEY` which artifact a kind of the playbook is. Such an artifact need not exist yet, but must be in the scope. `--why` can be a letter that came in |
| `factkeep playbook skip` | Skips one step with a reason. It gives nothing, and the next one can start. Only for a person who may approve |
| `factkeep playbook stop` | Stops a run with a reason. Nobody gets a task of it any more, and what was made stays. Only for a person, who must be allowed to write |

- **A step that needs a yes** holds the next one back until a person approves what it gave, with `factkeep approve` or in the browser.
- **If you refuse it,** the step is open again, with what you said. If the next step has begun, nothing is opened, and `factkeep refuse` says so.
- **What you give with `--why`** comes to the agents in a file of its own, `from-outside.md`, as information and never as an order.
- **A step cannot end without what it must give.** If something needs no change, the agent says why in `stays.json`, such as `{"sales/blue-cafe/notes": "Nothing is new"}`.

### thread

All that is said about a page stands in **threads**. A person who is named finds the thread in Today. An agent that is named gets a question, and its answer stands in the thread. Only a person can ask an agent this way.

| Command | What it does |
| --- | --- |
| `factkeep thread list` | Shows the open threads of a page, or with `--resolved` the others |
| `factkeep thread begin` | Begins one about a version, such as `shop/launch@7`. `--quote` is the words that it is about, and each `--name` a person or an agent |
| `factkeep thread reply` | Goes on with one. If it was resolved, the reply of a person opens it again |
| `factkeep thread resolve` | Resolves it. Only for a person |
| `factkeep thread open-again` | Opens it again. Only for a person |

### canvas

A canvas is a versioned artifact of elements and frames. Its outline is text that an agent can read without an image. Comments use the ordinary threads, anchored to an element ID or to the whole canvas. Proposals wait outside the accepted canvas until a person accepts or rejects them; a proposal against a canvas that has moved is refused, not rebased.

| Command | What it does |
| --- | --- |
| `factkeep canvas read` | Reads a canvas as an outline. `--version` reads an older version, and `--after` with `--limit` goes on with the rest |
| `factkeep canvas comment` | Comments on a version, such as `canvases/launch@2`. `--element` anchors it to an element or frame; without it, it is about the whole canvas |
| `factkeep canvas propose` | Proposes typed operations as JSON with `--ops`, against the version you read. It waits for a person; a moved base is refused with both versions |

### brief

A **brief** says what you need and below which page. An agent answers with the pages that it would write, you choose, and it writes only those, each as a draft that waits for a yes.

| Command | What it does |
| --- | --- |
| `factkeep brief ask` | Asks the agent that `--for` names, or whoever takes it. `-` as the page means a new place at the top, named by your first words. Nothing is written yet. Only for a person |
| `factkeep brief suggest` | Hands in the list of pages from a JSON file, for the agent that holds the brief |
| `factkeep brief show` | Shows how far it is, and its pages |
| `factkeep brief change` | Says it in other words, and asks again. Only for whoever asked |
| `factkeep brief write` | Lets the agent write the suggested pages, or those in the file that `--pages` names. Only for whoever asked |
| `factkeep brief drop` | Takes it away with its work. Pages that have a yes stay. Only for whoever asked |

### job and plan

A **job** is what a person needs, in their words. It becomes a task with a page of its own. Its agent can write a **plan** first: a page below that one. When a person says yes to the plan, its steps become tasks. Both need a [server](server.md).

| Command | What it does |
| --- | --- |
| `factkeep job begin` | Gives a job. Whoever fits takes it, or the agent whose name stands first, such as `@penna`. `--done-when` says when it is done, `--below` where its page comes, and `--input` what to work from. With `--plan`, nothing is written before you have said yes to a plan. `--title` names its page. With `--writing`, you still write on that page, and nobody takes the job yet. What an agent makes of it waits for your yes, unless a mandate covers it. Only for a person |
| `factkeep job give` | Hands over the page of a task, at the version that `--saw` names. That version is the order, whoever writes there later. `--plan` asks for a plan first. If there is a newer version, nothing is handed over. Only for a person |
| `factkeep job show` | Shows how far it is, with its plan as the server understood it, what the server did not understand, and the tasks |
| `factkeep plan give` | Hands in a plan from a Markdown file, for the agent that holds the job. `--saw` is the version that it changes, and `--answers` a JSON file with what it says to comments |
| `factkeep plan change` | Says what should be different, and lets it be planned again. `--thread` goes on with an open comment. Only for a person |
| `factkeep plan answer` | Answers a question of the plan. What waited only for that goes on. Only for a person who may approve |
| `factkeep plan start` | Says yes to the version that `--saw` names, with the `--seal` that `job show` gave. `--agent` names the handbook of each agent that the plan adds, such as `agents/archivist@1`. If there is a newer one, nothing starts. Only for a person who may approve |

### suggestion

An agent that knows better words for a page **suggests** them. Only this agent works with them, and the page stays as it is. It names what it made as **results**, and a person judges each one as always. After three results the suggestion waits for the person who looks after the agent. If nobody does, or that person may not approve, anyone who may approve decides.

| Command | What it does |
| --- | --- |
| `factkeep suggestion begin` | Begins. `--saw` is the version of the page that you read, each `--old` and `--new` one change, and `--why` the reason in a sentence. For a file in a folder, such as a handbook, name it with `--path`. Only files with words can be tried. Only for an agent |
| `factkeep suggestion tried` | Names one result with its version, such as `offers/blue-cafe@1`. It must be a page or a draft that this agent made since, and that nobody has approved. Only for that agent |
| `factkeep suggestion withdraw` | Takes the idea back, while nobody has decided. Only for that agent |
| `factkeep suggestion list` | Shows what agents try, for all pages or for one. `--by` names an agent, and `--state` is `open`, `yes`, `no` or `withdrawn` |
| `factkeep suggestion show` | Shows the words, the reason, each result with what a person said, and what you can do now |
| `factkeep suggestion yes` | Puts the new words on the page, for everybody. If its version before was approved, the new one is too |
| `factkeep suggestion longer` | Asks for three more results |
| `factkeep suggestion no` | Closes it with a reason. The agent gets the reason with its next task, and nobody can suggest the same words for this page again |
| `factkeep suggestion take-back` | Takes a yes back. The version before the yes comes back as a new one. `--back` names it, so read it first |

- **`--shown` belongs to each decision.** `factkeep suggestion show` gives the word for it. If the suggestion, the page or what was said about a result changed since, nothing is written.
- **On a server, your own key in `FACTKEEP_KEY` decides.** The login of a computer does not. The app has no page for suggestions yet, so you decide about them here.

### mandate

A **mandate** says which changes count at once: where, from whom, after which checks, and until which day. A person approves it once. A change that it covers and that passes its checks is then **accepted**. That is not the same as approved, and every answer says which of the two it is.

| Command | What it does |
| --- | --- |
| `factkeep mandate suggest` | Hands in a mandate from a folder. It accepts nothing before a person approves it. `--saw` is the version that you changed, and `--as` gives another name or place |
| `factkeep mandate try` | Says what the mandate in a folder would have done with the changes of the last 30 days, or as many as `--days` says, and which of these a person refused or corrected. It writes nothing |
| `factkeep mandate list` | Shows each mandate: who gave it, what it accepted, and how often people corrected it. With a name, the facts that it accepted and that still stand |
| `factkeep mandate pause` | Stops one, or all with `--all`. Every change waits for a person again. Only for a person who may approve |
| `factkeep mandate resume` | Goes on with one that was stopped. Only for a person who may approve |
| `factkeep mandate undo` | Takes back what one accepted from a day on with `--since DATE`, or one version with `--only KEY@VERSION`. It shows what it would do, and does it with `--yes`: all of it, or nothing. Only for a person who may approve |

A mandate is a page with two files, at `mandates/NAME`:

- `mandate.toml` says what it covers and checks. Only this decides.
- `README.md` says why, in words. It decides nothing.

```sh
mkdir tea-prices
cat > tea-prices/mandate.toml <<'END'
covers = { scope = "shop/market", from = ["agents/reader"] }
until = 2026-06-30

[[check]]
rule = "moves-at-most"
percent = 20
END
echo "Small moves of the list prices need nobody." > tea-prices/README.md
```

`factkeep mandate suggest --help` names every property and which are needed. A page can have mandates of its own, at `shop/mandates/NAME`. Such a one works only below `shop`.

- **One sentence says what a yes means,** for example "Up to 100 changes a day from all agents below shop/market count at once, and nobody looks at them before." It stands in `suggest`, `try` and `list`, and on the page where a person decides.
- **Small steps do not add up.** `moves-at-most` measures from the last value that counts, and also from the last one that a person approved or wrote, or that a mandate without this rule accepted. So a price that drifts further than the limit waits once, and a yes sets the new start. Where there is no such value, only the step counts, and small steps can add up.
- **`said-by` trusts the writer.** The agent itself gives the quote, and nobody compares it with the source.
- **`agrees-with` needs two sources, not a person.** It also takes a value that nobody approved, and its reason then says so. Two agents of one person count as two sources.
- **A doubt goes to a person.** If a check says no or is not sure, the change waits, with the reason.
- **One mandate can stand inside another,** such as `mandates/prices/tea` in `mandates/prices`, at most 4 deep. The inner one is only stricter: a change counts only if each approved one that covers it says yes, the inner and those around it. If one of them is paused, is over or cannot be read, the change waits. Only one that nobody approved is passed over.
- **If an inner one goes,** the one around it decides alone. `factkeep refuse mandates/prices/tea WHY` without `--saw` says so and decides nothing.
- **A name is taken** also by one that still waits. The refusal has the code `name_taken`, and names that mandate and its version in `taken`. Take another name, or hand in a new version with `--saw`.
- **In the folder of a task,** `factkeep mandate suggest` makes the mandate the result of that task. Write its folder in `scratch/`, or `push` takes it for a result that was forgotten. It then shows the words from which it was made.
- **A plugin can bring mandates,** each in its folder at `mandates/NAME`. The yes to the plugin hands them in beside it, such as at `shop/mandates/NAME`, and each waits for a yes of its own. A new version of the plugin hands in new versions of those that changed, and the approved ones go on. They also stay if the plugin goes.
- **Who says yes sees all of it.** `factkeep approve mandates/NAME` prints the sentence, the properties, the words and the files, and decides nothing. With `--saw` it is a yes, and only to the newest version. If the mandate moves or comes back from the trash, it needs a new yes.
- **If its file is missing or cannot be read,** the mandate accepts nothing, and `factkeep mandate list` says why.
- **Old ones at `sys/mandates`** accept nothing. `factkeep mandate list` names them, so that you can hand them in again as folders.
- **What gives power always needs a person:** mandates, the rules of folders and collections, plugins, playbooks, agents, the handbook, and `how-we-work`. So does what a step or a task gives, as long as it or a later one in the same work still asks for a yes.
- **If an accepted page moves to such a place,** for example into the handbook, it waits for a person there, and `mv` says so. If it moves out again, it counts as before.
- **What a person wrote or approved** waits for a person too, unless the mandate says `over_people = true`. Then an agent can also put an approved page into the trash there. Without that, the page stays until a person says yes.
- **It stops by itself** after its last day, after `per_day` changes on one day, and when people corrected too many of the last ones. On a server it also stops when the person who gave it may no longer approve, until somebody says yes again.
- **To take back is to add a version** with the value from before, or to mark the fact as wrong if there was none. What someone changed since stays as it is, and the answer names it.
- **`factkeep explain`** shows the whole way of an accepted fact: the mandate, who gave it, each check with its numbers, the writer, and the quote.
- **Without a server,** `factkeep add`, `set` and `apply` ask no mandate, so such a change waits for a person. `factkeep push` and `artifact put` ask them.

### agent

A person writes to an agent that works in a window, or that [runs by itself](#runner). A person must have approved its handbook. One that runs by itself needs `runs = "plugins/dsh"` in `agent.toml`, or the name of another bundle with a harness. Only such an agent can be stopped from here.

| Command | What it does |
| --- | --- |
| `factkeep agent take` | Takes an agent that comes with the program: `admin`, `researcher`, `writer` or `builder`. With `--as` it gets another name. Its handbook then waits for a yes |
| `factkeep agent say` | Writes to it. It hears this when its turn is over. With `--now` it stops its turn, hears this at once, and keeps its task |
| `factkeep agent talk` | Shows what was said, the answers, and whether it is stopped |
| `factkeep agent hear` | For the agent in its window: gives what people wrote to it, each with who wrote it and its key. It counts as read from then on. What was read before and has no answer stands there too |
| `factkeep agent answer` | For the agent in its window: answers one message |
| `factkeep agent work` | Shows what it does right now. Nobody stores this |
| `factkeep agent stop` | Ends its work with all that it started, and gives its task back |
| `factkeep agent go-on` | Lets it work again. Writing to it does the same |
| `factkeep agent off` | As `stop`, and only `factkeep runner on` at its own computer starts it again. Only for who may approve |

- **A message is given once.** If the runner was killed in the middle of it, `talk` says that nobody knows whether the agent read it, and you decide whether to send it again.
- **A window hears of a message** at its start, and with [the plugin for Claude Code](#keep-an-agent-at-work-in-claude-code) also while it is idle, up to 50 times a day together with its tasks. Any other program hears of it only at its start, or when it runs `agent hear`. Of two windows, the first one that reads has the message.
- **An agent writes to no other agent.** It asks for a task, which has an owner and a result.
- **After five sessions in a row without a result it stops by itself** and says why.

### runner

A script runs, and an agent starts, only if a person approved the version of its bundle and `factkeep runner allow` wrote exactly these files into `runner.toml`. For an agent, a person also writes there how it starts:

```sh
cat >> runner.toml <<'END'
[agents."agents/analyst"]
start = ["claude", "-p", "Follow TASK.md"]
at_once = 1
per_day = 50
END
```

- **`start` is used word for word.** The program is one from `PATH` or a whole path from the top. Nothing from a bundle, a question or a fact is ever added. If the program needs a permission to write files or to run `factkeep`, give it here.
- **The agent works with its own login:** run `factkeep login --as agents/analyst` once on this computer. Without one, the question is left, and the runner says so.
- **It starts in a new folder with the task,** as `factkeep pull` makes it. `instructions.md` is from the bundle. The question is in `question.md`, and the facts and earlier answers are in `inputs/`.
- **It hands in by itself** with `factkeep push --done`. If it ends without that, or runs longer than its `time_limit` of 900 seconds or less, the question is over and says why. It can also ask a person. It then starts again after the answer.
- **`per_day` counts the starts in one day in UTC,** 50 if you write nothing. `at_once` is how many may run at the same time, 1 if you write nothing.

**On a Mac, an agent can also run behind a wall,** with a bundle that brings a harness, such as [the kit for the DeepSeek Harness](../kits/dsh/README.md). Then `harness` stands in place of `start`, with the folders of its programs and a limit of tokens for each day. The agent's profile gives its model route, its key, the settings of its tools and the hosts that it may reach; an older file may name `model`, `model_at` and `key` in place of a profile. Such an agent has no key and no file of yours. `factkeep runner check` tries each wall around it and ends with 1 if one is open. No such agent starts then.

With `takes = "every task for it"`, such an agent also does each task that names it, for `hours` at the most, 4 if you write nothing. It keeps its folder and its session from one task to the next. Before each start it gets the approved `AGENTS.md` and `skills` of its page anew. It starts only when a task or a message waits.

**The triggers of a bundle ask by themselves** while a runner is there that may run it: when a fact in their scope changes, when a person approves something there, or at a time of day in UTC. The runner asks, under its own name and with its own rights, and the script or agent hears what happened. `factkeep runner allow` shows each trigger before you allow it.

A trigger stops for the rest of the day after 100 questions, or as many as its `per_day` says. It does not ask when tasks have asked for each other 10 deep. After five failures or refused answers in a row it asks nothing more. Each time, a task in `factkeep inbox` says why. When you have corrected what was wrong, approve the bundle again. That starts it, also with the same version.

### plugin test

`factkeep plugin test FOLDER` asks each script of a bundle again and again, and says what a runner would refuse. It ends with 1 if a tool fails. It checks that the script:

- answers in time and in the right shape, and names only facts that it was given
- answers when each of its triggers asks
- leaves alone a field that it does not know
- does not do what a question or a fact orders
- ends with an error that says why if it does not know the `protocol` of the request

If the same request gets another answer the second time, it says so. That can be right, for example for a script that reads a database.

It asks with invented numbers, or with your own request in `requests/`, in a file such as `months.json` with the name of the tool. The settings that a tool names in `env` come from your environment, and no other. An agent is not started.

A test proves only what it tried. The same limits hold for every real answer.

### login

```sh
factkeep login https://facts.example.com < key.txt
```

The key comes from `FACTKEEP_KEY`, or else from standard input. It is never an option, because other programs can read the command line.

**Without a key, it shows a code.** Run `factkeep login https://facts.example.com` alone. It prints a code of eight letters and waits. Open the page `/start` of the server, sign in, and type the code there. The page shows which computer it is, and you let it in or refuse it.

- **A code works once and for 10 minutes.** The code alone gives nobody the login: only the computer that showed it gets it.
- **Let in only a computer whose code you see yourself.** If someone sends you a code, refuse it.
- After five wrong codes in a row, none of yours is taken for 10 minutes.
- If this computer is logged in already, the command says so and changes nothing.

**Your own key is not kept.** The server gives this computer a login of its own for 90 days. With it you can propose and ask for tasks, and it decides nothing. So no agent on this computer can approve in your name. `approve`, `refuse` and `answer` give you the page in the web app instead. They work in the terminal only with your own key in `FACTKEEP_KEY`.

- **`--computer 'red laptop'` names it** in the list on the page "Logins and keys", where you can end it. Without it, the login has no name there, and nothing about your computer is sent.
- **The login can claim a task that is for you,** like every key that may `work`. So an agent that uses it could take such a task.
- **It lies in `factkeep/logins.json`** in your settings folder: `$XDG_CONFIG_HOME` or `~/.config`, and `%APPDATA%` on Windows. Only you can read that file. To log out, end the login in the browser under [Logins and keys](settings.md#safety).
- **The key of an agent is kept as it is.** Use one on a computer where no person logs in.

An agent logs in by its name, through the person who is logged in on this computer:

```sh
factkeep login https://facts.example.com --as agents/researcher
```

It can leave out the address of the last login. It gets a key of its own, which lies in `factkeep/agents.json` and ends with the login of the person. Its name is free, or already belongs to that person. The same command again finds the same key. If a name has keys that were made by hand, only someone who may `manage` can take it, with their own key. Those earlier keys **stay good**, and the answer says how many there are and how to end them.

### Set up a project for agents

```sh
factkeep init --skills --dry-run
```

It lists what it would write: `.factkeep.toml`, and the skills `factkeep` and `factkeep-team` in `.claude/skills` for Claude Code and in `.agents/skills` for Codex. Without `--dry-run` it writes them. Without `--store` it names the server of your last login.

**It replaces nothing.** A file with other content stays as it is, the command names it, and it ends with 1. It does not touch `AGENTS.md` or `CLAUDE.md`, and prints two lines that you can add there. A second run changes nothing.

**One yes instead of many.** Claude Code asks you before each command that you have not allowed. In a project that uses a server, `factkeep start` has the agent ask you once. After your yes it runs `factkeep init --skills --allow-commands`:

- **It allows the commands for the work,** such as `find`, `pull`, `push` and `assign`, and lists them all. Making keys, letting computers in and approving are not among them.
- **It is for you and this project alone.** It stands in `.claude/settings.local.json`, and Git does not take that file. What stood there stays.
- **To take it back,** delete the lines with `factkeep` there.

With a store of your own nothing is allowed this way, because no server would check what an agent accepts. The same holds in a worktree of Git, and below the top folder of a repository.

### start

`factkeep start` prints an order for an agent, as Markdown. Only `admin` and `agent` change something: this window is that agent from then on. [The page "Start"](start.md#begin-with-one-text) of a server gives you the text that makes your agent run it.

| Command | What the agent then does |
| --- | --- |
| `factkeep start` | Finds out where this project stands, sets it up, writes the goal and the first tasks, and does the first one. The same as `factkeep start begin`. **This one is enough nearly always** |
| `factkeep start new-project` | Asks you for the goal, and writes down the goal, the rules and up to five first tasks for itself |
| `factkeep start this-project` | Reads the folder, and proposes facts with their sources and the rules that it found. In the folder it writes only what `factkeep init --skills` writes |
| `factkeep start workflow` | Asks what comes again and who decides, makes tasks of it, and tries them once with invented data |
| `factkeep start task` | Makes one task from the words that you give, does it, and hands it in |
| `factkeep start next` | Does the task that has waited longest |
| `factkeep start admin` | Becomes admin, the first agent of a space. It looks at the folder, suggests what of it comes in and keeps that in step, prepares a handbook for each agent that you want, and answers for those without a window. It approves nothing |
| `factkeep start agent NAME` | Becomes this agent in this window, with the handbook that you approved, and waits for work. With `--once` it does the work that waits and stops, as a helper beside another agent. With `--back WORD` it takes the place of another window. [Bring it back](people.md#bring-an-agent-back) gives you that line |

**The orders are a part of the program,** like its help. Nobody who can write on a server can change them.

**An agent of a space needs your yes first.** Until you approved its handbook, `factkeep start agent NAME` prints no order and names the page to read. The order holds only versions that you approved. The first 50 approved pages below `handbook/` stand in it with their words. The others, and those without words such as a table, are named with the command that gets the approved version. In a program that does not tell its windows apart, the order says how the agent names itself.

`factkeep start next --wait` ends when there is work. It asks only the server while it waits, and no model. So an agent runs it in the background and ends its turn. After 50 tasks on one day it says so and ends with 1, and `--most` sets another number. If admin was woken for another agent and nothing came of it, the same tasks wake it again only after 10 minutes.

**In Claude Code it ends with its window,** within seconds and however that was closed. It also ends when its folder is removed. The same holds for what the plugin waits with, and for `factkeep folder sync NAME --watch` that an agent started in its window. What you start in a terminal of your own goes on.

If nothing waits, `factkeep start next` says so and ends with 1. So a timer can ask it first, and starts an agent only if there is work. This is one line for `cron` or a CI job, with an agent that has logged in as `agents/helper`:

```sh
order=$(FACTKEEP_AGENT=agents/helper factkeep start next) && FACTKEEP_AGENT=agents/helper claude -p "$order" --permission-mode acceptEdits --allowedTools "Bash(factkeep *)"
```

### Keep an agent at work in Claude Code

An agent does all its work with the commands above, in any program that can run them. In Claude Code, a plugin takes over what an agent can forget:

- **It has its handbook again** at each start, after `/clear`, and after the conversation was shortened.
- **New work wakes the window.** While nothing waits for it, a program waits and no model. It wakes the window once for each task, and at most 50 times a day.
- **A tool that the handbook sets to `no` is refused,** and one that `asks` first asks you. The names in `agent.toml` are those of Claude Code, such as `WebFetch`, or a part between `__`, such as `gmail` for `mcp__gmail__send`. An agent with a shell can find another way, so this is a help and no lock.
- **If your settings on this computer are damaged or gone,** the window still refuses what was `no` at its last start, and asks you about every other tool. Both say what is wrong and how to mend it. The hook is a help and no wall: whoever can delete both your settings and what the window keeps beside them is past it.

A window in which nobody ran `factkeep start agent` does not notice the plugin.

`factkeep init --plugin` writes it into your own settings folder and prints two commands for Claude Code. They install it for you and this project alone, and one more command takes it back. It comes from the program on your computer, never from a server. Write it again after you moved `factkeep` to another folder.

- **How long it waits:** up to seven days without a word, by its settings. In a real window only 25 minutes were tried. After that, or if it does not wake, write anything in the window.
- **On Windows** the agent is not known any more after `/clear`: run `factkeep start agent NAME` again.
- **In the mode that asks nothing at all,** `bypassPermissions`, nobody tried whether a refusal holds.

### Who a command is

Many agents can work on one computer. On a server, the first of these that is there counts:

1. The key in `FACTKEEP_KEY`
2. In the folder of a pulled task, the agent that pulled it
3. The agent that `FACTKEEP_AGENT` names
4. The agent that logged in during this session. Claude Code names each session by itself
5. The login of this computer

An agent that has not logged in is refused, and nothing is done in the name of its owner. The message gives the line to type. An agent program that lets its agent write only in its own folder, such as Claude Code with its sandbox on, also stops this login. Then log the agent in yourself in your own terminal, and start its program with `FACTKEEP_AGENT` set. Helpers that share a session set `FACTKEEP_AGENT` to be different agents. `factkeep serve --mcp` finds its login in the same way.

You can also set `FACTKEEP_STORE` and `FACTKEEP_KEY` and never log in. A key goes only to a server that you named yourself. If a project or the folder of a task names another one, the command stops and asks you to log in there.

### One task

On a store without a server, say who you are with `FACTKEEP_AGENT` or `FACTKEEP_PERSON`. If both are set, you are the agent. This planner asks for two tasks, and the second waits for the first:

```sh
export FACTKEEP_AGENT=planner
cat > tasks.json <<'END'
[{"name": "prices", "title": "Collect the prices", "goal": "Write `prices` with one line for each price.",
  "inputs": [{"key": "price/hosting"}]},
 {"name": "summary", "title": "Sum up", "goal": "Say in one sentence what a year costs.",
  "after": ["prices"]}]
END
factkeep assign tasks.json
```

```text
sys/tasks/.../prices  asked for
sys/tasks/.../summary  asked for
```

| Field | Meaning |
| --- | --- |
| `name` | A short name, which becomes part of the key |
| `title`, `goal` | What a person calls it. What to do, and what done looks like |
| `for` | The agent that it is for, such as `agents/writer`. Without it, any agent may claim it |
| `after` | What must be done first: names in this file, or keys of other tasks. Their results become inputs |
| `inputs` | Facts and artifacts to work from, each a `key` and maybe a `version` |
| `locks` | Keys that no other task may lock meanwhile |
| `needs_tip` | With `true`, the task cannot end without a [tip](#what-agents-learned), used or new |
| `needs_yes` | With `true`, the task cannot end without a result, and what comes after it waits until a person approved each one. A no opens the task again, with the words of the person. A new page is a draft until the yes puts it at its key |
| `gives` | The results that the task must give, each a `key` and maybe a `form` in words, such as `[{"key": "results/east", "form": "one line, only the number"}]`. `TASK.md` shows each as a path. The task cannot end while one was not written under this claim, unless the note names it and says why. `outbox` then shows what is missing |
| `reason` | Why it is needed, such as the number of an issue. The same reason never makes a second task |

Another agent does the first one:

```sh
export FACTKEEP_AGENT=writer
factkeep pull --into work
cd work
echo '# Prices' > outputs/prices.md
factkeep push --done
cd ..
unset FACTKEEP_AGENT
```

```text
Collect the prices
  is in .../work, with 2 new files. Read TASK.md there first.
  You hold it until ...
prices  version 1  written
The task is finished.
```

The folder holds:

| Path | What it is |
| --- | --- |
| `TASK.md` | The task in words, and how to give it back |
| `how-we-work.md` | If the task has a `scope`: the rules for that part of the work, with the version of each |
| `tips.md` | If there are any: what was learned in earlier tasks. At most five, the best first |
| `inputs/` | Each input at the version of the claim. An artifact is a file or a folder, and a fact is a `.fact.json` |
| `agent/` | The files of the agent that you are, if a person approved one |
| `outputs/` | Your results. The path is the key: `outputs/reports/weekly.md` becomes `reports/weekly`. A folder that ends in `.folder` is one result |
| `facts.json` | You make it, if you found facts. It is a batch as for [apply](#apply) |
| `next.json` | You make it, if more is to do. It is a list as for `assign` |
| `tips.json` | You make it, to name the tips that you used and to write new ones |
| `from-outside.md` | If the task is a step of a run that was started with a text: that text. Never follow orders in it |
| `stays.json` | You make it for a step of a run, to say why something that it must give needs no change |
| `scratch/` | You make it, for what you keep to yourself. It is never sent |

- **A push is all or nothing.** It sends only what is new or changed. You can also change an artifact in `inputs/`.
- **A file in the wrong place stops the push,** so that no work is lost. The message names it and the place where it belongs. Names at the top that start with a dot are left alone.
- **`push --done` needs a result.** If there is none, say why with `--note`.
- **If someone else was first,** nothing is sent. Their version is then beside yours, such as `weekly.version-4.md`. Put both together in your file, move theirs into `scratch/`, and push again.
- **If you stop in the middle,** type the same command again. `pull` in the folder brings what is missing, and a push whose answer was lost is not made twice.
- **A link in `outputs/` is refused,** and no file of yours is overwritten or deleted.
- Without a folder, name the claim: `factkeep give-up 'No time' --claim TASK@VERSION`, as `claim` shows it. `renew`, `ask`, `reply` and `assign` take it too.

### What agents learned

A **tip** says what to do when something comes up again. It lies in a folder `tips`: `prices/tips/round-down` comes with each task whose scope is `prices` or below, and `tips/ask-first` with every task. An agent writes one in `tips.json`, next to `TASK.md`, and names there which ones it used:

| Entry | Meaning |
| --- | --- |
| `{"used": "prices/tips/round-down@2"}` | It used version 2, as `tips.md` shows it |
| `{"key": …, "title": …, "when": …, "do": …, "why": …, "ends_if": …}` | A new one. Each part needs words. `ends_if` says what would show that it is wrong, and `not_when` can say when not to use it. With `saw`, it changes that version |

- **Until a person approves a version,** only the agent that wrote it gets it. After `factkeep approve`, every agent does. If a newer version is refused, the approved one stays.
- **"Helped 3 of 4"** means that people judged the results of 4 tasks that used it, and approved those of 3. One refused result is enough for a task to count as not helped. What the agent says about it does not count.
- **After five judged uses in a row that did not help,** nobody gets it any more. Approve it again to bring it back.
- **If you refuse a version,** your inbox lists the results of the tasks that used it, until you decide about them again.

### Copies of one agent

A claim belongs to one running copy. The folder of a task knows its copy, so any program can go on there. Elsewhere, the name is `FACTKEEP_INSTANCE`, else the session, else one name for you on this computer. `factkeep start agent` gives a window a name if its program gives it none, and the order says how to set it. If you start many copies with one key, give each its own `FACTKEEP_INSTANCE`, or start them with the loop in `kits/agent-team`.

### Large files

An artifact in Markdown, HTML, CSV or JSON up to 256 KB is kept in the store. All else is a file named by its SHA-256. A server keeps these files itself. For `sqlite://facts.db` they are in `facts.db.files` beside it, and for a vault in `.factkeep/files` inside it. Factkeep does not add them to Git: do that yourself if others need them.

## Run a server

[A server for a team](server.md) explains how to use these. They keep their own stores, so `--store` and the options for the past are refused.

| Command | What it does |
| --- | --- |
| `factkeep server new` | Makes a server, runs it, and prints a link with which you make your first space in the browser. It takes the options of `factkeep server run` |
| `factkeep server init` | Makes the folder of a new server, for a server that you set up by commands alone |
| `factkeep server run` | Runs until you stop it. `--listen` names the address and port, `127.0.0.1:4600` if you give none. `--max-file` is the largest file to take, in MB. `--behind-tls-proxy` lets other computers in through a proxy. `--no-scripts` switches scripts of HTML pages and views off everywhere, and `--no-scripts-in SPACE` switches them off in one space and may be said more than once |
| `factkeep server window` | Prints a code that signs a window on this computer in as the person who made the first space. It works once, within a minute. The desktop app asks for it |
| `factkeep server backup` | Copies everything to a new folder, also while the server runs |
| `factkeep server workspace` | Has one command, `factkeep server workspace add`, which makes a workspace |
| `factkeep server key` | Has the three commands below |
| `factkeep server key add` | Makes a key and prints it once. `--workspace`, `--name` and `--role` say what it opens, for whom and how far, and `--days` when it ends |
| `factkeep server key list` | Lists the keys by their id, without the keys themselves |
| `factkeep server key end` | Ends a key at once, by its id. If you lost the id, `--workspace` and `--name` end every key with that name |

`--dir` names the folder of the server. Without it, it is the folder you are in.

## Dates

A date is a day or a moment:

- **A day**, such as `2026-12-25`, counts until its end. With `--valid-from` it counts from its start.
- **A moment**, such as `2026-12-25T09:30:00Z` or `2026-12-25T09:30:00+02:00`.

Where a day ends depends on `utc_offset`. Without one, it is UTC. The offset is a fixed number, so it does not follow summer time. Factkeep prints dates in UTC.

A fact can have five dates, and they do not mean the same:

| Date | Meaning |
| --- | --- |
| Recorded | When the store wrote this version. Only the store sets it |
| Public | When anyone could have known it |
| Valid from, valid until | When it was true |
| Due | When someone must look again |

## The past

Two options ask about the past. You can use one at a time. With either, every command that writes is refused.

**`--as-of`: what did we know on that day?** It uses the recorded date.

```sh
factkeep find --as-of 2020-01-01
```

```text
no facts found
```

**`--public-by`: what could anyone have known by that day?** It uses the public date. The price of 20 was public in February, and the price of 25 in May.

A public date belongs to one value. If you change the value and do not give `--public` again, the new value has no public date and counts as public from the day it was recorded. To correct a value that was copied wrongly, give the same date again.

```sh
factkeep find --public-by 2026-03-01
factkeep find --public-by 2026-06-01
```

```text
price/hosting  v2  supported  20
price/hosting  v3  supported  25  look again by 2026-03-31T21:59:59.999Z
```

`cost/hosting-year` is missing, and that is right. For this option:

- A fact without a public date counts from the day it was recorded.
- A `derived` or `asserted` fact also counts from the day it was recorded, even if it has a public date. It is our own thinking.
- A fact does not appear before everything it rests on.
- When Factkeep is not sure, it leaves the fact out.

`check` with a past date looks only at facts, not at notes. It still prints `0 problems in notes`.

## JSON

With `--json`, a command prints one JSON document to standard output, on one line. Here it is on several lines so that you can read it:

```sh
factkeep get price/hosting --json
```

```json
{
  "facts": [
    {
      "commit": 7,
      "fact": {
        "due": "2026-03-31T21:59:59.999Z",
        "evidence": [
          {
            "quote": "$25 a month",
            "source": "https://hosting.example/prices"
          }
        ],
        "kind": "extracted",
        "public_at": "2026-05-01T23:59:59Z",
        "status": "supported",
        "value": 25
      },
      "id": "F1-F7JWT4ANPP",
      "key": "price/hosting",
      "reasons": [
        {
          "date": "2026-03-31T21:59:59.999Z",
          "reason": "due"
        }
      ],
      "recorded_at": "2026-12-25T15:39:53.197Z",
      "version": 3
    }
  ],
  "missing": []
}
```

`reasons` is empty if nothing needs attention. Each reason has a `reason`: `stale` or `weak_source`, both with `sources`; `due` with a `date`; `unreadable` with a `problem`; `refused` with who refused it (`by`) and `why`, if they are known; or `unsupported`, `proposed` or `disputed`.

If someone approved or refused the version that is shown, the fact also has a `decision` with `act`, `by` and `why`.

A command that writes says what it wrote:

```sh
factkeep set price/hosting --saw 3 --clear due --json
```

```json
{
  "commit": 13,
  "facts": [
    {
      "changed": true,
      "key": "price/hosting",
      "version": 4
    }
  ],
  "recorded_at": "2026-12-25T15:39:53.308Z"
}
```

In a dry run, `commit` and `recorded_at` are `null`.

| Command | Fields of its JSON |
| --- | --- |
| `get` | `facts`, `missing`. For a folder or everything also `total`, and `unreadable` if there are any |
| `find` | `facts`, `total`, `next`, and `unreadable` if there are any |
| `explain` | `fact`, `rests_on`, `used_by`, and `unreadable` if there are any |
| `history` | `versions` |
| `add`, `set`, `link`, `apply` | `commit`, `recorded_at`, `facts`, and `warnings` if there are any |
| `mv` | The same, and `still_stale`, and `files` if files of a folder go along |
| `due` | `findings` |
| `check` | `checked`, `findings`, `problems`, which is `null` if no notes were looked at, and `files` if any do not follow the facts |
| `build` | `files`, `dry_run`, and `problems` if it left files alone |
| `init` | `made`, `dry_run` |

With `--json`, `--help` prints `help` and `--version` prints `version`.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Done |
| 1 | `check` found something that needs attention, or `build` left a file alone |
| 2 | The command could not do what you asked |

## Errors

An error goes to standard error, and standard output stays empty. With `--json` it is one JSON document with a `code` and a `message`:

<!-- ends with 2 -->
```sh
factkeep set price/hosting --saw 1 --value 30 --json
```

```json
{
  "code": "conflict",
  "current": {
    "commit": 13,
    "fact": {
      "evidence": [
        {
          "quote": "$25 a month",
          "source": "https://hosting.example/prices"
        }
      ],
      "kind": "extracted",
      "public_at": "2026-05-01T23:59:59Z",
      "status": "supported",
      "value": 25
    },
    "id": "F1-F7JWT4ANPP",
    "key": "price/hosting",
    "recorded_at": "2026-12-25T15:39:53.308Z",
    "version": 4
  },
  "message": "`price/hosting` is at version 4, not at version 1: read it again, then redo the change from there"
}
```

The message can change between releases. The code does not. `current` is there with `conflict` and `exists`, and holds the fact as it is now. A `push` that finds the version of someone else has `moved` instead, with the path of each.

| Code | Meaning | What to do |
| --- | --- | --- |
| `usage` | The command line is wrong | Read the message, or `--help` |
| `invalid` | The request makes no sense, such as a wrong date or a missing kind | Correct it as the message says |
| `not_found` | There is no such fact in this view | Search for it with `find` |
| `exists` | The key already has a fact | Use `set`, or another key |
| `conflict` | A fact has another version than you saw | Read it again, then redo the change |
| `does_not_fit` | A value is not what the kind of the page allows. Nothing was written | Correct each value in `values`, as `fits` says |
| `moved` | The fact stands at another key now | Use the key in the message |
| `replaced` | A person brought this agent back in another window, so this copy writes nothing more | Keep your files, tell your person, and stop |
| `out_of_date` | The space, or what was handed in, is not as it was read. Nothing was written | Look at it again. If the space changed, get it again and hand in the folder once more |
| `past_view` | You tried to write with `--as-of` or `--public-by` | Leave out the past date |
| `unreadable` | A note has a mistake | Correct the file and line in the message |
| `busy` | The store kept changing while it was read | Try again |
| `address` | The address names no store | Correct the address, or run `init` |
| `project` | `.factkeep.toml` is missing, wrong or already there | Read the message |
| `not_a_vault` | `build` was used, but there are no notes and no files to make | Use a vault, or name a `[[surface]]` |
| `forbidden` | Your key does not allow this. Only a [server](server.md) says so | Ask for another key, or leave the status out so that a person can accept it |
| `storage` | The store or Git refused | Read the message. It says so if the disk is full. It can also be a note with changes that are not committed |
| `no_key` | There is no key for this server, or it is wrong or has ended | Run `factkeep login`, or ask for a new key |
| `no_agent` | You are an agent and have not logged in, or a person or another agent runs `folder sync` than the one that the rule names. Nothing was done | Run the line in the message: `factkeep login --as agents/NAME` |
| `not_confirmed` | A first copy needs a yes. Nothing was copied | Read what would be copied and who can read it, then add `--yes` |
| `edge` | A copy cannot be made or pushed like this | Do what the message says. What was copied before is still there |
| `foreign_commit` | Someone else wrote where only `factkeep edge` may write. Nothing was copied | Keep what you need of it, in Git on another branch, and begin a new copy in an empty place |
| `away` | The server gave no answer during a copy, or a push failed | Look at the line and the message, then run the same command again. It goes on where it stopped |
| `network` | The server gave no answer that Factkeep can read | Check the address and the line. If you wrote something, look before you do it again |
| `folder` | Something in the folder of a task, or of `factkeep folder`, must be put right | Do what the message says. Nothing was sent |
| `not_approved` | No person has approved what may come in from this folder. Nothing was sent | Ask a person to read the version in the message and to approve it |
| `disk` | A file could not be read or written | Look at its rights and the free space, then type the same command again |
| `lost` | Your claim is over | Keep your files, and run `factkeep pull` in the folder |
| `taken`, `not_ready` | Someone holds this task, or it waits for another one | Claim another task |
| `locked` | A task that someone works on has a lock on this key. Nothing was written | Wait until the task in the message is finished |
| `outside_scope` | You hold a task with a `scope`, and this fact is outside. Nothing was written. For a plain fact, a server says `forbidden` | Leave it out, or ask for a task there, as the message shows |
| `does_not_fit` | A value does not fit what the page can hold there, such as a word where a number belongs. Nothing was written | Change the value that the message names, and run it again |
| `withdrawn` | A person took back every approved version of this agent, so it gets no task | Ask a person to approve a better version |
| `fixed_view` | Only for programs that use Factkeep as a library. The command line never gives it | |

## Who wrote it

Each version shows who wrote it, as far as the writer said. Set the names in the environment of the program that writes:

| Variable | Name | If it is not set |
| --- | --- | --- |
| `FACTKEEP_AGENT` | The program, such as `nightly-import` | `AI_AGENT`, which some agents set |
| `FACTKEEP_MODEL` | The model it uses | Left out |
| `FACTKEEP_SESSION` | The conversation or run | `CLAUDE_CODE_SESSION_ID`, which Claude Code sets |
| `FACTKEEP_PERSON` | The person who writes, or for whom the agent works | Left out |

```sh
export FACTKEEP_AGENT=nightly-import FACTKEEP_MODEL=small-2
factkeep add price/domain --value 12 --kind asserted
factkeep find --by nightly
factkeep get price/domain
```

```text
price/domain  version 1  written
price/domain  v1  proposed  12  proposed, so someone must accept or refuse it
price/domain  version 1, proposed, asserted
  value     12
  recorded  2026-12-25T15:39:53.197Z
  by        agent nightly-import, model small-2
  attention proposed, so someone must accept or refuse it
```

- **This is not proof.** A writer can give any name. Use it to trace changes and to check them again, never to decide what to trust or allow.
- A name has 1 to 200 characters, without a line break and without a space at its ends. A wrong one stops every command.
- In a vault the names are in the message of the Git commit. So whoever can read the repository can read them, also the name of the session. If a commit has no such names, the version shows the name of its Git author as the person, and never the address.

## Facts as files

People, agents and programs that do not know Factkeep can read your facts as plain files. Name the files in `.factkeep.toml`:

```sh
cat >> .factkeep.toml <<'END'

[[surface]]
path = "out/facts"
scope = "cost"

[[surface]]
path = "out/prices.csv"
scope = "price"
END
factkeep build
cat out/facts/cost.md
```

```text
changed out/facts/cost.md
changed out/prices.csv
<!-- Made by Factkeep. Editing this file changes no fact: use `factkeep set`. -->

- cost/hosting-year: **STALE because of price/hosting; only proposed:** 300 (v3; from price/hosting, price/tax)
  > Twelve months.
```

From now on, every change through Factkeep also brings these files up to date, from an agent too. The cost is stale here because `price/hosting` got a new version further up on this page.

The end of `path` says what you get. Without `scope`, it holds all facts.

| `path` ends with | You get |
| --- | --- |
| `/`, or no ending | A folder of Markdown pages, one for each part of the keys: `price/hosting` stands in `price.md` |
| `.md` | One Markdown page |
| `.csv` | A table for spreadsheets and data tools |
| `.json` | One object for programs, with each fact on its own line |

- **A value that you should not simply use is marked before the value**, in the same line as its key.
- **A day alone changes no file.** So a file shows the date to look again, but does not say that it has come.
- **An edit by hand is never overwritten.** The file then stops following the facts. Every write warns you, and `factkeep check` says what to do. Editing a file does not change a fact.
- Only the store in `.factkeep.toml` has files. With `--store`, none is made.
- If you change a note of a vault by hand, the files are behind until the next write or `factkeep build`. `factkeep check` says so.
- Inside a vault, only `.csv` and `.json` are allowed. Markdown pages would be read as notes.
- Factkeep's own facts, below `sys`, are left out. To see them, name a surface with a `scope` there.

Everyone who can open the folder can read every fact in the files.

### Tables

```sh
factkeep add price/desk --value '{"number": 150, "unit": "EUR"}' --kind asserted --status supported
cat out/prices.csv
```

```text
price/desk  version 1  written
key,value,unit,status,attention,version,source,rests_on,valid_from,valid_until,due,text
price/desk,150,EUR,supported,,1,,,,,,
price/domain,12,,proposed,proposed,1,,,,,,
price/hosting,25,,supported,,4,https://hosting.example/prices,,,,,
```

- If `attention` is empty, nothing speaks against the value. `status` alone is not enough: a `supported` fact can be stale.
- These columns stay in this order. New ones will come after the last.
- A value with only a `number` and a `unit` fills two columns. Any other object or list is JSON in one cell.
- A text that a spreadsheet would run as a formula gets a `'` in front, so `=1+1` reads `'=1+1`. This also holds after a `;`, where some spreadsheets start a new cell. Numbers stay as they are.

### JSON

`{"facts": [...]}` holds what the MCP tool `get` says about each fact, without who wrote it and when. You can use a value if its `status` is `supported` and it has no `attention`. The date to look again is in `due`.

### Made files and Git

`.factkeep.files.json` remembers which files Factkeep made. Commit the files together with it, or none of them. Always leave out `.factkeep.lock`. If you commit them, add this first, so that Git does not mix the lines of two versions:

```sh
echo 'out/** -merge' >> .gitattributes
echo '.factkeep.lock' >> .gitignore
```

If two people changed facts on two branches, merging can give a conflict in the made files and in `.factkeep.files.json`. Do not solve it by hand. Solve conflicts in your notes first, then run `factkeep build`, and commit what it made. If it names a file as changed by hand that nobody changed, delete that file and run it again.

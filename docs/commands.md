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
3. The nearest `.factkeep.toml`, in this folder or in one above it.

| Address | Store |
| --- | --- |
| `vault://./knowledge` | A folder of Markdown notes inside a Git repository |
| `sqlite://facts.db` | One SQLite file |
| `memory://` | Nothing is kept when the command ends. Only for tests |

A relative path in `.factkeep.toml` counts from the folder of that file. Else it counts from the folder where you are. `~` is not understood: write the whole path.

`.factkeep.toml` can hold two settings:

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
| `factkeep init` | Makes the store and a `.factkeep.toml` that names it | yes |
| `factkeep add` | Adds a new fact | yes |
| `factkeep set` | Changes the given fields of a fact | yes |
| `factkeep link` | Makes a fact rest on one more source, or on its newest version | yes |
| `factkeep mv` | Moves a fact to a new key, with the facts that rest on it | yes |
| `factkeep apply` | Writes a batch of changes from JSON as one commit | yes |
| `factkeep build` | Fills the marked lists in the notes of a vault | yes |
| `factkeep get` | Shows facts by key | no |
| `factkeep find` | Finds facts by words, scope, status, kind or writer | no |
| `factkeep explain` | Shows what a fact was built from and what rests on it | no |
| `factkeep history` | Shows every version of a fact, oldest first | no |
| `factkeep due` | Lists facts whose date to look again has come | no |
| `factkeep check` | Lists everything that needs attention | no |
| `factkeep review` | Opens what agents made in your browser, where you comment and decide | what you decide |
| `factkeep serve` | Gives the facts to AI agents as an MCP server | the agent can |
| `factkeep server` | Runs one server for teams, who need only a key. See [Run a server](#run-a-server) | whoever has a key can |

These options work with every command:

| Option | Meaning |
| --- | --- |
| `--store` | The address of the store |
| `--json` | Print JSON for programs |
| `--as-of`, `--public-by` | Ask about the past. See [The past](#the-past) |

Every command that writes also has `--dry-run`. It checks the change and shows the result, but writes nothing. In a vault, a dry run does not see everything: it can say that a change would be written, and the real change is then refused, for example because the note has edits that are not committed.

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

Moves a fact to a key that is free. The old key stays, is `superseded` and names the new one. Facts that rest on the old key get a new version that rests on the new one. Nothing moves into or out of `sys`, which [belongs to Factkeep](limits.md#names-that-belong-to-factkeep).

```sh
factkeep mv price/tax tax/sales
```

```text
tax/sales          version 1  written
price/tax          version 2  written
cost/hosting-year  version 3  written
```

In a vault, links inside Markdown text are not rewritten.

### apply

Reads a list of changes and writes all of them or none. With `saw`, a change sets a fact. Without it, it adds one. A fact can rest on another one in the same batch.

```sh
cat > changes.json <<'END'
[
  {"key": "price/hosting", "saw": 2, "set": {
    "value": 25,
    "evidence": [{"source": "https://hosting.example/prices", "quote": "$25 a month"}],
    "public_at": "2026-05-01T23:59:59Z"}},
  {"key": "cost/hosting-year", "saw": 3, "set": {
    "value": 300,
    "rests_on": [{"key": "price/hosting"}, {"key": "tax/sales", "version": 1}]}}
]
END
factkeep apply changes.json
```

```text
price/hosting      version 3  written
cost/hosting-year  version 4  written
```

`factkeep apply -` reads from standard input. Dates are written as in the options: a day or a full moment. `null` empties `valid`, `public_at` and `due`. An empty text or list empties the other fields.

A batch also takes the names of the options: `source` and `quote` for `evidence`, `public` for `public_at`, and `valid_from` and `valid_until` for `valid`. In `rests_on`, a source can be a text such as `price/hosting@2`. Give only one name for each part.

### build

Only for a vault. Writes a table between two marks in a note and changes nothing else in it. It does not commit. [Existing notes](existing-notes.md#lists-that-fill-themselves) shows one.

## Read

An answer about a fact also says why the fact needs attention.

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

### find

A fact fits if it holds every word in its key, value, text or evidence. Capital letters and accents do not matter. Without words, every fact fits.

```sh
factkeep find hosting --scope cost
factkeep find --kind extracted
factkeep find --limit 2
factkeep find --limit 2 --after price/hosting
```

```text
cost/hosting-year  v4  proposed  300  proposed, so someone must accept or refuse it
price/hosting  v3  supported  25  look again by 2026-03-31T21:59:59.999Z
cost/hosting-year  v4  proposed   300  proposed, so someone must accept or refuse it
price/hosting      v3  supported  25   look again by 2026-03-31T21:59:59.999Z
2 of 4. For more, add --after price/hosting
price/tax  v2  superseded  0.2
tax/sales  v1  proposed    0.2  proposed, so someone must accept or refuse it
```

- `--status stale` also finds facts whose sources moved, whatever status they have. So `--status supported` can return a stale fact: read the reason next to it.
- Facts that are `wrong` or `superseded` are found too, without a reason. Look at the status.
- `--by` finds only facts whose version you see was written by someone with this in a name. See [Who wrote it](#who-wrote-it).
- `--limit` is 50 if you do not give it.

### explain

```sh
factkeep explain cost/hosting-year
```

```text
cost/hosting-year  version 4, proposed, derived
  value     300
  text      Twelve months.
  rests on  price/hosting@3, tax/sales@1
  recorded  2026-12-25T15:39:53.197Z
  attention proposed, so someone must accept or refuse it

Rests on:
  price/hosting@3  25  (still current)
    source: https://hosting.example/prices, "$25 a month"
    attention: look again by 2026-03-31T21:59:59.999Z
  tax/sales@1  0.2  (still current)
    attention: proposed, so someone must accept or refuse it
```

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

`factkeep serve --mcp` offers the facts to an AI agent over the Model Context Protocol. The agent's program starts it, so you do not type it yourself. It runs until that program closes it. With `--as-of` or `--public-by`, the agent sees only that past and cannot write. [For agents](for-agents.md#mcp-server) explains how to set it up.

## Run a server

[A server for a team](server.md) explains how to use these. They keep their own stores, so `--store` and the options for the past are refused.

| Command | What it does |
| --- | --- |
| `factkeep server init` | Makes the folder of a new server |
| `factkeep server run` | Runs until you stop it. `--listen` names the address and port, `127.0.0.1:4600` if you give none. `--max-file` is the largest file to take, in MB. `--behind-tls-proxy` lets other computers in through a proxy |
| `factkeep server backup` | Copies everything to a new folder, also while the server runs |
| `factkeep server workspace` | Has one command, `factkeep server workspace add`, which makes a workspace |
| `factkeep server key` | Has the three commands below |
| `factkeep server key add` | Makes a key and prints it once. `--workspace`, `--name` and `--role` say what it opens, for whom and how far, and `--days` when it ends |
| `factkeep server key list` | Lists the keys by their id, without the keys themselves |
| `factkeep server key end` | Ends a key at once |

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

`reasons` is empty if nothing needs attention. Each reason has a `reason`: `stale` or `weak_source`, both with `sources`; `due` with a `date`; `unreadable` with a `problem`; or `unsupported`, `proposed` or `disputed`.

A command that writes says what it wrote:

```sh
factkeep set price/hosting --saw 3 --clear due --json
```

```json
{
  "commit": 8,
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
| `add`, `set`, `link`, `apply` | `commit`, `recorded_at`, `facts` |
| `mv` | The same, and `still_stale` |
| `due` | `findings` |
| `check` | `findings`, and `problems`, which is `null` if no notes were looked at |
| `build` | `files`, `dry_run` |
| `init` | `made`, `dry_run` |

With `--json`, `--help` prints `help` and `--version` prints `version`.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Done |
| 1 | `check` found something that needs attention. Only `check` uses this code |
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
    "commit": 8,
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
    "key": "price/hosting",
    "recorded_at": "2026-12-25T15:39:53.308Z",
    "version": 4
  },
  "message": "`price/hosting` is at version 4, not at version 1: read it again, then redo the change from there"
}
```

The message can change between releases. The code does not. `current` is there with `conflict` and `exists`, and holds the fact as it is now.

| Code | Meaning | What to do |
| --- | --- | --- |
| `usage` | The command line is wrong | Read the message, or `--help` |
| `invalid` | The request makes no sense, such as a wrong date or a missing kind | Correct it as the message says |
| `not_found` | There is no such fact in this view | Search for it with `find` |
| `exists` | The key already has a fact | Use `set`, or another key |
| `conflict` | A fact has another version than you saw | Read it again, then redo the change |
| `past_view` | You tried to write with `--as-of` or `--public-by` | Leave out the past date |
| `unreadable` | A note has a mistake | Correct the file and line in the message |
| `busy` | The store kept changing while it was read | Try again |
| `address` | The address names no store | Correct the address, or run `init` |
| `project` | `.factkeep.toml` is missing, wrong or already there | Read the message |
| `not_a_vault` | `build` was used on a store without notes | Use a vault |
| `forbidden` | Your key does not allow this. Only a [server](server.md) says so | Ask for another key, or leave the status out so that a person can accept it |
| `storage` | The store or Git refused | Read the message. It can be a full disk, but also a note with changes that are not committed |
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

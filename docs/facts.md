# Facts in a folder of notes

One person, one computer, no server. This page goes from an empty folder to a fact that is checked, and shows what happens when it changes. You need `factkeep` ([Install](start.md#install)) and [Git](https://git-scm.com).

A **checked fact** has a source, someone compared it with that source, and `factkeep check` finds nothing wrong with it.

The commands are for a shell such as `zsh` or `bash`. In the output, three dots stand for something that is different on your computer.

A vault is a folder of Markdown notes. It must be inside a Git repository, because Git keeps its history. Each change that Factkeep writes is one Git commit.

## 1. Make the vault

Go to an empty folder. Git must know your name and email address, or it may refuse to commit. These lines set them for this folder only. Use your own.

```sh
mkdir shop
cd shop
git init --quiet
git config user.name "Ana Example"
git config user.email "ana@example.com"
factkeep init --store vault://./knowledge
```

```text
made .../shop/knowledge
made .../shop/knowledge/factkeep.toml
made .../shop/.factkeep.toml
```

The file `.factkeep.toml` names the store, so you do not have to. Factkeep finds it from this folder and from every folder inside it. The file `factkeep.toml` holds [the settings of the vault](existing-notes.md#teach-it-your-words). Factkeep does not commit these files. Do it yourself:

```sh
git add .factkeep.toml knowledge/factkeep.toml
git commit --quiet -m "Start Factkeep"
```

## 2. Add a fact

A fact has a key, which is its name, and a value. It also has a kind, which says how it came to be known. This one was read in a document, so its kind is `extracted`.

```sh
factkeep add price/hosting --value 20 --kind extracted --source https://hosting.example/prices --quote '$20 a month'
```

```text
price/hosting  version 1  written
```

It is now a note, and Git has it:

```sh
cat knowledge/price/hosting.md
```

```text
---
value: 20
kind: extracted
status: proposed
evidence: [{"source":"https://hosting.example/prices","quote":"$20 a month"}]
---
```

## 3. Check it

<!-- ends with 1 -->
```sh
factkeep check
```

```text
price/hosting  proposed, so someone must accept or refuse it
1 facts need attention, and 0 problems in notes
```

A new fact is only proposed. Factkeep does not open the source for you. Open it yourself, and compare the quote and the value. If they are right, accept the fact. `--saw 1` says that you looked at version 1. If someone has changed the fact since then, nothing is written.

```sh
factkeep set price/hosting --saw 1 --status supported
factkeep check
```

```text
price/hosting  version 2  written
nothing needs attention
```

That is a checked fact.

## 4. Build on it, and change it

Add a cost that rests on the price. Then change the price:

```sh
factkeep add cost/hosting-year --value 240 --kind derived --status supported --rests-on price/hosting
factkeep set price/hosting --saw 2 --value 25 --source https://hosting.example/prices --quote '$25 a month'
```

```text
cost/hosting-year  version 1  written
price/hosting  version 3  written
```

The cost was worked out from the old price, so it is stale. When `check` finds something, it ends with exit code 1.

<!-- ends with 1 -->
```sh
factkeep check
```

```text
cost/hosting-year  stale, because of price/hosting
1 facts need attention, and 0 problems in notes
```

Work it out again and say what it rests on now:

```sh
factkeep set cost/hosting-year --saw 1 --value 300 --rests-on price/hosting
factkeep check
```

```text
cost/hosting-year  version 2  written
nothing needs attention
```

You can also open a note in an editor and change it. Then commit it with Git. Until you do, Factkeep shows your edit but refuses to write to that note.

## Without Git

`factkeep init --store sqlite://facts.db` keeps everything in one file instead. All commands are the same, as [the README](../README.md#start-with-one-agent) shows. Read [how to copy that file](limits.md#sqlite) before you do.

## Next

- [Existing notes](existing-notes.md), if you already have a folder of Markdown notes.
- [Teach your agent](start.md#teach-your-agent), to let an AI agent use the facts.
- [Commands](commands.md), for everything else.

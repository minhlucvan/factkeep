# Start

## Begin with one text

1. Open the address of your [server](server.md) in a browser, sign in with your key, and press "Start".
2. Copy the text and paste it into your AI agent, such as Claude Code or Codex, in the folder of your project.

**The agent does the rest.** It sets up the folder, writes down the goal and the first tasks, and begins with them. It asks you only what it cannot find out. Claude Code asks before it runs the first few commands. Then your agent asks once whether it may go on without that, and [what you allow](commands.md#set-up-a-project-for-agents) is only the work.

The first time on a computer, it shows you a code of eight letters. Type it on the page "Start". Do this only for a code that your own agent shows you: whoever sends you one wants to get in with your name.

What the agent writes waits for you on the page "Board", where you approve or refuse it. The program `factkeep` must be on your computer: see [Install](#install).

## Begin by hand

The rest of this page goes from nothing to a checked fact, first in a folder of notes and then in one SQLite file. You can do either part alone.

A **checked fact** here means three things. It has a source, someone compared it with that source, and `factkeep check` finds nothing wrong with it.

## Install

You need [Rust](https://rustup.rs), and [Git](https://git-scm.com) for the folder of notes. Nothing is released yet, so you build the program. Open a terminal in a copy of the Factkeep repository:

```sh
cargo install --path crates/cli --locked
```

Then ask for its version. The number may differ from this one.

```sh
factkeep --version
```

```text
factkeep ...
```

If the terminal says that the command is not found, open a new terminal. If it still is not found, add the folder that `cargo install` named to your `PATH`.

The commands on this page are for a shell such as `zsh` or `bash`. In the output, three dots stand for something that is different on your computer.

## A fact in a vault

A vault is a folder of Markdown notes. It must be inside a Git repository, because Git keeps its history. Each change that Factkeep writes is one Git commit.

### 1. Make the vault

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
made .../shop/.factkeep.toml
```

The file `.factkeep.toml` names the store, so you do not have to. Factkeep finds it from this folder and from every folder inside it. Factkeep does not commit this file. Do it yourself:

```sh
git add .factkeep.toml
git commit --quiet -m "Start Factkeep"
```

### 2. Add a fact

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

### 3. Check it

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

### 4. Build on it, and change it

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

## A fact in SQLite

SQLite keeps everything in one file. It does not need Git. Go to another empty folder:

```sh
cd ..
mkdir shop-db
cd shop-db
factkeep init --store sqlite://facts.db
```

```text
made .../shop-db/facts.db
made .../shop-db/.factkeep.toml
```

The commands are the same as for a vault:

```sh
factkeep add price/domain --value 12 --kind extracted --source https://names.example/prices --quote '$12 a year'
```

```text
price/domain  version 1  written
```

Compare it with its source, then accept it and check:

```sh
factkeep set price/domain --saw 1 --status supported
factkeep check
```

```text
price/domain  version 2  written
nothing needs attention
```

Look at it again. A fact always comes with its source and the date it was recorded.

```sh
factkeep get price/domain
```

```text
price/domain  version 2, supported, extracted
  value     12
  source    https://names.example/prices
  quote     $12 a year
  recorded  2026-12-25T15:39:50.471Z
```

**Before you copy `facts.db`, close every program that uses it.** While one is open, the newest facts can be in a second file, `facts.db-wal`. A copy of `facts.db` alone would miss them.

## Next

- [Existing notes](existing-notes.md), if you already have a folder of Markdown notes.
- [Commands](commands.md), for everything else the program can do.
- [For agents](for-agents.md), to let an AI agent use it.
- [Limits](limits.md), for what does not work yet.

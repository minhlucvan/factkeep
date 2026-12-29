# A folder in step with a space

Many people already work with their agents in a folder of notes, as in Obsidian. `factkeep folder` keeps such a folder and the pages of a [server](server.md) in step, in both directions. The folder stays where it is, and every program that you use with it goes on working.

**Usually admin does all of this,** the first agent of a space: [Start](start.md) shows how. A person does one thing: they say what may come in. In the app, "Start" shows each folder and whether it is in step.

This page shows what admin runs, with an invented shop.

## 1. A space and a folder

If you have a server, go on with [step 2](#2-look).

```sh
factkeep server init team
factkeep server workspace add acme --dir team
```

<!-- keeps running -->
```sh
factkeep server run team
```

The agent works in a second terminal with a key of its own. On your own computer, `factkeep login --as agents/folder` does the same.

```sh
export FACTKEEP_KEY=$(factkeep server key add --workspace acme --name agents/folder --role work --dir team)
export FACTKEEP_STORE=http://127.0.0.1:4600
mkdir -p shop/notes shop/private
echo 'We sell seed.' > shop/notes/Plan.md
echo 'Read the notes first.' > shop/CLAUDE.md
echo 'password: hunter2-and-more' > shop/notes/door.md
echo 'Birthdays.' > shop/private/family.md
```

## 2. Look

This sends nothing:

```sh
factkeep folder look shop
```

```text
3 files could come in:
  `CLAUDE.md` to wiki/claude: 1 file
  `notes` to wiki/notes: 1 file
  `private` to wiki/private: 1 file
A page moves only inside its part. If notes shall move between two of these folders, such as from an inbox to a project, name one part that holds both: `--part '.=wiki'` is the whole folder, and `--out 'PATH=WHY'` leaves something out
These are never written from a page, because they give orders to agents, run or set something:
  CLAUDE.md
These stay here:
  notes/door.md: something in it looks like a key or a password: take that out, or leave it here
A program cannot know what is private: leave out what is about private people, or ask the person.
Then hand in what may come in with `factkeep folder suggest`. A person must approve it.
```

## 3. Suggest what may come in

```sh
factkeep folder suggest shop shop --part notes=notes --part CLAUDE.md=orders
```

```text
sys/folders/shop version 1 names 2 files:
  `notes` to notes: 1 file
  `CLAUDE.md` to orders: 1 file
  agents/folder keeps it in step, and nobody else may
These stay here too:
  notes/door.md: something in it looks like a key or a password: take that out, or leave it here
Nothing was sent. A person reads it, and says yes or no, at http://127.0.0.1:4600/w/sys/folders/shop
After the yes: factkeep folder sync shop
```

`--part` names a folder or a file, and the key that its pages go below. `--out 'notes/raw=raw data'` leaves something out inside a part, and says why. Anything that no part names stays here, such as `private` above.

## 4. A person says yes

A person reads the rule in the browser and says yes. It stands under "Today", as "The folder shop", with "folder suggested what comes in". It shows the parts with their numbers of files, and how many things the program holds back and why, but not their names. In a terminal it needs their own key:

```sh
ANA=$(factkeep server key add --workspace acme --name people/ana --role approve --dir team)
FACTKEEP_KEY=$ANA factkeep approve sys/folders/shop --saw 1
```

Each later change of the rule needs a new yes. Until then the old one goes on.

## 5. Keep both in step

```sh
factkeep folder sync shop
```

```text
Sent 2 files:
  CLAUDE.md
  notes/Plan.md
2 files in step
These stay here:
  notes/door.md: something in it looks like a key or a password: take that out, or leave it here
```

The page has the text of the file, byte for byte. `factkeep folder sync shop --watch` goes on until Ctrl-C and looks at both sides every few seconds. `factkeep folder status shop` only says what is not in step.

| In the folder | In the space | What happens |
| --- | --- | --- |
| changed | same | The page gets a new version |
| same | changed | The file is written |
| changed | changed | Lines that do not touch are joined. Else both stay as they are, and a person is asked |
| gone | same | The page goes to [the trash](server.md#pages). Its versions stay |
| same | in the trash | The file moves to a trash beside the settings of Factkeep. Nothing in it is ever deleted |
| gone | changed | Nothing happens, and a person is asked |
| same or changed | moved | The file goes to the same place, with its name and its bytes. The folder that it left stays, also if it is empty now |

**The file gets each change of its page at once,** also one that waits for a yes or that a person refused. Look at the page before you rely on a number in the file.

A page that is a file can only move inside its part. Every other move is refused, and the message says which places are possible. So is one of a file with orders for agents. If a file is in the way, neither is touched, and a person is asked.

**Folders between which notes shall move belong into one part,** such as an inbox and your projects. If they came in as two at the places that `folder look` named, a new rule with `--part '.=wiki'` makes them one, and no page is made anew. But what you add to the whole folder later comes in too, without another yes, unless `--out` names it.

If many files are gone, a disk may be missing. If many pages change, move or go to the trash, someone may do harm in the space. Then nothing more happens, and the command ends with 1 and says how many wait. If a person says that this is right, `--gone 300` agrees to exactly 300 that are gone, and `--changed 40` to exactly 40 new texts.

**Many** is more than 20 files and more than a tenth of a part, all in the last 24 hours together. All files of a part are always many. After a yes, the count begins again.

Two computers can keep the same pages in step, each with its own folder and its own record. Do not copy the record to another computer. If it is lost or copied, the next round begins as the first one did, and overwrites nothing.

### If the server went back to a backup

The next round notices it, also when the server has as many changes again. It changes nothing on either side, says what a first round would do, and ends with 1. The same happens if the server was set up again.

If a person says that this is right, run `factkeep folder sync shop --anew`, on each computer that keeps the folder in step. `--watch` goes on by itself after that.

- **A file and a page that differ both stay as they are,** and you are asked about each.
- **A file whose page is gone is sent again.** A page without a file is written, also if you had deleted that file since the backup.
- **If the rule itself is newer than the backup,** a person must say yes to it again first.

### What a page says about it

With each round the program tells the server which pages are not the same as their file. It sends no path and no reason, only where these pages stand. So a page can say whether it is in step, and when that was looked at. If nothing was heard for an hour, it also says that. A folder in which nothing happens is told of every five minutes. An older server is not asked a second time, and if the server cannot be told, the round is good all the same.

## What never leaves the folder

Also if the rule names it:

- names that begin with a dot, what Git ignores, and links
- files for keys and logins, and any text with something that looks like a key or a password
- what is neither text nor a picture, and files that are too large
- names that some computer cannot have, such as `a:b.md`, and two names that differ only in capitals

`look`, `sync` and `status` name each of them with the reason, and never show what is in it.

**It cannot know what is private.** It finds the keys of some well-known services and lines such as `password: ...`. It does not find a password in the middle of a sentence, one that is a single plain word, or notes about a private person. So read the rule before you say yes.

## What is never written from a page

- Orders for agents, such as `CLAUDE.md`, `AGENTS.md` and `SKILL.md`, and what `CLAUDE.md` takes in with `@name`
- Scripts, settings, and any file with the right to run
- Anything outside the parts of the rule

Else whoever may write a page could give orders to every agent in your folder. If such a page changes, you see it with the line that shows the new text, and copy it if it is right.

## Who wrote it

A version from the folder names the agent that sent it, and the words "From the folder shop." Nobody knows who typed there, so it never names a person. For the same reason, `suggest` and `sync` refuse the login of a person.

The agent that handed in the rule keeps the folder in step, and the person approves that too. Under any other name `sync` does nothing. On a server, nobody else can say which file a page belongs to.

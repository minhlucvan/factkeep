# A folder in step with a space

Many people already work with their agents in a folder of notes. If yours is an Obsidian vault, read [that part](#an-obsidian-vault) before you say what may come in. `factkeep folder` keeps such a folder and the pages of a [server](server.md) in step, in both directions. The folder stays where it is, and every program that you use with it goes on working.

**Usually admin does all of this,** the first agent of a space: [Start](start.md) shows how. A person does one thing: they say what may come in. In the app, the page `/start` of a space shows each folder and whether it is in step.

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

`--part` names a folder or a file, and the key that its pages go below. `--out 'notes/raw=raw data'` leaves something out inside a part, and says why. Anything that no part names stays here, such as `private` above. Excel, Word and PowerPoint files stay here too, unless you add [`--office`](#excel-word-and-powerpoint-files).

## 4. A person says yes

A person reads the rule in the browser and says yes. It stands under "Today", as "The folder shop", with "folder suggested what comes in". It shows the parts with their numbers of files, and how many things the program holds back and why, but not their names. In a terminal it needs their own key:

```sh
export ANA=$(factkeep server key add --workspace acme --name people/ana --role approve --dir team)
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
| same | changed | The file is written, if [this text may go there](#which-text-a-file-has) |
| changed | changed | Lines that do not touch are joined in the page. Else both stay as they are, and a person is asked |
| gone | same | The page goes to [the trash](history.md#throw-a-page-away). Its versions stay |
| same | in the trash | With an approved page, only after a yes to it: the file moves to a trash beside the settings of Factkeep. Nothing in it is ever deleted |
| gone | changed | Nothing happens, and a person is asked |
| same or changed | moved | The file goes to the same place, with its name and its bytes. The folder that it left stays, also if it is empty now |

### Which text a file has

**A file of a page that was ever approved gets only approved text.** While a change waits for a yes, or after a no, the file keeps the approved text. With the yes, it gets the new one in the next round. That holds for the move of a page to the trash too.

| The page | Its file has |
| --- | --- |
| Nobody ever approved it | The newest text. So a folder of notes that nobody approves works as before |
| Has an approved version | The newest approved text |
| Every yes was taken back | What it had |

The yes of a person counts, and that of a [mandate](mandates.md) where it stands. If somebody approves an older version than the file has, the file goes back to that one.

**What you type yourself stays in the file.** It goes to the page as a new version and waits there, and no answer takes it out of your file, also no `no`. It changes only when a newer version of the page gets a yes. If a change of somebody else waits at the same time, the page gets both, and your file still has only yours. If both changed the same lines, neither side is touched, and you are asked.

Here Ana approves the page, and then somebody types into its file:

```sh
FACTKEEP_KEY=$ANA factkeep approve notes/plan --saw 1
echo 'We sell seed and tea.' > shop/notes/Plan.md
factkeep folder sync shop
```

```text
notes/plan  version 1  approved
Sent 1 file:
  notes/Plan.md
1 file in step
These files have a text that nobody approved:
  notes/Plan.md (page notes/plan)
These stay here:
  notes/door.md: something in it looks like a key or a password: take that out, or leave it here
```

The files that keep the approved text while a newer one waits stand in a list of their own. `factkeep folder status shop` names both kinds at any time, and each page says it below its title.

So a file can have a text that nobody approved: of a page without any yes, or what somebody typed on this computer. Before you sell, send or decide by a file alone, look at the page.

**Update the program on each computer that keeps the folder in step.** An older one still writes text that waits, on its own computer. The first round of the new program puts the approved text back where the older one had written another. Where it cannot know that nobody typed there, it leaves the file and names it. If that are many files, a person is asked first. An older program refuses the record that a newer one wrote.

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

With each round the program tells the server which pages are not the same as their file, which files have the approved text while a newer one has no yes, and which have a text that nobody approved. It sends no path and no reason, only where these pages stand. So a page can say whether it is in step, and when that was looked at. If nothing was heard for an hour, it also says that. A folder in which nothing happens is told of every five minutes. An older server is not asked a second time, and if the server cannot be told, the round is good all the same.

### Excel, Word and PowerPoint files

They come in only under a rule that says so. Hand it in with `--office` and all the parts, because each new rule is a whole one:

```sh
factkeep folder suggest shop shop --part notes=notes --part CLAUDE.md=orders --office
```

The page of the rule tells the person that these files come in too, before they say yes. A yes to the rule of before does not count for this one.

- **They go one way.** A changed file is a new version of its page. A change of the page never reaches the file.
- **Each file is looked through for keys and passwords.** One in which something looks like that stays here. So does one that nobody can look into: with macros such as `.xlsm`, with a password, from before 2007 such as `.xls`, or with a part that Factkeep does not know. Pictures inside are [not looked at](limits.md).
- **Update every program first:** the server, and each computer that keeps this folder in step. One from before 0.3 does not know such a rule. It stops keeping the folder in step and says that it must be updated.
- **A new rule without `--office` stops it again.** What came in stays, and the files stay as they are.

## An Obsidian vault

A vault is a folder of Markdown files, so all of this page holds for it. You keep it where it is, and go on writing in Obsidian.

**Nobody has tried this with the Obsidian program yet.** What stands here about Factkeep comes from its source, and [which folders were tried](limits.md#a-folder-in-step) stands in the limits. What Obsidian shows after a change is only what we expect.

1. Make a copy of the vault first.
2. Let admin look, as in [step 2](#2-look), and read what could come in.
3. **Put all folders between which notes shall move into one part.** A page can only move inside its part. If `Inbox` and `Projects` are two parts, no agent can file a note from one into the other. `--part '.=notes'` is the whole vault.
4. Leave out what is no knowledge, such as `--out 'Templates=only for new notes'`. Say yes to the rule, and let the first round run.

| In the vault | What happens |
| --- | --- |
| Notes | Each is a page, with [the properties](kinds.md) at its top |
| `.obsidian`, `.trash` and all else that begins with a dot | Stays on your computer |
| Pictures: PNG, JPEG, GIF and WebP | Come in if they lie inside a part, up to 20 MB each, each as a page of its own. A note does not show them in the app: `![[teapot.png]]` stays as these words |
| PDF, sound and film | Stay on your computer |
| Excel, Word and PowerPoint files | Stay on your computer, unless the rule was handed in with [`--office`](#excel-word-and-powerpoint-files) |
| Templates | Come in like any note, because nothing marks them. Leave their folder out |
| A canvas | Comes in as a file of text, up to 2 MB, and not as a drawing. Its page has only a link that opens the file. A change in the app is not written back |
| A block of code that a plugin runs, such as a query | Comes in as text. The app shows the code and not its result |

### Links

Factkeep never changes the text of a link in a note, so Obsidian finds in each note what you wrote.

- **In the app,** `[[Name]]`, `[[Name|words]]` and `[[Name#Heading]]` open the page. So does a Markdown link. The name is that of the file or the page, else its title. If several fit, the nearest is meant.
- **Not known:** the `aliases` of a note, and a link to one block, such as `[[Name#^b1]]`, which opens the page at its top.
- **A page that began in the app** as an empty page or a page of a kind gets a file such as `untitled-n84fnw.md`, and keeps this name when you give it a title. `[[Black tea]]` finds it in the app by its title. Obsidian looks for the name of the file and does not find it. There, write `[[untitled-n84fnw|Black tea]]`. A file with a good name comes from a note that begins in Obsidian, or from an agent that writes the page.

### After a note moved

If an agent or a person moves a page in the space, the next round moves the file to the same folder, with its name and its bytes. If only the address of the page changes and not its folder, the file stays as it is. [Pages that a person approved](server.md#move-a-page) are moved only by a person who may approve. Then:

| A link to it | In the app | In Obsidian |
| --- | --- | --- |
| `[[Name]]` | Works | Should work, if no other note has this name |
| With a folder, such as `[[Inbox/Name]]` or `[x](../Inbox/Name.md)` | Works | Leads to the old place. Correct it by hand, or ask an agent to |

A link with a path that begins at the note itself, such as `../`, also breaks in Obsidian when the note that holds it moves. Obsidian can correct links when you move a note in Obsidian itself. Here another program moves the file.

**Move a note in the app and not in Obsidian.** If you move or rename the file in Obsidian, its page goes to the trash, and a new page begins, without the old versions, comments and approval. The old page keeps them.

## What never leaves the folder

Also if the rule names it:

- names that begin with a dot, what Git ignores, and links
- files for keys and logins, and any text with something that looks like a key or a password
- what is neither text nor a picture, and files that are too large. An Office file comes in only under [a rule that says so](#excel-word-and-powerpoint-files), and never with macros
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

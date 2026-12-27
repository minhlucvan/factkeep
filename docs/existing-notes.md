# Existing notes

How to use Factkeep on a folder of Markdown notes that you already have. You do not have to move, rename or rewrite your notes. `factkeep check` reads them and changes no file.

## Before you start

- The folder must be inside a Git repository, with its full history. Factkeep reads versions and dates from Git.
- Git must know your `user.name` and `user.email`, or Factkeep may not be able to write.
- Commit your work first.

This page uses a small invented folder. To follow it, make the folder in an empty place:

```sh
mkdir office
cd office
git init --quiet
git config user.name "Ana Example"
git config user.email "ana@example.com"

cat > hosting.md <<'END'
---
type: price          # what we pay
status: confirmed
amount: 20
link: https://hosting.example/prices
review_on: 2026-03-31
owner: Ana
---
# Hosting

Paid each month. See [[contract]].
END

cat > rent.md <<'END'
---
type: price
status: confirmed
amount: 900
---
# Office rent
END

cat > total.md <<'END'
---
status: idea
amount: 920
based_on:
  - "[[hosting]]"
  - "[[rent]]"
---
# Total for each month
END

cat > diary.md <<'END'
# Diary

The new chairs came today.
END

git add .
git commit --quiet -m "Our notes"
```

## What makes a note a fact

A note is a fact if its front matter has a `status` that Factkeep knows. Front matter is the part between two `---` lines at the top of the file. Every other note is a page. Factkeep looks for broken links in pages, but it never shows them as facts.

Factkeep knows six statuses:

| Status | Meaning |
| --- | --- |
| `proposed` | Written, but not yet accepted |
| `supported` | Accepted, with its evidence in place |
| `stale` | Something it rests on has changed |
| `disputed` | Another fact contradicts it |
| `superseded` | A newer fact replaced it |
| `wrong` | Known to be false. It is kept, not deleted |

Some files are never read: files that do not end in `.md`, files and folders whose name starts with a dot, symbolic links, and new files that Git ignores.

The rest of the fact comes from the note:

| Part of the fact | Where it comes from |
| --- | --- |
| Key | The path without `.md`, in lower case, with `-` for spaces and without accents. `Team/Office Rent.md` is `team/office-rent`. A field `key` in the note wins |
| Value | The field `value`. Without it, the first `# title`. Without that, the file name |
| Text | Everything below the front matter |
| Kind | The field `kind`, or your `[kind]` table. Without both, `asserted` |
| Evidence, due date, public date | The fields `evidence`, `due` and `public` |
| What it rests on | The field `rests_on` |
| When it was true | The fields `valid_from` and `valid_until` |

If you rename a file, its key changes, and its history starts again under the new key. Give the note a `key` field first if you want to keep both.

## Look before you change anything

Point `check` at the folder. This writes nothing.

<!-- ends with 1 -->
```sh
factkeep check --store vault://.
```

```text
hosting.md:11  the link `contract` leads nowhere
  fix       correct the name, or make the note
0 facts need attention, and 1 problems in notes
there are no facts here, so none was checked: look at the store and the scope
```

It found a link to a note that does not exist. It found no facts, because it does not know the words `confirmed` and `idea`.

**`check` does not tell you about most unknown words.** It names an unknown status only if the note also has a field that belongs to Factkeep, such as `kind` or `due`. Else it takes the note for a page and says nothing. So always look at which notes are facts:

```sh
factkeep find --store vault://.
```

```text
no facts found
```

## Teach it your words

Put a file named `factkeep.toml` in the folder of the vault. It has no dot at the start. Every part of it is optional.

```sh
cat > factkeep.toml <<'END'
utc_offset = "+07:00"

[status]
confirmed = "supported"
idea = "proposed"

[kind]
price = "extracted"

[fields]
value = "amount"
evidence = "link"
due = "review_on"
rests_on = "based_on"
END
```

- **`utc_offset`** says where your days end. `2026-03-31` in a note then means the end of that day in this place. Write it as `+07:00`. For UTC, write `+00:00`.
- **`[status]`** turns your words into the six statuses. Your word is on the left. When Factkeep writes a status, it uses your word if exactly one of your words has that meaning.
- **`[kind]`** says how a fact came to be known: `observed`, `extracted`, `derived` or `asserted`. Your word on the left can be the note's `kind`, its `type` or its status. Factkeep looks in that order.
- **`[fields]`** names the fields where your notes keep the `value`, `evidence`, `due`, `public` and `rests_on`. Factkeep's name is on the left. The other fields keep their names: `status`, `type`, `kind`, `key`, `valid_from` and `valid_until`.

A name that Factkeep does not know in this file is an error, and nothing works until you correct it.

Now the notes are facts:

```sh
factkeep find --store vault://.
```

```text
hosting  v1  supported  20   look again by 2026-03-31T16:59:59.999Z
rent     v1  supported  900  supported, but with no evidence
total    v1  proposed   920  proposed, so someone must accept or refuse it
```

**Decide these settings early.** Factkeep reads the whole history of your notes again with the settings of today. A new word in `[status]` or a new name in `[fields]` can add versions or remove them. Then `hosting@2` may no longer be the version it was. The same happens if you rewrite the history in Git, for example with a rebase or a squash.

### Two files with almost the same name

| File | Belongs to | Holds |
| --- | --- | --- |
| `.factkeep.toml` | The project: the folder where you work | `store`, and maybe `utc_offset` |
| `factkeep.toml` | The vault: the folder with the notes | `utc_offset`, `follow_renames_from`, `[status]`, `[kind]`, `[fields]` |

Factkeep prints dates in UTC. That is why `2026-03-31` is shown as `2026-03-31T16:59:59.999Z`: it is the end of that day at `+07:00`.

If both have a `utc_offset`, the one of the vault wins. For a vault, set it in the vault's file. Everyone who uses the notes then gets the same dates.

`init` makes the first file, so that you can leave out `--store`. It does not touch your notes. Commit both files:

```sh
factkeep init --store vault://.
git add .factkeep.toml factkeep.toml
git commit --quiet -m "Use Factkeep"
```

```text
made .../office/.factkeep.toml
```

## What `check` reports

<!-- ends with 1 -->
```sh
factkeep check
```

```text
hosting.md:11  the link `contract` leads nowhere
  fix       correct the name, or make the note
hosting  look again by 2026-03-31T16:59:59.999Z
rent     supported, but with no evidence
total    proposed, so someone must accept or refuse it
3 facts need attention, and 1 problems in notes
```

The first part is about the notes. Each problem has a file, a line and a fix. The second part is about the facts:

| It says | Meaning | What to do |
| --- | --- | --- |
| `stale, because of ...` | A source moved, is missing or is stale itself | Read the source again, then correct the fact |
| `rests on wrong, superseded or disputed ...` | A source is no longer good | Choose another source, or mark the fact wrong |
| `supported, but with no evidence` | Nothing proves it | Add a source, or change the status |
| `look again by ...` | Its date to look again has come | Look at it, then set a new date |
| `proposed, ...` | Nobody accepted it yet | Accept it or refuse it |
| `disputed` | Another fact contradicts it | Decide which one is right |
| `cannot be read: ...` | The note has a mistake | Correct the line that it names |

`check` ends with exit code 1 if it found anything, else with 0. It leaves out facts that are `wrong` or `superseded`.

A mistake in one note does not stop the others. Here the date is not a date:

<!-- ends with 1 -->
```sh
cat > desk.md <<'END'
---
status: confirmed
link: https://desks.example
review_on: soon
---
# A desk costs 150
END
factkeep check desk
```

```text
desk.md:4  `review_on` is not a date: "soon"
  fix       write it as 2026-12-25 or 2026-12-25T09:30:00Z
hosting.md:11  the link `contract` leads nowhere
  fix       correct the name, or make the note
desk  cannot be read: desk.md:4: `review_on` is not a date: "soon": write it as 2026-12-25 or 2026-12-25T09:30:00Z
1 facts need attention, and 2 problems in notes
```

`check desk` shows only the facts at `desk`, but always the problems of all notes. Correct the note and commit it:

```sh
cat > desk.md <<'END'
---
status: confirmed
link: https://desks.example
---
# A desk costs 150
END
git add desk.md
git commit --quiet -m "Add the desk"
factkeep get desk
```

```text
desk  version 1, supported, asserted
  value     A desk costs 150
  text      # A desk costs 150
  source    https://desks.example
  recorded  2026-12-25T15:39:51Z
  by        person Ana Example
```

## Only the needed lines change

Set a new date for the hosting price and look at the commit that Factkeep made:

```sh
factkeep set hosting --saw 1 --due 2099-06-30
git show --format=%s
```

```text
hosting  version 2  written
factkeep: hosting

diff --git a/hosting.md b/hosting.md
index 5c30281..6b8fc37 100644
--- a/hosting.md
+++ b/hosting.md
@@ -3,7 +3,7 @@ type: price          # what we pay
 status: confirmed
 amount: 20
 link: https://hosting.example/prices
-review_on: 2026-03-31
+review_on: 2099-06-30
 owner: Ana
 ---
 # Hosting
```

One line changed. Your other fields, comments, line order and text stay as they were. A few cases change more than one line:

- A field that the note did not have is added at the end of the front matter.
- A list on several lines becomes a list on one line, if that field changes.
- `mv` writes a new note and leaves a short one in the old place. See below.

Factkeep does not write to a note with changes that are not in Git, so your edit is not lost. Your edit already counts as version 3, but the fact cannot be set until you commit it:

<!-- ends with 2 -->
```sh
echo "We ask for a lower price in June." >> hosting.md
factkeep set hosting --saw 3 --value 18
```

```text
error: hosting.md has changes that are not committed, and `hosting` depends on them: commit them first, then try again
```

Commit your edit first, then try again:

```sh
git commit --quiet -a -m "A note about June"
factkeep set hosting --saw 3 --value 18
```

```text
hosting  version 4  written
```

## Links as sources

In `total.md`, the field `based_on` holds links. A link has no version, so Factkeep uses the version that the source had when the link was added, or when the value of the note last changed. The price has changed since then, so the total is stale:

```sh
factkeep explain total
```

```text
total  version 1, proposed, asserted
  value     920
  text      # Total for each month
  rests on  hosting@1, rent@1
  recorded  2026-12-25T15:39:50Z
  by        person Ana Example
  attention stale, because of hosting; proposed, so someone must accept or refuse it

Rests on:
  hosting@1  20  (now at version 4)
    source: https://hosting.example/prices
  rent@1  900  (still current)
    attention: supported, but with no evidence
```

**The warning stays until somebody works the value out again.** If you only correct a spelling mistake in `total.md`, or change its status or a date, the total is still stale. A new `amount` clears it. If you looked at the new price and the amount is still right, say so with `factkeep link total hosting`, or write the version in the note: `hosting@4`. When Factkeep writes sources, it writes exact versions:

```sh
factkeep set total --saw 1 --value 918 --rests-on hosting --rests-on rent
cat total.md
```

```text
total  version 2  written
---
status: idea
amount: 918
based_on: ["hosting@4","rent@1"]
---
# Total for each month
```

## Move a fact

`mv` gives a fact a new key. The note moves, and nothing else is written:

```sh
factkeep mv rent costs/rent
cat costs/rent.md
```

```text
rent  costs/rent  version 1  moved
---
type: price
status: confirmed
amount: 900
---
# Office rent
```

Know this before you use it on your own notes:

- **Links inside Markdown text are not rewritten.** `[[rent]]` in the text of a note leads nowhere in your editor then. Links between facts, such as `rests_on`, stay right.
- The note keeps its own fields, such as `type` and `owner`.
- It is refused if this note cannot be read. Mistakes in other notes do not matter.

### Notes that you move by hand

By default, a note that you rename in your editor is a new fact, and the old one is gone. The line `follow_renames_from = "2026-12-27"` in `factkeep.toml` changes that. From this day on, such a note stays the same fact.

`factkeep init` writes the line only in a new vault. In a vault with a past it would be a choice for you: take the day of today, never one before. With an earlier day, version numbers in old links can mean another version. If one commit renames two notes with the same content, Factkeep cannot tell them apart, and `check` names them.

## Lists that fill themselves

Put two marks in any note, and `build` writes a table between them. You can leave out `scope` or `status`.

```sh
cat > overview.md <<'END'
# Overview

<!-- factkeep:list status=supported -->
<!-- factkeep:end -->

Words below the list stay as they are.
END
factkeep build
cat overview.md
```

```text
changed overview.md
# Overview

<!-- factkeep:list status=supported -->
| Fact | Value | Status | Due |
| --- | --- | --- | --- |
| [Office rent](costs/rent.md) | 900 | supported |  |
| [A desk costs 150](desk.md) |  | supported |  |
| [Hosting](hosting.md) | 18 | supported | 2099-06-30 |
<!-- factkeep:end -->

Words below the list stay as they are.
```

`build` does not commit. Look at the result, then commit it yourself. The list shows the status that a note has. It does not say that a fact is stale because a source moved: use `check` for that.
